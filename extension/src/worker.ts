import { parentPort, workerData } from 'worker_threads'
import { Core, encode, Operation } from './Core'
import { Native } from './Native'

type Request = { operation: Operation, data: Uint8Array | string }
let native: Native | undefined
let wasm: Core | undefined
let reason = ''
const changes = new Set<Operation>(['run','projectSource','project','load','loadCsv','loadXlsx','importTraces'])
const journal: Request[] = []
let size = 0

// Only committed, self-contained requests are replayable. Project requests include
// the resolved source files. No editor callbacks or disk reads during recovery.
function recover(why: string) {
    const next = new Core()
    for (const item of journal) {
        if (next.call(item.operation, item.data)?.missing) throw Error('Restauration incomplète du projet')
    }
    native?.close()
    native = undefined
    wasm = next
    reason = why
    journal.length = size = 0
}

async function execute({ operation, data = '' }: Request | {operation:'runtime',data?:string}) {
    if (!native && !wasm) {
        try { native = await Native.open() }
        catch { reason = 'Démarrage natif impossible' }
        if (!native) recover(reason || 'Édition portable ou plateforme différente')
    }
    if (native?.stopped) recover('Interruption du moteur natif, session rejouée')
    if (operation === 'runtime') return { result: { engine: native ? 'native' : 'wasm', reason } }
    if (native) {
        const input = encode(operation, data)
        const mutates = changes.has(operation)
        if (mutates && (size + input.length > 32 * 1024 * 1024 || journal.length >= 1024)) {
            recover('Limite du journal de session atteinte')
        } else {
            try {
                const reply = await native.request(operation, input)
                if (mutates && !('error' in reply) && !reply.result?.missing) {
                    const clear = (operation === 'run' || operation === 'projectSource') && input.length <= 64 && /^\s*clear\s*;?\s*$/.test(Buffer.from(input).toString())
                    if (clear || operation === 'load') journal.length = size = 0
                    if (!clear) {
                        // The message port already cloned incoming byte arrays.
                        const owned = input.buffer instanceof ArrayBuffer && input.buffer.byteLength === input.length
                        journal.push({operation, data: owned || typeof data === 'string' ? input : Uint8Array.from(input)})
                        size += input.length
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

// Both engines create a detached-from-session Uint8Array for binary exports.
// Transfer its standalone backing store instead of cloning it a second time.
function respond(reply: { result?: unknown, error?: string }) {
    const data = reply.result
    if (data instanceof Uint8Array && data.buffer instanceof ArrayBuffer && data.byteLength === data.buffer.byteLength) {
        parentPort!.postMessage(reply, [data.buffer])
    } else {
        parentPort!.postMessage(reply)
    }
}

declare const MFV_TARGET: string
if (!MFV_TARGET || workerData?.wasm) {
    // MessagePort FIFO already serializes synchronous WASM operations.
    const core = new Core()
    const info = {engine: 'wasm', reason: workerData?.wasm ? 'WebAssembly sélectionné' : 'Édition portable'}
    parentPort!.on('message', ({operation, data}) => {
        try {
            const result = operation === 'runtime' ? info : core.call(operation, data)
            respond({result})
        } catch (e) {
            parentPort!.postMessage({error: (e as Error).message})
        }
    })
} else {
    let queue = Promise.resolve()
    parentPort!.on('message', request => {
        queue = queue.then(async () => {
            try { respond(await execute(request)) }
            catch (e) { parentPort!.postMessage({ error: (e as Error).message }) }
        })
    })
}
