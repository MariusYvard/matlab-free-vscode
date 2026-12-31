import {changes,RecoveryJournal} from './SessionPolicy'
import { Worker } from 'worker_threads'
import {editableMatrix,cellIndex,type MatrixData} from './MatrixWindow'
import { join } from 'path'
import type { Operation } from './Core'
import { Core, sequenceSource } from './Core'
import { existsSync } from 'node:fs'
import { ScalarSession, acceptsScalars } from './ScalarSession'
import { decodeTraces, decodeMatrix, matrixFrame } from './Binary'

type Resolver=((name:string)=>Promise<string|undefined>) & {
    scoped?:(request:string)=>Promise<{key:string,body:string}|undefined>
    wildcard?:(packages:string[])=>Promise<string[]>
}

import {constantSettings,closedAssignments,closedDisplay} from './Repeat'

// Only retain a private template for an exact, flat script summary. A
// nested figure, a missing dependency or a future schema falls back to JSON.
function summaryCopy(reply:any){
    if(typeof reply?.text!=='string'||!Array.isArray(reply.vars)||!Array.isArray(reply.plots)||
        reply.plots.length||!Object.keys(reply).every(k=>k==='vars'||k==='plots'||k==='text')||
        !reply.vars.every((v:unknown)=>v&&typeof v==='object'&&!Array.isArray(v)&&
            Object.values(v).every(x=>typeof x!=='object')))return
    return (text=reply.text)=>({text,plots:[],vars:reply.vars.map((v:object)=>({...v}))})
}

// Serialize operations so that selections observe the last successful workspace.
export class RustSession {
    constructor(private readonly splitFigures=false) {}
    static preferWasm = () => false
    static automatic = () => false
    runtime(): Promise<{engine: 'native' | 'wasm' | 'idle', reason: string, last?: 'native' | 'wasm'}> {
        const task = this.queue.then(() => this.execute('runtime', ''))
        this.queue = task.then(() => {}, () => {})
        return task
    }

    private readonly journal = new RecoveryJournal()
    private lost=false
    private restore=false
    private restoring=false

    // A project may be waiting for VS Code to locate a file. Reject the
    // pending read without killing a healthy worker or replaying variables.
    private cancelRead?: () => void

    private async readDependency<T>(read:Promise<T>):Promise<T>{
        const cancelled=new Promise<never>((_,reject)=>{
            this.cancelRead=()=>reject(Error('MATLAB · Interrupted / Calcul interrompu'))
        })
        try{return await Promise.race([read,cancelled])}
        finally{this.cancelRead=undefined}
    }

    interrupt(){
        if(this.cancelRead&&!this.disposed){
            this.cancelRead()
            this.cancelRead=undefined
            return true
        }
        if(!this.pending||!this.worker||this.disposed||this.restoring)return false
        if(!this.splitFigures||!this.journal.replayable)throw Error('Session too large for safe interruption')
        const worker=this.worker,task=this.pending
        this.pending=undefined
        clearTimeout(this.watchdog)
        this.watchdog=undefined
        this.worker=undefined
        this.literals=undefined
        clearTimeout(task.timer)
        this.restore=this.journal.entries.length>0 && !this.local
        void worker.terminate()
        task.reject(Error('MATLAB · Interrupted / Calcul interrompu'))
        return true
    }

    private async recoverWorkspace(){
        this.restoring=true
        try{
            for(const item of this.journal.entries)for(let i=0;i<(item.copies??1);i++){
                const result=await this.dispatch(item.operation,item.data)
                if(result?.missing)throw Error('Incomplete workspace replay')
            }
            this.restore=false
        }catch(e){
            void this.worker?.terminate()
            clearTimeout(this.watchdog)
            this.watchdog=undefined
            this.worker=undefined
            throw e
        }finally{this.restoring=false}
    }

    private worker?: Worker
    private local?: ScalarSession
    // At most one instance per session. A spare is cleared before reuse.
    private spare?: ScalarSession
    private empty=true
    private allowLocal?:boolean
    // Keep only the last successful, reproducible reply. Never retain a mutable
    // object supplied to a client. Any potential write invalidates it.
    private literals?:{operation:string;source:string;json:string;eligible?:boolean;copy?:()=>unknown}
    // Negative eligibility is only a hint to run Rust. It never allows a
    // cache hit, even if a later workspace no longer shadows a builtin.
    private excluded?:string
    private queue = Promise.resolve()
    private disposed = false

