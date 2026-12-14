import { parentPort } from 'worker_threads'
import { Core } from './Core'

const core = new Core()
parentPort!.on('message', ({ operation, data }) => {
    try {
        parentPort!.postMessage({ result: core.call(operation, data) })
    } catch (e) {
        parentPort!.postMessage({ error: (e as Error).message })
    }
})
