import { Worker } from 'worker_threads'
import { join } from 'path'
import type { Operation } from './Core'

// Serialize operations so that selections observe the last successful workspace.
export class RustSession {
    private worker?: Worker
    private queue = Promise.resolve()
    private disposed = false

    call(operation: Operation, data: Uint8Array | string = '') {
        const task = this.queue.then(() => this.execute(operation, data))
        this.queue = task.then(() => {}, () => {})
        return task
    }

    private execute(operation: Operation, data: Uint8Array | string): Promise<any> {
        if (this.disposed) throw Error('Session fermée')
        const worker = this.worker ??= new Worker(join(__dirname, 'worker.js'))
        return new Promise((resolve, reject) => {
            const cleanup = () => {
                clearTimeout(timer)
                worker.off('message', message)
                worker.off('error', fail)
                worker.off('exit', exit)
            }
            const fail = (error: Error) => {
                cleanup()
                this.worker = undefined
                void worker.terminate()
                reject(Error(error.message + ' — session Rust réinitialisée.'))
            }
            const exit = () => fail(Error('Arrêt du moteur'))
            const message = ({ result, error }: any) => {
                cleanup()
                if (error) reject(Error(error))
                else resolve(result)
            }
            const timer = setTimeout(() => fail(Error('Délai de calcul dépassé (10 s)')), 10000)
            worker.once('message', message)
            worker.once('error', fail)
            worker.once('exit', exit)
            worker.postMessage({ operation, data })
        })
    }

    dispose() {
        this.disposed = true
        void this.worker?.terminate()
    }
}
