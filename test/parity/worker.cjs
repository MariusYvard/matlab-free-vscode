// Exercise the worker shipped in a local, trusted build.
const fs=require('node:fs')
const {Worker}=require('node:worker_threads')
const [workerFile,operation,source,...args]=process.argv.slice(2)
const auto = process.env.MFV_EXPECT === 'auto'
const worker=new Worker(workerFile,{workerData:{auto}})
function call(operation,data){
    return new Promise((resolve,reject)=>{
        worker.once('message',({error,result})=>error?reject(Error(error)):resolve(result))
        worker.postMessage({operation,data})
    })
}
async function main(){
    const bytes=fs.readFileSync(source)
    if(operation==='run'&&args[0]==='--save'){
        await call('run',bytes)
        fs.writeFileSync(args[1],await call('save',''),{flag:'wx'})
    }else if(operation==='simulate'){
        const {systems}=await call('diagram',bytes)
        for(const option of args.slice(3)){
            const solver=/^solver=(adaptive|fixed|stiff)$/.exec(option)
            if(!solver) throw Error('Unsupported simulation option')
            systems[0].solver=solver[1]
        }
        const result=await call('simulate',JSON.stringify([systems[0],Number(args[0]),Number(args[1]),Number(args[2]??1)]))
        process.stdout.write(JSON.stringify(result))
    }else throw Error('Unsupported parity command')
    const info = await call('runtime')
    if (auto ? !info.last || !info.reason.startsWith('Auto') : info.engine !== (process.env.MFV_EXPECT || 'wasm')) throw Error(JSON.stringify(info))
}
main().catch(e=>{console.error(e);process.exitCode=1}).finally(()=>worker.terminate())
