import { readFileSync } from 'fs'
import { join } from 'path'

export const operations = ['run', 'inspect', 'load', 'save', 'extract', 'frames', 'project', 'loadCsv', 'loadXlsx', 'saveCsv', 'saveXlsx', 'analyze', 'diagram', 'figure', 'simulate', 'models', 'saveSlx', 'toolbox', 'component', 'validateMex', 'modelBindings', 'importTraces', 'action', 'projectSource', 'simulateProject', 'evaluateBatch', 'sequence', 'simulateBinary', 'projectBinary', 'putMatrix', 'getMatrix', 'importBinary','chartSource','chartProject','chartFile','restoreCheckpoint'] as const
export function binaryReply(op:Operation, bytes:Buffer) {
    if(op==='chartSource'||op==='chartProject'||op==='chartFile')
        return bytes.length>=8 && bytes.readUInt32BE(0)===0x4d465031
    return op.startsWith('save') || op==='simulateBinary' || op==='projectBinary' || op==='getMatrix'
}
export function sequenceFrame(scripts: readonly string[]) {
    if (!Array.isArray(scripts) || !scripts.length || scripts.length > 32)
        throw Error('Séquence de 1 à 32 scripts attendue')
    let size = 0
    for (const script of scripts) {
        if (typeof script !== 'string') throw Error('Source texte attendue')
        size += 4 + Buffer.byteLength(script)
        if (size > 1024 * 1024) throw Error('Séquence supérieure à 1 Mio')
    }
    // Dedicated backing store. The caller retains the original strings.
    const frame = Buffer.alloc(size)
    let offset = 0
    for (const script of scripts) {
        const n = frame.write(script,offset+4)
        frame.writeUInt32LE(n,offset)
        offset += 4 + n
    }
    return frame
}
export type Operation = typeof operations[number]
// A one-byte UTF-8 length plus three NULs is exactly the existing u32 LE
// header. Pack short sequences into a single string for the message port.
// Fall back to the transferable binary frame for longer scripts.
export function sequenceSource(scripts:readonly string[]){
    if(!Array.isArray(scripts)||!scripts.length||scripts.length>32)return sequenceFrame(scripts)
    let frame=''
    for(const script of scripts){
        if(typeof script!=='string'||script.length>=128)return sequenceFrame(scripts)
        const n=Buffer.byteLength(script)
        if(n>=128)return sequenceFrame(scripts)
        frame+=String.fromCharCode(n,0,0,0)+script
    }
    return frame
}
// Only negotiated with RustSession. Forward a complete script reply as text
// instead of building a variable tree in the worker and cloning it to the host.
// Missing dependencies, errors, binary frames and older workers keep their ABI.
export function scriptText(operation:Operation, bytes:Buffer) {
    return (operation==='run'||operation==='projectSource'||operation==='chartSource') &&
        bytes.length>=8 && bytes.length<=65536 &&
        bytes.readUInt32BE(0)===0x7b227465 && bytes.readUInt32BE(4)===0x7874223a // {"text":
}
// Own the bytes before retaining them. A pipe may share its read chunk,
// and the next WASM call may overwrite or detach the current output view.
export class SummaryText {
    private bytes?:Buffer
    private text=''
    decode(data:Buffer){
        if(data.length>8192)return data.toString()
        if(this.bytes?.equals(data))return this.text
        const text=data.toString()
        if(text.startsWith('{"text":"","plots":[],"vars":[')){
            if(this.bytes?.length!==data.length)this.bytes=Buffer.allocUnsafe(data.length)
            this.bytes.set(data)
            this.text=text
        }
        return text
    }
}
export function encode(operation: Operation, data: Uint8Array | string) {
    if (!operations.includes(operation)) throw Error('Opération inconnue')
    const input = typeof data === 'string' ? Buffer.from(data) : data
    const limit=operation==='toolbox'?128:operation==='sequence'?1:32
    if (input.length > limit * 1024 * 1024) throw Error('Limite de '+limit+' Mio dépassée.')
    return input
}