    call(operation: Operation, data: Uint8Array | string = '') {
        if (operation === 'simulate' || operation === 'simulateProject') {
            const op = operation === 'simulate' ? 'simulateBinary' : 'projectBinary'
            return this.enqueue(op,data).then(bytes => decodeTraces(bytes))
        }
        return this.enqueue(operation,data)
    }

    private enqueue(operation: Operation, data: Uint8Array | string, transfer=false) {
        const task = this.queue.then(() => this.execute(operation, data, transfer))
        this.queue = task.then(() => {}, () => {})
        return task
    }

    async sequence(scripts: readonly string[]) {
        return this.enqueue('sequence',sequenceSource(scripts),true)
    }

    async setMatrix(name:string,rows:number,cols:number,real:Float64Array,imag?:Float64Array) {
        await this.enqueue('putMatrix',matrixFrame(name,rows,cols,real,imag),true)
    }

    async insertMatrix(name:string,rows:number,cols:number,real:Float64Array,imag?:Float64Array) {
        const frame=matrixFrame(name,rows,cols,real,imag)
        frame.set([77,70,73,49]) // MFI1: test the destination and commit in one Rust transaction.
        return this.enqueue('putMatrix',frame,true)
    }

    async getMatrix(name:string) {
        if(typeof name!=='string') throw Error('Nom de matrice incorrect')
        return decodeMatrix(await this.enqueue('getMatrix',name),name)
    }

    // Both operations must occupy the same queue slot. Another script may
    // already be queued when the user confirms an edit from an old preview.
    async editCell(name:string,expected:MatrixData,row:number,col:number,value:number,active:()=>boolean){
        if(!/^[A-Za-z]\w{0,62}$/.test(name)||!Number.isFinite(value)||!editableMatrix(expected)||!active())
            throw Error('Invalid matrix edit')
        const index=cellIndex(expected,row,col)
        const {rows,cols}=expected
        const real=expected.real.slice()
        const task=this.queue.then(async()=>{
            if(!active())throw Error('Stale matrix')
            const current=decodeMatrix(await this.execute('getMatrix',name),name)
            if(!active()||current.imag||current.rows!==rows||current.cols!==cols||
                !real.every((v,i)=>Object.is(v,current.real[i])))throw Error('Stale matrix')
            real[index]=value
            await this.execute('putMatrix',matrixFrame(name,rows,cols,real),true)
            return {rows,cols,real}
        })
        this.queue=task.then(()=>{},()=>{})
        return task
    }

    async traceFrame(request:string):Promise<Uint8Array> {
        const bytes=await this.enqueue('simulateBinary',request)
        if(!(bytes instanceof Uint8Array)) throw Error('Trame de simulation absente')
        return bytes.byteLength===bytes.buffer.byteLength && bytes.buffer instanceof ArrayBuffer
            ? bytes : Uint8Array.from(bytes)
    }

    async simulateTraces(system:object,duration:number,step:number,input=1) {
        const frame=await this.traceFrame(JSON.stringify([system,duration,step,input]))
        return decodeTraces(frame,true)
    }

    project(code: string, reader: Resolver | {create:()=>Resolver}, graphics=false) {
        const task = this.queue.then(async () => {
            // Most sections are self-contained. Allocate project state only
            // on a dependency request, never on a closed-section replay.
            let report = await this.execute(graphics?'chartSource':'projectSource', code)
            if(!report.missing)return report
            const resolve=typeof reader==='function'?reader:reader.create()
            const files: Record<string,string> = Object.create(null)
            const routes=new Set<string>()
            let inventory:string[]=[]
            const metadata=()=>'v2\n'+[...inventory,...routes].join('\n')
            for (;;) {
                if (!report.missing) return report
                const request: string = report.missing
                if(request.startsWith('*')){
                    if(!resolve.scoped||!resolve.wildcard||':' in files||request.length>2049)throw Error(report.error)
                    inventory=(await this.readDependency(resolve.wildcard(request.slice(1).split(',')))).map(name=>'*'+name)
                    files[':']=metadata()
                    if(files[':'].length>65536)throw Error('Inventaire d’imports trop grand / Import inventory too large')
                    report=await this.execute(graphics?'chartProject':'project',JSON.stringify([code,files]))
                    continue
                }
                const split=request.lastIndexOf(':')
                const name=request.slice(split+1)
                if (!/^[A-Za-z]\w{0,62}(?:\.[A-Za-z]\w{0,62}){0,4}$/.test(name) ||
                    (split>=0&&(!resolve.scoped||!split||!(request.slice(0,split) in files))) ||
                    (!resolve.scoped && Object.keys(files).length >= 16))
                    throw Error(report.error)
                const file=resolve.scoped?await this.readDependency(resolve.scoped(request)):{key:name,body:await this.readDependency(resolve(name))}
                if (!file?.body) throw Error(report.error)
                const exists=file.key in files
                if(resolve.scoped){
                    const route=split===-1?':'+name:request
                    // Confirm public fallback per caller without loading another
                    // copy of the same source. Keep bounded, repeatable retries.
                    if(file.key===name&&!name.includes('.')){
                        if(routes.has(route)||routes.size>=64||(exists&&files[name]!==file.body))throw Error(report.error)
                        routes.add(route)
                    }else if(exists)throw Error(report.error)
                    files[':']=metadata()
                    if(files[':'].length>65536||(!exists&&Object.keys(files).length>=17))throw Error(report.error)
                }else if(exists)throw Error(report.error)
                files[file.key] = file.body
                report = await this.execute(graphics?'chartProject':'project', JSON.stringify([code,files]))
            }
        })
        this.queue = task.then(() => {}, () => {})
        return task
    }

