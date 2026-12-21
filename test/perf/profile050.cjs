// Run with two trusted extracted extension/out directories, portable first.
// All clocks are Node performance.now() in the same process, across threads.
const {Worker}=require('node:worker_threads')
const {once}=require('node:events')
const path=require('node:path')
const assert=require('node:assert/strict')
const binary={}
new Function('module',require('../../extension/node_modules/esbuild').buildSync({
    entryPoints:[path.resolve(__dirname,'../../extension/src/Binary.ts')],
    bundle:true,platform:'node',write:false
}).outputFiles[0].text)(binary)
async function profile(dir,engine){
    const worker=new Worker(path.resolve(dir,'worker.js'),{workerData:{profile:true}})
    const samples=[]
    try{
        async function send(operation,data){
            const done=once(worker,'message')
            const start=performance.now()
            worker.postMessage({operation,data})
            const [{trace,result,error}]=await done
            const end=performance.now()
            if(error)throw Error(error)
            let matrix
            if(operation==='getMatrix')matrix=binary.exports.decodeMatrix(result,'answer')
            const decoded=performance.now()
            if(matrix){
                assert.equal(matrix.real.length,16384)
                assert.equal(matrix.real[0],1)
                assert.equal(matrix.real[16383],16384)
            }
            const points=[start,...trace,end,decoded]
            if(operation!=='runtime'){
                assert.equal(trace.length,engine==='wasm'?4:3)
                samples.push(points.slice(1).map((v,i)=>v-points[i]))
            }
            return result
        }
        assert.equal((await send('runtime','')).engine,engine)
        for(let i=0;i<110;i++){
            await send('run','answer=reshape(1:16384,128,128);')
            await send('getMatrix','answer')
        }
        const stages=engine==='wasm'?['dispatch','input','rust','output','return','decode']:
            ['dispatch','queue','nativeRoundTrip','return','decode']
        return {stages,run:samples.slice(20).filter((_,i)=>!(i%2)),getMatrix:samples.slice(20).filter((_,i)=>i%2)}
    }finally{await worker.terminate()}
}
;(async()=>console.log(JSON.stringify({unit:'ms',node:process.version,
    wasm:await profile(process.argv[2],'wasm'),native:await profile(process.argv[3],'native')})))()
    .catch(e=>{console.error(e);process.exitCode=1})
