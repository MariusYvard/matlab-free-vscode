// Whole-command benchmark. See the 0.21.0 protocol in performances.md for entry.js.
const {Worker}=require('node:worker_threads')
const {performance}=require('node:perf_hooks')
const fs=require('node:fs')
const path=require('node:path')
const file='entry.js'
const worker=new Worker(path.resolve(file))
function call(operation,data){
    return new Promise((resolve,reject)=>{
        const fail=err=>{worker.off('message',done);reject(err)}
        const done=({error,result})=>{
            worker.off('error',fail)
            if(error)reject(Error(error))
            else resolve(result)
        }
        worker.once('error',fail)
        worker.once('message',done)
        worker.postMessage({operation,data})
    })
}
async function run(){
    await call('run','a=ones(1,131072);')
    for(let i=0;i<250;i++) await call('run','b=a;')
    console.log(require('node:crypto').createHash('sha256').update(await call('save','')).digest('hex'))
}
run().catch(e=>{console.error(e);process.exitCode=1}).finally(()=>worker.terminate())
