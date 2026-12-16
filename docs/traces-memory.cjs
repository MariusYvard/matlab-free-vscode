// From a MATLAB Free checkout, run node --expose-gc traces-memory.cjs BEFORE/out AFTER/out wasm|native
// Retained JS results only. Native child RSS and UI not included.
const fs=require('node:fs'),path=require('node:path'),assert=require('node:assert/strict')
const {session}=require(path.resolve('test/perf/worker.cjs'))
const {buildSync}=require(path.resolve('extension/node_modules/esbuild'))
const mod={}
new Function('module',buildSync({entryPoints:['extension/src/Binary.ts'],platform:'node',bundle:true,write:false}).outputFiles[0].text)(mod)
const [before,after,engine]=process.argv.slice(2)
const size=()=>{global.gc();const {heapUsed,arrayBuffers,rss}=process.memoryUsage();return {heapUsed,arrayBuffers,rss}}
async function sample(mode){
    return session(path.join(mode==='json'?before:after,'worker.js'),async call=>{
        const model=(await call('diagram',fs.readFileSync('examples/moteur.mdl'))).systems[0]
        const input=JSON.stringify([model,2,.0001,1])
        let bytes
        const compute=async()=>{
            if(mode==='json') return await call('simulate',input)
            const frame=await call('simulateBinary',input)
            bytes=frame.byteLength
            return mod.exports.decodeTraces(frame,mode==='views')
        }
        for(let i=0;i<5;i++)await compute()
        assert.equal((await call('runtime')).engine,engine)
        const retained=[],base=size()
        for(let i=0;i<24;i++)retained.push(await compute())
        const end=size()
        for(const v of retained){
            assert.equal(v.time.length,20001)
            assert.ok(Math.abs(v.traces[0].values.at(-1)-6*(1-Math.exp(-2)*(Math.cos(2)+Math.sin(2))))<1e-7)
        }
        const first=retained[0]
        if(!bytes)bytes=Buffer.byteLength(JSON.stringify(first))
        // A transferred ArrayBuffer is not necessarily counted on the receiving
        // thread. Count each retained backing store exactly once and keep
        // heapUsed, arrayBuffers and RSS separate.
        const stores=new Set()
        for (const result of retained) {
            for(const column of [result.time,...result.traces.map(t=>t.values)]) {
                if(ArrayBuffer.isView(column)) stores.add(column.buffer)
            }
        }
        if(mode==='views') assert.equal(stores.size,24)
        const retainedBuffers=[...stores].reduce((total,buf)=>total+buf.byteLength,0)
        return {mode,bytes,base,end,heapDelta:end.heapUsed-base.heapUsed,retainedBuffers}
    })
}
;(async()=>{
    const runs=[]
    for(const mode of ['json','arrays','views','views','arrays','json'])runs.push(await sample(mode))
    console.log(JSON.stringify({engine,version:process.version,count:24,runs},null,2))
})().catch(err=>{console.error(err);process.exitCode=1})
