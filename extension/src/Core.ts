import { readFileSync } from 'fs'
import { join } from 'path'

export const operations = ['run', 'inspect', 'load', 'save', 'extract', 'frames', 'project', 'loadCsv', 'loadXlsx', 'saveCsv', 'saveXlsx', 'analyze', 'diagram', 'figure', 'simulate', 'models', 'saveSlx', 'toolbox', 'component', 'validateMex', 'modelBindings', 'importTraces', 'action', 'projectSource', 'simulateProject', 'evaluateBatch'] as const
export type Operation = typeof operations[number]
export function encode(operation: Operation, data: Uint8Array | string) {
    if (!operations.includes(operation)) throw Error('Opération inconnue')
    const input = typeof data === 'string' ? Buffer.from(data) : data
    const limit=operation==='toolbox'?128:32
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
export class Core {
    private api: Exports
    constructor() {
        compiled ??= new WebAssembly.Module(readFileSync(join(__dirname, 'mfv_core.wasm')))
        this.api = new WebAssembly.Instance(compiled).exports as unknown as Exports
    }
    call(operation: Operation, data: Uint8Array | string = '') {
        const input = encode(operation, data)
        const address = this.api.reserve(input.length)
        new Uint8Array(this.api.memory.buffer, address, input.length).set(input)
        const n = this.api.process(operations.indexOf(operation))
        const output = Buffer.from(this.api.memory.buffer, this.api.output(), Math.abs(n))
        if (n < 0) throw Error(output.toString())
        return operation.startsWith('save') ? Uint8Array.from(output) : JSON.parse(output.toString())
    }
}
