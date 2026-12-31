import {changes,isolated,journalAction,repeated,type JournalItem} from './SessionPolicy'
import { parentPort, workerData } from 'worker_threads'
import { Core, encode, Operation } from './Core'
import {closedAssignments} from './Repeat'
import { Native } from './Native'

type Request = { operation: Operation, data: Uint8Array | string }
const profile=workerData?.profile===true
const detailed=profile && workerData?.detail===2
const compact=workerData?.scriptText===true
const shortSource=workerData?.shortSource===true
// Private to one FIFO port. The empty string is not a valid JSON document.
// Only the negotiated compact channel uses it to reference the most recent
// bounded string. This is reply compression, never command deduplication.
const deltaText=workerData?.deltaText===true && shortSource && compact
const sourceRefs=workerData?.sourceRefs===true && deltaText && !profile
let sentText:string|undefined
let sourceRef:Request|undefined
const compactSequence=workerData?.compactSequence===true
type Message=Request|{operation:'runtime',data?:string}
function unpack(message:Message|string):Message{
    if(typeof message!=='string')return message
    // One dictionary per port. Keep the operation as part of the key.
    // In particular a reference is not a request to repeat a result.
    if(sourceRefs && message==='!' && sourceRef)return sourceRef
    if(compactSequence&&message[0]==='s')return {operation:'sequence',data:message.slice(1)}
    if(!shortSource||!['r','p','c'].includes(message[0]))throw Error('Commande texte inconnue')
    const request:Request={operation:message[0]==='r'?'run':message[0]==='p'?'projectSource':'chartSource',data:message.slice(1)}
    if(sourceRefs)sourceRef=message.length<=4097?request:undefined
    return request
}
const splitFigures=workerData?.splitFigures===true
let native: Native | undefined
let wasm: Core | undefined
let reason = ''

const journal: JournalItem[] = []
let writes=0
let size = 0

// Only committed, self-contained requests are replayable. Project requests include
// the resolved source files. No editor callbacks or disk reads during recovery.
function recover(why: string) {
    const next = new Core(compact,splitFigures,compactSequence,true)
    for (const item of journal) {
        for(let i=0;i<(item.copies??1);i++)if (next.call(item.operation, item.data)?.missing) throw Error('Restauration incomplète du projet')
    }
    native?.close()
    native = undefined
    wasm = next
    reason = why
    journal.length = size = writes = 0
}

// checkpoint-v2 returns one zero byte if the live workspace is not exactly
// representable. Never replace handle identity by an ordinary MAT export.
async function compactJournal(engine:Native){
    const snapshot=await engine.request('save',encode('save','checkpoint-v2'))
    if('error' in snapshot)return false
    const bytes=snapshot.result
    if(!(bytes instanceof Uint8Array)||bytes.length<12||bytes.length>2*1024*1024)return false
    journal.length=0
    journal.push({operation:'restoreCheckpoint',data:bytes})
    writes=1
    size=bytes.length
    return true
}

async function executeNative({ operation, data = '' }: Request | {operation:'runtime',data?:string},trace?:number[]) {
    if (!native && !wasm) {
        try { native = await Native.open(detailed) }
        catch(e) { reason = e instanceof Error && e.message==='MFV_HANDSHAKE_TIMEOUT' ? 'Délai de démarrage natif dépassé (5 s)' : 'Démarrage natif impossible' }
        if (!native) recover(reason || 'Édition portable ou plateforme différente')
    }
    if (native?.stopped) recover('Interruption du moteur natif, session rejouée')
    if (operation === 'runtime') return { result: { engine: native ? 'native' : 'wasm', reason } }
    if (native) {
        // Write short UTF-8 sources directly into the pipe frame. Keep the
        // immutable text for replay, charging the journal for its wire length.
        const input = typeof data==='string' && data.length<=4096 && (operation==='run'||operation==='projectSource'||
            operation==='chartSource') ? data : encode(operation,data)
        const length=typeof input==='string'?Buffer.byteLength(input):input.length
        const mutates = changes.has(operation)
        if(mutates&&(size+length>32*1024*1024||journal.length>=1024||writes>=8192)){
            try{
                if(!await compactJournal(native)||size+length>32*1024*1024)
                    recover('Limite du journal de session atteinte')
            }catch{
                if(!wasm)recover('Interruption du moteur natif, session rejouée')
            }
        }
        if(native){
            try {
                const reply = await native.request(operation, input,compact,compactSequence,trace)
                if (mutates && !('error' in reply) && !reply.result?.missing) {
                    const action = journalAction(operation,data)
                    if(action!=='append') journal.length = size = writes = 0
                    if(action!=='clear') {
                        // The message port already cloned incoming byte arrays.
                        const owned = typeof input==='string'||input.buffer instanceof ArrayBuffer && input.buffer.byteLength === input.length
                        writes++
                        if(!repeated(journal,operation,input))journal.push({operation, data: owned || typeof data === 'string' ? input : Uint8Array.from(input)})
                        size += length
                    }
                }
                return reply
            } catch {
                recover('Interruption du moteur natif, session rejouée')
            }
        }
    }
    return { result: wasm!.call(operation, data) }
}

