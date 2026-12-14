import { readFileSync } from 'fs'
import { join } from 'path'

const operations = ['run', 'inspect', 'load', 'save', 'extract', 'frames', 'project', 'loadCsv', 'loadXlsx', 'saveCsv', 'saveXlsx', 'analyze', 'diagram', 'figure', 'simulate', 'models', 'saveSlx'] as const
export type Operation = typeof operations[number]
interface Exports {
    memory: WebAssembly.Memory
    reserve(length: number): number
    process(op: number): number
    output(): number
}

let compiled: WebAssembly.Module | undefined
export class Core {
    private api: Exports
    constructor() {
        compiled ??= new WebAssembly.Module(readFileSync(join(__dirname, 'mfv_core.wasm')))
        this.api = new WebAssembly.Instance(compiled).exports as unknown as Exports
    }
    call(operation: Operation, data: Uint8Array | string = '') {
        const input = typeof data === 'string' ? Buffer.from(data) : data
        if (input.length > 32 * 1024 * 1024) throw Error('Limite de 32 Mio dépassée.')
        const address = this.api.reserve(input.length)
        new Uint8Array(this.api.memory.buffer, address, input.length).set(input)
        const n = this.api.process(operations.indexOf(operation))
        const output = Buffer.from(this.api.memory.buffer, this.api.output(), Math.abs(n))
        if (n < 0) throw Error(output.toString())
        return operation.startsWith('save') ? Uint8Array.from(output) : JSON.parse(output.toString())
    }
}
