import { join } from 'node:path'
import { operations, Operation, binaryReply, scriptText, SummaryText } from './Core'
import type { ChildProcessByStdio } from 'node:child_process'
import type { Readable, Writable } from 'node:stream'

declare const MFV_TARGET: string
type Pipe = ChildProcessByStdio<Writable, Readable, null>
type Pending = { resolve: (value: Buffer) => void, reject: (error: Error) => void }
const empty=Buffer.alloc(0)

// One request in flight. Pipe reads can split either the header or the payload.
export class Native {
    private pending?: Pending
    private header = Buffer.alloc(4)
    private body?: Buffer
    private inlineHeader?: Buffer
    // Tiny, bounded direct-mapped cache. Adjacent script lengths (e.g.
    // 99 -> 100) and alternating requests do not evict each other.
    private frames: (Buffer | undefined)[] = new Array(16)
    private offset = 0
    private timer?: NodeJS.Timeout
    private closed = false
    private delta=false
    private priorOp?:Operation
    private source?:string
    private previous?:string

    static async open(profile=false) {
        if (!MFV_TARGET || MFV_TARGET !== process.platform + '-' + process.arch) return
        const { spawn } = require('node:child_process') as typeof import('node:child_process')
        const exe = join(__dirname, process.platform === 'win32' ? 'mfv-worker.exe' : 'mfv-worker')
        const pipe = spawn(exe, [profile ? '--profile-v2' : '--delta-v4'], { stdio: ['pipe', 'pipe', 'ignore'], windowsHide: true, cwd: __dirname })
        const native = new Native(pipe,profile)
        await native.wait(5000)
        return native
    }

    private constructor(private pipe: Pipe, private profile: boolean) {
        const stop = () => this.close()
        pipe.on('error', stop).on('exit', stop)
        pipe.stdin.on('error', stop)
        pipe.stdout.on('error', stop).on('end', stop).on('data', chunk => this.read(chunk))
    }

    get stopped() { return this.closed }

    close() {
        if (this.closed) return
        this.closed = true
        clearTimeout(this.timer)
        this.pending?.reject(Error('Moteur natif indisponible'))
        this.pending = undefined
        this.pipe.kill()
    }

    private wait(ms: number) {
        return new Promise<Buffer>((resolve, reject) => {
            if (this.closed) return reject(Error('Moteur arrêté'))
            this.pending = { resolve, reject }
            // The handshake uses a different deadline. During a burst,
            // refresh one watchdog instead of scheduling a timer per frame.
            if(!this.ready){
                this.timer=setTimeout(()=>{
                    reject(Error('MFV_HANDSHAKE_TIMEOUT'))
                    this.close()
                },ms)
            }else if(this.timer)this.timer.refresh()
            else this.timer=setTimeout(()=>{
                this.timer=undefined
                if(this.pending)this.close()
            },ms).unref()
        })
    }

    private ready = false
    private read(chunk: Buffer) {
        // A complete reply needs neither a header copy nor a separate
        // allocation. Only accept the exact announced size. A fragmented
        // header, a body in progress or an invalid size takes the slow path.
        const prefix=this.header.length
        if(this.ready && this.pending && !this.body && !this.offset && chunk.length>prefix &&
            chunk.length-prefix<=256*1024*1024 && Math.abs(chunk.readInt32LE(prefix-4))===chunk.length-prefix){
            this.inlineHeader=chunk
            this.pending.resolve(chunk.subarray(prefix))
            this.pending=undefined
            return
        }
        let start = 0
        while (start < chunk.length) {
            if (!this.pending) return this.close()
            const dst = this.body ?? this.header
            const n = chunk.copy(dst, this.offset, start)
            start += n
            this.offset += n
            if (this.offset < dst.length) return
            this.offset = 0
            if (!this.ready) {
                const magic=dst.toString()
                this.delta=!this.profile && magic==='MFV4'
                if (!this.delta && magic !== (this.profile?'MFV2':'MFV1')) return this.close()
                clearTimeout(this.timer)
                this.timer=undefined
                this.ready = true
                if(this.profile)this.header=Buffer.alloc(12)
            } else if (!this.body) {
                const size = Math.abs(dst.readInt32LE(this.profile?8:0))
                if(!size && this.delta && this.previous!==undefined){
                    this.pending.resolve(empty)
                    this.pending=undefined
                    continue
                }
                if (!size || size > 256 * 1024 * 1024) return this.close()
                // Small frames usually arrive in one read. Keep a view until
                // decoding finishes instead of allocating and copying the body.
                if (chunk.length - start === size) {
                    this.pending.resolve(chunk.subarray(start))
                    this.pending = undefined
                    return
                }
                // A fragmented binary frame can be transferred as soon as it
                // is complete. Keep tiny replies in the normal Node pool.
                this.body = size >= 1024 ? Buffer.allocUnsafeSlow(size) : Buffer.allocUnsafe(size)
                continue
            }
            this.pending.resolve(dst)
            this.pending = this.body = undefined
        }
    }