    async diagram(root:Uint8Array, resolve:(name:string)=>Promise<Uint8Array|undefined>) {
        const parts: Buffer[]=[]
        const seen=new Set<string>()
        let size=0
        const add=(name:string,bytes:Uint8Array)=>{
            const header=Buffer.alloc(name.length+5)
            header.write(name)
            header.writeUInt32LE(bytes.length,name.length+1)
            size+=header.length+bytes.length
            if(size>32*1024*1024)throw Error('Projet supérieur à 32 Mio')
            parts.push(header,Buffer.from(bytes.buffer,bytes.byteOffset,bytes.byteLength))
        }
        let report=await this.call('diagram',root)
        if(!report.missingModels.length)return report
        add('',root)
        for(;;){
            let changed=false
            for(const name of report.missingModels){
                if(seen.has(name)||seen.size>=16||!/^[A-Za-z][A-Za-z0-9_]{0,62}$/.test(name))continue
                seen.add(name)
                const data=await resolve(name)
                if(data){add(name,data);changed=true}
            }
            if(!changed)return report
            report=await this.call('models',Buffer.concat(parts,size))
        }
    }

    // The session queue has one in-flight request. Keep the port listeners
    // for the lifetime of the worker instead of recreating them per statement.
    private pending?: {
        handoff?: boolean
        checkpoint?: Uint8Array
        literal?:string
        operation:Operation|'runtime'
        timer:NodeJS.Timeout
        resolve:(result:any)=>void
        reject:(error:Error)=>void
    }

    private fail(worker:Worker,error:Error){
        if(this.worker!==worker)return
        this.literals=undefined
        clearTimeout(this.watchdog)
        this.watchdog=undefined
        this.worker=undefined
        if(!this.restoring && this.splitFigures && !this.local && !this.disposed){
            this.lost=!this.journal.replayable
            this.restore=this.journal.replayable && this.journal.entries.length>0
        }
        void worker.terminate()
        const request=this.pending
        this.pending=undefined
        if(request){
            clearTimeout(request.timer)
            request.reject(Error(error.message+(this.restore?' — restauration au prochain appel.':this.lost?' — journal incomplet, redémarrage explicite requis.':' — session Rust réinitialisée.')))
        }
    }