// Only operations that never read Session in core::handle may bypass the
// workspace. In particular inspect returns the current variable summary.
const intensive = new Set<Operation>(['simulate','simulateProject','simulateBinary','projectBinary','evaluateBatch','loadXlsx','saveXlsx'])
type Engine = 'wasm' | 'native'
let workspace: Engine | undefined
let local: Core | undefined
let last: Engine | undefined
let choice = ''

function prefersNative({ operation, data }: Request) {
    if(operation==='chartSource')operation='projectSource'
    if(operation==='chartProject')operation='project'
    if (intensive.has(operation) || data.length >= 65536) return true
    if (operation === 'sequence') {
        const bytes = typeof data==='string'?Buffer.from(data):Buffer.from(data.buffer,data.byteOffset,data.length)
        let offset = 0
        while (offset + 4 <= bytes.length) {
            const length = bytes.readUInt32LE(offset)
            offset += 4
            if (offset + length > bytes.length) return false
            if (prefersNative({operation:'run',data:bytes.toString('utf8',offset,offset+length)})) return true
            offset += length
        }
        return false
    }
    if (operation !== 'projectSource' && operation !== 'run' && operation !== 'project') return false
    const code = typeof data === 'string' ? data : Buffer.from(data).toString()
    // Bounded lexical hints only. No timing probes or speculative execution.
    const source = operation === 'project' ? code : code.replace(/%[^\r\n]*/g, '')
    if (/\\|\b(?:ode\d+[a-z]*|integral|fsolve|lsqnonlin|sim|mtimes|expm)\s*\(/i.test(source)) return true
    // Keep an unknown shape on the established path. For a small explicit
    // constructor, avoid starting a process for a few microseconds of algebra.
    if (/\b(?:svd|eig|pinv|lu|qr|chol)\s*\(/i.test(source)) {
        if (!smallMatrices(source,16)) return true
    }
    if (MFV_TARGET === 'linux-x64' && /\b(?:fft|ifft)\s*\(/i.test(source)) {
        // Every transform must have a literal small unit-step input and no
        // explicit length (zero padding can be arbitrarily large).
        for (const match of source.matchAll(/\b(?:fft|ifft)\s*\(\s*(?:(\d+)\s*:\s*(\d+)\s*\))?/gi)) {
            const n = Number(match[2])-Number(match[1])+1
            if (!(n>=1 && n<=256)) return true
        }
    }
    const windows = MFV_TARGET === 'win32-x64'
    if (!windows && /\b(?:filter|filtfilt|step)\s*\(/i.test(source)) return true
    if (!/(?:^|[^.])[*^]/.test(source)) return false
    if (!windows) return /\b(?:reshape|ones|zeros|randn?|eye)\s*\(/i.test(source) && !smallMatrices(source,64)
    // On Windows IPC dominates smaller products. Match literal dimensions
    // without parsing or evaluating the arguments of a constructor.
    const sizes = /\b(?:reshape\s*\([^;\n]{1,256}?,|(?:ones|zeros|randn?|eye)\s*\()\s*(\d+)\s*[,)]/gi
    for (const match of source.matchAll(sizes)) {
        if (Number(match[1]) >= 192) return true
    }
    return false
}

function smallMatrices(source:string, limit:number){
    if(source.length>4096)return false
    let found=false
    for(const ctor of source.matchAll(/\b(reshape|ones|zeros|randn?|eye)\s*\(/gi)){
        const start=ctor.index!+ctor[0].length
        const args=source.slice(start,start+256)
        const dims=ctor[1].toLowerCase()==='reshape'
            ? /^[^;\n]+?,\s*(\d+)\s*,\s*(\d+)\s*\)/.exec(args)
            : /^\s*(\d+)\s*(?:,\s*(\d+)\s*)?\)/.exec(args)
        if(!dims || Number(dims[1])>limit || Number(dims[2]??dims[1])>limit)return false
        found=true
    }
    return found
}

async function automatic(request: Request | {operation:'runtime'},trace?:number[]) {
    if (request.operation === 'runtime') {
        if (native?.stopped && workspace === 'native') recover('Interruption du moteur natif, session rejouée')
        const fallback = workspace === 'native' && wasm
        return {result: {
            engine: fallback ? 'wasm' : workspace ?? last ?? 'idle',
            reason: fallback ? reason : choice || 'Auto · en attente du premier calcul',
            last: fallback ? 'wasm' : last
        }}
    }
    const {operation, data} = request
    const separate = isolated.has(operation)
    const pinned = !separate && workspace
    const engine = pinned || (prefersNative(request) ? 'native' : 'wasm')
    // Keep the native journal and its recovery Core separate from the local
    // workspace, even if an independent simulation loses its native process.
    const reply = engine === 'native'
        ? await executeNative(request,trace)
        : {result: (local ??= new Core(compact,splitFigures,compactSequence,true)).call(operation, data,trace)}
    last = engine === 'native' && native ? 'native' : 'wasm'
    if (!('error' in reply) && !reply.result?.missing && changes.has(operation)) {
        const clear = (operation === 'run' || operation === 'projectSource' || operation === 'chartSource') && data.length <= 64 &&
            /^\s*clear\s*;?\s*$/.test(typeof data === 'string' ? data : Buffer.from(data).toString())
        workspace = clear ? undefined : engine
    }
    choice = separate && workspace
        ? 'Auto · variables conservées, dernière opération indépendante en ' + (last === 'native' ? 'natif' : 'WebAssembly')
        : engine === 'native' && wasm ? reason
        : pinned && workspace ? 'Auto · moteur conservé pour les variables'
        : last === 'native' ? 'Auto · calcul intensif ou entrée volumineuse' : 'Auto · traitement local'
    return reply
}

// Both engines create a detached-from-session Uint8Array for binary exports.
// Transfer its standalone backing store instead of cloning it a second time.
function respond(reply: { result?: unknown, error?: string },trace?:number[]) {
    if(trace){
        trace.push(performance.now())
        Object.assign(reply,{trace})
    }
    const data = reply.result
    if(!trace && shortSource && typeof data==='string'){
        if(deltaText && data.length>0 && data.length<=8192){
            if(data===sentText)return parentPort!.postMessage('')
            // Only a quoted JSON text value is sent if every byte after
            // it is identical. JSON escaping excludes the literal marker
            // inside text, even when the caller prints JSON itself.
            let payload=data
            if(sourceRefs && sentText?.startsWith('{"text":"') && data.startsWith('{"text":"')){
                const marker=',"plots":[],"vars":['
                const end=data.indexOf(marker,9)
                if(end>9 && sentText.length-sentText.indexOf(marker,9)===data.length-end &&
                    sentText.endsWith(data.slice(end)))payload=data.slice(8,end)
            }
            parentPort!.postMessage(payload)
            sentText=data
        }else parentPort!.postMessage(data)
    }else if (splitFigures && data && typeof data==='object' && 'figureHeader' in data &&
        typeof data.figureHeader==='string' && 'values' in data && data.values instanceof ArrayBuffer) {
        parentPort!.postMessage(reply,[data.values])
    } else if (data instanceof Uint8Array && data.buffer instanceof ArrayBuffer && data.byteLength === data.buffer.byteLength) {
        parentPort!.postMessage(reply, [data.buffer])
    } else {
        parentPort!.postMessage(reply)
    }
}

// Only consecutive closed, silent scripts. The host receives a clone, never
// this object. Cache validation is lazy so varying sources do no parsing.
// Never skip a snapshot, journal replay, project lookup or observable output.
let previous:{source:string,reply:{result:any},eligible?:boolean}|undefined
function repeat(req:Message,snapshot:unknown){
    if(snapshot===undefined && !native?.stopped && (!profile||detailed) && previous && req.operation==='run'
        && req.data===previous.source){
        const {result}=previous.reply
        if(previous.eligible===undefined){
            const report=typeof result==='string'?JSON.parse(result):result
            previous.eligible=report?.text==='' && report.plots?.length===0 &&
                Array.isArray(report.vars) && !report.missing && closedAssignments(previous.source,report.vars)
        }
        if(previous.eligible)return previous.reply
    }
    previous=undefined
}
function remember(req:Message,reply:{result?:any,error?:string}){
    if(req.operation==='run' && typeof req.data==='string' && req.data.length<=512 &&
        req.data.trimEnd().endsWith(';') && reply.result && !reply.error &&
        (typeof reply.result==='string'?reply.result.length<=8192:
            reply.result.text==='' && reply.result.plots?.length===0 && reply.result.vars?.length<=128)){
        previous={source:req.data,reply:{result:reply.result}}
    }
}

declare const MFV_TARGET: string
if (!MFV_TARGET || workerData?.wasm) {
    // MessagePort FIFO already serializes synchronous WASM operations.
    const core = new Core(compact,splitFigures,compactSequence,true)
    const info = {engine: 'wasm', reason: workerData?.wasm ? 'WebAssembly sélectionné' : 'Édition portable'}
    parentPort!.on('message', message => {
        try {
            const trace=profile?[performance.now()]:undefined
            if(!sourceRefs && !trace && previous?.eligible && message.snapshot===undefined &&
                (typeof message==='string' ? shortSource && message[0]==='r' && message.slice(1)===previous.source :
                    message.operation==='run' && message.data===previous.source)){
                respond(previous.reply)
                return
            }
            const request=unpack(message)
            const cached=repeat(request,message.snapshot)
            if(cached)return respond(trace?{...cached}:cached,trace)
            const {operation,data}=request
            if(message.snapshot!==undefined){
                try { core.call('load',message.snapshot) }
                catch(e){ return parentPort!.postMessage({error:(e as Error).message,importFailed:true}) }
            }
            const result = operation === 'runtime' ? info : core.call(operation, data,trace,detailed)
            remember(request,{result})
            respond({result},trace)
        } catch (e) {
            parentPort!.postMessage({error: (e as Error).message})
        }
    })
} else {
    // RustSession normally has one request in flight. Start it directly
    // instead of chaining a closure to a settled promise for every message.
    // Only overlapping requests need queue entries. Keep their *arrival*
    // timestamps, and release payloads as each item leaves the queue.
    type Waiting={message:(Message & {snapshot?:Uint8Array})|string,trace?:number[],next?:Waiting}
    let head:Waiting|undefined, tail:Waiting|undefined
    let busy=false
    parentPort!.on('message', message => {
        const trace=profile?[performance.now()]:undefined
        if(busy){
            const next={message,trace}
            if(tail)tail.next=next
            else head=next
            tail=next
            return
        }
        // An idle, validated cache hit does not need an async frame.
        // Never bypass older queued work or a session import.
        if(!sourceRefs && !trace && previous?.eligible && !native?.stopped && message.snapshot===undefined &&
            (typeof message==='string' ? shortSource && message[0]==='r' && message.slice(1)===previous.source :
                message.operation==='run' && message.data===previous.source)){
            respond(previous.reply)
            return
        }
        void drain(message,trace)
    })
    async function drain(message:Waiting['message'],trace?:number[]){
        let snapshot:Uint8Array|undefined
        busy=true
        for(let first=true;first||head;first=false){
            if(!first && head){
                message=head.message
                trace=head.trace
                head=head.next
                if(!head)tail=undefined
            }
            trace?.push(performance.now())
            try {
                snapshot=typeof message==='string'?undefined:message.snapshot
                const request=unpack(message)
                const cached=repeat(request,snapshot)
                if(cached){respond({...cached},trace);continue}
                if(snapshot!==undefined){
                    const load={operation:'load' as const,data:snapshot}
                    try {
                        const reply=await (workerData?.auto ? automatic(load) : executeNative(load))
                        if('error' in reply){
                            parentPort!.postMessage({error:reply.error,importFailed:true})
                            continue
                        }
                    } catch(e) {
                        parentPort!.postMessage({error:(e as Error).message,importFailed:true})
                        continue
                    }
                }
                const stages=detailed?trace:undefined
                const reply=await (workerData?.auto ? automatic(request,stages) : executeNative(request,stages))
                remember(request,reply)
                respond(reply,trace)
            }
            catch (e) { parentPort!.postMessage({ error: (e as Error).message }) }
        }
        busy=false
    }
}