    // Private to this worker. postMessage clones the report, and the engine
    // still runs every changing script, even when variable metadata is equal.
    private compactRun?:SummaryText
    private summary?:{bytes:Buffer,report:unknown}

    async request(operation: Operation, input: Uint8Array|string, compact=false, compactSequence=false, trace?:number[]) {
        if (this.closed) throw Error('Moteur arrêté')
        const index=operations.indexOf(operation)
        if(index<0)throw Error('Opération inconnue')
        if(this.pending)throw Error('Requête native en cours')
        if(typeof input==='string' && input.length>4096)throw Error('Source courte attendue')
        const source=this.delta && typeof input==='string' && (operation==='run'||operation==='chartSource'||operation==='projectSource')
            ? input : undefined
        const repeat=source!==undefined && operation===this.priorOp && source===this.source
        this.source=source
        this.priorOp=operation
        const length=repeat?0:typeof input==='string'?Buffer.byteLength(input):input.length
        // Avoid copying large MAT, XLSX or SLX payloads into a second frame.
        const separate = typeof input!=='string' && length >= 65536
        // A reply acknowledges consumption of the entire request by Rust.
        // There is only one operation in flight, so consecutive UTF-8 scripts
        // of equal byte length can reuse an exact-sized frame. The journal
        // retains the immutable source, never this transport buffer.
        const size=separate ? 8 : 8+length
        let frame:Buffer
        if(size<=4104){
            const slot=size&15
            const prior=this.frames[slot]
            frame=prior?.length===size ? prior : (this.frames[slot]=Buffer.allocUnsafe(size))
        }else frame=Buffer.allocUnsafe(size)
        frame.writeUInt32LE(repeat?0x80000000+index:index)
        frame.writeUInt32LE(length, 4)
        if (typeof input==='string') { if(!repeat)frame.write(input,8) }
        else if (!separate) frame.set(input, 8)
        trace?.push(performance.now())
        const reply = this.wait(8500)
        this.pipe.stdin.write(frame)
        if (separate) this.pipe.stdin.write(input)
        const bytes = await reply
        const header=this.inlineHeader??this.header
        this.inlineHeader=undefined
        if(this.delta){
            // A header-only reply acknowledges a new execution. Only the
            // bounded metadata are identical. Never expose a mutable template.
            if(!bytes.length){
                if(this.previous===undefined||!(operation==='run'||operation==='projectSource'||operation==='chartSource'))
                    throw Error('Réponse native différentielle sans référence')
                return {result:compact?this.previous:JSON.parse(this.previous)}
            }
            this.previous=undefined
            if(header.readInt32LE()>=0 && bytes.length<=8192 && scriptText(operation,bytes)){
                const text=bytes.toString()
                if(text.startsWith('{"text":"","plots":[],"vars":['))this.previous=text
                return {result:compact?text:JSON.parse(text)}
            }
        }
        if(trace && this.profile)trace.push(performance.now(),Number(header.readBigUInt64LE())/1e6)
        if (header.readInt32LE(this.profile?8:0) < 0) return { error: bytes.toString() }
        if (compactSequence && operation==='sequence' && bytes.length<=65536) return {result:bytes.toString()}
        if (compact&&scriptText(operation,bytes)) {
            return {result:(this.compactRun??=new SummaryText()).decode(bytes)}
        }
        if (!binaryReply(operation,bytes)) {
            // Compare exact UTF-8 before allocating a JS string. The saved
            // copy has its own backing store, never a retained pipe chunk.
            if(operation==='run' && this.summary?.bytes.equals(bytes))return {result:this.summary.report}
            const json=bytes.toString()
            if(operation==='run' && bytes.length<=8192 && json.startsWith('{"text":"","plots":[],"vars":[')){
                const report=JSON.parse(json)
                this.summary={bytes:Buffer.from(bytes),report}
                return {result:report}
            }
            this.summary=undefined
            return { result: JSON.parse(json) }
        }
        // A complete, dedicated body can be handed directly to the port.
        // Never transfer a slice of a pipe chunk or the shared Buffer pool.
        const owned = bytes.byteLength === bytes.buffer.byteLength && bytes.byteOffset === 0 && bytes.length >= 1024
        return { result: owned ? bytes : Uint8Array.from(bytes) }
    }
}