interface Exports {
    memory: WebAssembly.Memory
    reserve(length: number): number
    process(op: number): number
    output(): number
}

let compiled: WebAssembly.Module | undefined
let preparing: Promise<WebAssembly.Module> | undefined
export class Core {
    // The extension host must not synchronously read or compile the module.
    static async prepare(){
        if(compiled)return
        preparing ??= require('node:fs/promises').readFile(join(__dirname,'mfv_core.wasm'))
            .then((bytes:Uint8Array)=>WebAssembly.compile(bytes as Uint8Array<ArrayBuffer>))
        try { compiled=await preparing } finally { preparing=undefined }
    }
    private api: Exports
    // Keep at most one short view per direction. Never expose a view to
    // callers and invalidate it when reserve/process grows linear memory.
    private inputView?:Buffer
    private outputView?:Buffer
    private summary?:{json:string,report:unknown}
    private compactSummary?:SummaryText
    constructor(private compact=false,private splitFigures=false,private compactSequence=false,private workerOnly=false) {
        compiled ??= new WebAssembly.Module(readFileSync(join(__dirname, 'mfv_core.wasm')))
        this.api = new WebAssembly.Instance(compiled).exports as unknown as Exports
    }
    call(operation: Operation, data: Uint8Array | string = '', trace?:number[],detailed=false) {
        if(trace&&detailed)trace.push(this.api.memory.buffer.byteLength)
        const index = operations.indexOf(operation)
        if(index < 0) throw Error('Opération inconnue')
        if(typeof data==='string' && data.length<=4096){
            // reserve() can grow memory. Only create a view after the call.
            const length=Buffer.byteLength(data)
            const address=this.api.reserve(length)
            if(length){
                const memory=this.api.memory.buffer
                let view=this.inputView
                if(!view||view.buffer!==memory||view.byteOffset!==address||view.length!==length)
                    this.inputView=view=Buffer.from(memory,address,length)
                view.write(data)
            }
        }else{
            const input = encode(operation, data)
            const address = this.api.reserve(input.length)
            new Uint8Array(this.api.memory.buffer, address, input.length).set(input)
        }
        trace?.push(performance.now())
        const n = this.api.process(index)
        trace?.push(performance.now())
        if(trace&&detailed)trace.push(this.api.memory.buffer.byteLength)
        const address=this.api.output(),memory=this.api.memory.buffer,length=Math.abs(n)
        let output=this.outputView
        if(!output||output.buffer!==memory||output.byteOffset!==address||output.length!==length){
            output=Buffer.from(memory,address,length)
            this.outputView=length<=8192?output:undefined
        }
        if (n < 0) throw Error(output.toString())
        if(this.compactSequence&&operation==='sequence'&&output.length<=65536)return output.toString()
        if(this.compact&&scriptText(operation,output))return (this.compactSummary??=new SummaryText()).decode(output)
        if(this.splitFigures&&(operation==='chartSource'||operation==='chartProject'||operation==='chartFile')&&binaryReply(operation,output)){
            // WASM owns the frame until the next call. Copy only coordinates
            // into a transferable, never the workspace header or spare memory.
            const end=8+output.readUInt32LE(4), start=Math.ceil(end/8)*8
            if(start>output.length||output.length%8)throw Error('Trame de figures tronquée')
            return {figureHeader:output.toString('utf8',8,end),values:Uint8Array.from(output.subarray(start)).buffer}
        }
        if(binaryReply(operation,output))return Uint8Array.from(output)
        const json=output.toString()
        // Only a worker has the structured-clone boundary. Never share a
        // mutable summary with API consumers or retain any WASM memory.
        if(this.workerOnly&&operation==='run'&&length<=8192&&json.startsWith('{"text":"","plots":[],"vars":[')){
            if(this.summary?.json===json)return this.summary.report
            const report=JSON.parse(json)
            this.summary={json,report}
            return report
        }
        return JSON.parse(json)
    }
}