    private sentOperation?:Operation
    private sentSource?:string
    private start(){
        this.sentSource=undefined
        const worker=new Worker(join(__dirname,'worker.js'),{
            workerData:{wasm:RustSession.preferWasm(),auto:RustSession.automatic(),scriptText:true,splitFigures:this.splitFigures,shortSource:true,compactSequence:true,deltaText:true,sourceRefs:true}
        })
        worker.on('error',error=>this.fail(worker,error))
        worker.once('exit',()=>this.fail(worker,Error('Arrêt du moteur')))
        worker.once('online',()=>{
            const request=this.pending
            if(this.worker!==worker||!request||request.operation==='runtime')return
            clearTimeout(request.timer)
            request.timer=this.timeout(worker,false)
        })
        // Scope the dictionary to the worker, including after recovery.
        // Store immutable JSON only. Clients can mutate every decoded reply.
        let receivedText:string|undefined
        let receivedCopy:ReturnType<typeof summaryCopy>
        let display:string|undefined
        worker.on('message',message=>{
            if(this.worker!==worker||!this.pending)return
            const changed=typeof message==='string' && message[0]==='"'
            const delta=message===''||changed
            if(delta){
                if(receivedText===undefined)return this.fail(worker,Error('Réponse différentielle sans référence'))
                if(changed){
                    const end=receivedText.indexOf(',"plots":[],"vars":[',9)
                    if(end<10)return this.fail(worker,Error('Métadonnées de script absentes'))
                    try{display=JSON.parse(message)}
                    catch{return this.fail(worker,Error('Texte différentiel incorrect'))}
                    receivedText='{"text":'+message+receivedText.slice(end)
                }
                message=receivedText
            }else if(typeof message==='string'&&message.length<=8192){
                receivedText=message
                receivedCopy=undefined
                display=undefined
            }
            const {result,error}=typeof message==='string'?{result:message,error:undefined}:message
            const request=this.pending
            if(this.worker!==worker||!request)return
            this.pending=undefined
            if(request.timer!==this.watchdog)clearTimeout(request.timer)
            // A script can fail after a successful import. The worker then
            // owns the last committed workspace, including the scalar values.
            if(request.handoff && !message?.importFailed){
                if(request.checkpoint)this.journal.commit('load',request.checkpoint)
                this.retireScalars()
            }
            if(error)return request.reject(Error(error))
            const op=request.operation
            if(typeof result==='string'&&(op==='run'||op==='projectSource'||op==='chartSource'||op==='sequence')){
                try{
                    // A delta suppresses only duplicate bytes. The engine
                    // has already committed the command and its journal.
                    let reply=delta&&receivedCopy?receivedCopy(display):JSON.parse(result)
                    if(delta&&!receivedCopy&&op!=='sequence'){
                        receivedCopy=summaryCopy(reply)
                        if(receivedCopy)reply=receivedCopy()
                    }
                    if(request.literal && result.length<=8192 && typeof reply.text==='string' && !reply.missing && reply.plots?.length===0 && Array.isArray(reply.vars))
                        this.literals={operation:op,source:request.literal,json:result}
                    request.resolve(reply)
                }catch(e){request.reject(e as Error)}
            }else request.resolve(result)
        })
        return worker
    }

    private watchdog?:NodeJS.Timeout
    private timeout(worker:Worker,starting:boolean){
        // Keep the 30 s handshake independent of the 10 s operation budget.
        // refresh() on a still-live watchdog reuses its timer and callback.
        if(!starting){
            if(this.watchdog)return this.watchdog.refresh()
            const timer=setTimeout(()=>{
                this.watchdog=undefined
                if(this.pending?.timer===timer)this.fail(worker,Error('Délai de calcul dépassé (10 s)'))
            },10000).unref()
            return this.watchdog=timer
        }
        return setTimeout(()=>this.fail(worker,Error('Délai de démarrage dépassé (30 s)')),30000)
    }

    private retireScalars(){
        if(this.local)this.spare=this.local
        this.local=undefined
    }

