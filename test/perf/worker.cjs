// Read and parse each model once, measuring requests against the actual VSIX worker.
const {Worker}=require('node:worker_threads')
const {performance}=require('node:perf_hooks')
const fs=require('node:fs')
const path=require('node:path')
const [file,out,model,backend='vsix']=process.argv.slice(2)

const auto = require.main === module && backend === 'auto'
async function session(file,run,workerData={auto},autoEngine='wasm'){
    const worker=new Worker(path.resolve(file),{workerData})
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
    try {
        const result = await run(call)
        if (require.main === module) {
            const info = await call('runtime')
            if (info.engine !== (auto ? autoEngine : backend === 'native' ? 'native' : 'wasm')) throw Error(JSON.stringify(info))
        }
        return result
    } finally { await worker.terminate() }
}

async function main(){
    const adapter={}
    const {buildSync}=require('../../extension/node_modules/esbuild')
    new Function('module',buildSync({
        entryPoints:[path.join(__dirname,'../../extension/src/Binary.ts')],
        platform:'node',bundle:true,write:false
    }).outputFiles[0].text)(adapter)
    const samples={cold:[],warm:[]}
    for(let i=0;i<11;i++){
        const start=performance.now()
        await session(file,async call=>{
            await call('run','a=1+1;')
            samples.cold.push(performance.now()-start)
        })
    }
    await session(file,async call=>{
        for(let i=0;i<36;i++){
            const start=performance.now()
            await call('run','a=1+1;')
            if(i>=5)samples.warm.push(performance.now()-start)
        }
    })
    const portable = process.platform === 'win32'
        ? ['matrix','power','fourier','filtering','response','drift','sweep','changing','primefft','vector']
        : process.platform === 'linux' && process.arch === 'x64' ? ['vector','power'] : ['fourier','sweep','changing','primefft','vector','power']
    for(const key of ['matrix','large','power','fourier','filtering','singular','response','simulation','drift','sweep','solve','vector','changing','primefft','varysvd','rankpair']){
        await session(file,async call=>{
            const sim=key==='simulation'
            const data=sim?JSON.stringify([(await call('diagram',fs.readFileSync(model))).systems[0],2,0.01,1]):
                fs.readFileSync(path.join(__dirname,key+'.m'),'utf8')
            const times=[]
            let result
            for(let i=0;i<36;i++){
                const source = ['drift','sweep','solve','changing','primefft','varysvd','rankpair'].includes(key) ? 'pass='+(i+1)+';\n'+data : data
                const start=performance.now()
                result=sim ? adapter.exports.decodeTraces(await call('simulateBinary',source)) : await call('run',source)
                if(i>=5)times.push(performance.now()-start)
            }
            samples[key]=times
            if(sim)fs.writeFileSync(path.join(out,backend+'-simulation.json'),JSON.stringify(result.traces[0].values))
            else fs.writeFileSync(path.join(out,backend+'-'+key+'.mat'),await call('save',''))
        },undefined,portable.includes(key) ? 'wasm' : 'native')
    }
    fs.writeFileSync(path.join(out,backend+'.json'),JSON.stringify(samples))
}
module.exports = {session}
if (require.main === module) main().catch(e=>{console.error(e);process.exitCode=1})
