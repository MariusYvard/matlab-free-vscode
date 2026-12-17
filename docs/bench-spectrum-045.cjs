// Independent spectra: orthogonal cosine bases with known singular values.
// Time the worker request only. Transfer and verification are outside it.
const {session}=require('../test/perf/worker.cjs')
const assert=require('node:assert/strict')
const mod={}
new Function('module',require('../extension/node_modules/esbuild').buildSync({
    entryPoints:[require('node:path').join(__dirname,'../extension/src/Binary.ts')],
    bundle:true,platform:'node',write:false
}).outputFiles[0].text)(mod)
const {matrixFrame,decodeMatrix}=mod.exports
const [engine,before,after]=process.argv.slice(2)
const n=64
async function scenario(calls,width){
    const raw=[[],[]]
    const errors=[0,0]
    for(let k=0;k<111;k++){
        // Each column is a DCT-II basis vector scaled by sigma[j].
        const a=new Float64Array(n*n)
        const sigma=Array.from({length:n},(_,j)=>1+(j+1)/n+(k+1)/1024)
        for(let j=0;j<n;j++){
            const freq=j%width
            const scale=Math.sqrt((freq===0?1:2)/width)*sigma[j]
            for(let i=0;i<width;i++)
                a[j*n+j-freq+i]=scale*Math.cos(Math.PI*(i+0.5)*freq/width)
        }
        for(const h of k%2?[1,0]:[0,1]){
            const call=calls[h]
            await call('putMatrix',matrixFrame('A',n,n,a))
            const start=performance.now()
            await call('run','s=svd(A);')
            const ms=performance.now()-start
            const x=decodeMatrix(await call('getMatrix','s'),'s')
            assert.equal(x.rows,n)
            assert.equal(x.cols,1)
            assert.ok(!x.imag)
            for(let j=0;j<n;j++){
                const e=Math.abs(x.real[j]-sigma[n-1-j])
                assert.ok(e<1e-11)
                errors[h]=Math.max(errors[h],e)
            }
            if(k>=10)raw[h].push(ms)
        }
    }
    return raw.map((samples,i)=>{
        const sorted=[...samples].sort((a,b)=>a-b)
        return {p50:sorted[50],p95:sorted[95],maxAbs:errors[i],raw:samples}
    })
}
session(before,a=>session(after,b=>(async()=>{
    const cases={}
    for(const width of [8,32,64])cases[width]=await scenario([a,b],width)
    for(const call of [a,b])assert.equal((await call('runtime')).engine,engine)
    console.log(JSON.stringify({engine,n,unit:'ms',cases}))
})())).catch(e=>{console.error(e);process.exitCode=1})