    private execute(operation: Operation | "runtime", data: Uint8Array | string, transfer = false): Promise<any> {
        if(this.disposed)throw Error('Session fermée')
        if(this.lost)throw Error("Session interrompue, journal incomplet. Redémarrez explicitement le moteur.")
        if(this.restore)return this.recoverWorkspace().then(()=>this.execute(operation,data,transfer))
        const last=this.literals
        if(last && last.operation===operation && last.source===data){
            if(last.copy)return Promise.resolve(last.copy())
            const reply=JSON.parse(last.json)
            last.eligible ??= reply.text==='' ? constantSettings(last.source)||closedAssignments(last.source,reply.vars)
                : closedDisplay(last.source,reply.vars)
            if(last.eligible){
                // JSON contains only primitives and a flat list of variable
                // summaries in the common case. Keep a private parsed template
                // and clone every level, including the first returned object.
                last.copy=summaryCopy(reply)
                if(last.copy)return Promise.resolve(last.copy())
                return Promise.resolve(reply)
            }
            this.excluded=last.source
        }
        if(operation!=='getMatrix' && operation!=='save')this.literals=undefined
        const source=typeof data==='string' && (operation==='run'||operation==='projectSource'||operation==='chartSource')
            ?data:undefined
        if(source!==undefined && source.length<=64 && /^\s*clear\s*;?\s*$/.test(source)){
            this.excluded=undefined
            return this.send(operation,data).then(reply=>{
                this.empty=true
                this.retireScalars()
                return reply
            })
        }
        if(this.local){
            if(operation==='runtime')return Promise.resolve({engine:'wasm',last:'wasm',reason:'WebAssembly · scalaires locaux'})
            if(operation==='save'&&data!=='checkpoint-v1'&&data!=='checkpoint-v2')return Promise.resolve(this.local.save())
            if(operation==='getMatrix' && typeof data==='string')return Promise.resolve(this.local.matrix(data))
        }
        if((this.empty||this.local)&&source!==undefined&&acceptsScalars(source,this.local?.names)){
            this.allowLocal ??= RustSession.preferWasm() || RustSession.automatic() ||
                !existsSync(join(__dirname,process.platform==='win32'?'mfv-worker.exe':'mfv-worker'))
            if(this.allowLocal){
                if(!this.local && this.spare){
                    const lane=this.spare
                    this.spare=undefined
                    lane.run('clear')
                    this.local=lane
                    this.empty=false
                }
                if(this.local){
                    const reply=this.local.run(source)
                    if(!reply.text && constantSettings(source))
                        this.literals={operation,source,json:JSON.stringify(reply),eligible:true}
                    return Promise.resolve(reply)
                }
                return Core.prepare().then(()=>{
                    if(this.disposed)throw Error('Session fermée')
                    const lane=new ScalarSession()
                    const reply=lane.run(source)
                    this.local=lane
                    this.empty=false
                    return reply
                })
            }
        }
        // The snapshot travels with the first non-scalar request. Keep
        // ownership until the reply confirms that the import succeeded.
        if(operation!=='runtime')this.empty=false
        return this.send(operation,data,transfer,this.local?.save())
    }

    private send(operation: Operation | "runtime", data: Uint8Array | string, transfer = false, snapshot?:Uint8Array): Promise<any> {
        if(this.disposed)throw Error('Session fermée')
        const write=this.splitFigures && operation!=='runtime' && changes.has(operation)
        if(!write)return this.dispatch(operation,data,transfer,snapshot)
        const copy=this.journal.capture(data)
        return this.dispatch(operation,data,transfer,snapshot).then(async reply=>{
            if(reply?.missing)return reply
            this.journal.commit(operation as Operation,copy)
            if(this.journal.due()){
                this.restoring=true
                try { await this.journal.compact(()=>this.dispatch('save','checkpoint-v2')) }
                finally { this.restoring=false }
            }
            return reply
        })
    }

    private dispatch(operation:Operation|'runtime',data:Uint8Array|string,transfer=false,snapshot?:Uint8Array):Promise<any>{
        if(this.disposed)throw Error('Session fermée')
        const starting=!this.worker||operation==='runtime'
        const worker=this.worker??=this.start()
        return new Promise((resolve,reject)=>{
            this.pending={operation,resolve,reject,timer:this.timeout(worker,starting)}
            try{
                if(snapshot && snapshot.buffer instanceof ArrayBuffer){
                    this.pending.handoff=true
                    if(this.splitFigures)this.pending.checkpoint=Uint8Array.from(snapshot)
                    const buffers=[snapshot.buffer]
                    if(transfer && data instanceof Uint8Array && data.buffer instanceof ArrayBuffer)buffers.push(data.buffer)
                    worker.postMessage({operation,data,snapshot},buffers)
                }else if(operation==='sequence'&&transfer&&typeof data==='string'){
                    worker.postMessage('s'+data)
                }else if(typeof data==='string' && data.length<=4096 &&
                    (operation==='run'||operation==='projectSource'||operation==='chartSource')){
                    if(data.length<=512 && data!==this.excluded && (data.trimEnd().endsWith(';')||data.includes('disp')))
                        this.pending.literal=data
                    if(this.sentOperation===operation && this.sentSource===data)worker.postMessage('!')
                    else{
                        worker.postMessage((operation==='run'?'r':operation==='projectSource'?'p':'c')+data)
                        this.sentOperation=operation
                        this.sentSource=data
                    }
                }else if(transfer&&data instanceof Uint8Array&&data.buffer instanceof ArrayBuffer)
                    worker.postMessage({operation,data},[data.buffer])
                else worker.postMessage({operation,data})
            }catch(e){
                if(this.pending.timer!==this.watchdog)clearTimeout(this.pending.timer)
                this.pending=undefined
                reject(e)
            }
        })
    }

    dispose() {
        this.disposed = true
        this.journal.clear()
        this.local=undefined
        this.spare=undefined
        this.literals=undefined
        this.excluded=undefined
        void this.worker?.terminate()
    }
}
