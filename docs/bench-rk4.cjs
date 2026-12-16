// Usage: node docs/bench-rk4.cjs old.wasm [new.wasm]
// Direct WASM invocations, including model compilation and binary trace packing.
const fs=require('node:fs')
const path=require('node:path')
const assert=require('node:assert/strict')
const engines=process.argv.slice(2).map(file=>{
    const api=new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(file))).exports
    return (op,data)=>{
        const ptr=api.reserve(data.length)
        new Uint8Array(api.memory.buffer,ptr,data.length).set(data)
        const n=api.process(op)
        if(n<0)throw Error(Buffer.from(api.memory.buffer,api.output(),-n).toString())
        return Buffer.from(api.memory.buffer,api.output(),n)
    }
})
assert.ok(engines.length===1||engines.length===2)
for(const [file,n,solver] of [
    ['moteur',20000,'fixed'],['moteur',200,'fixed'],['moteur',2000,'adaptive'],['feedback',2000,'fixed'],
    ['asservissement',20000,'fixed'],['asservissement',2000,'adaptive']
]){
    const mdl=fs.readFileSync(path.join(__dirname,'../examples/',file+'.mdl'))
    const system=JSON.parse(engines[0](12,mdl)).systems[0]
    const input=Buffer.from(JSON.stringify([{...system,solver},2,2/n,1]))
    const reference=Buffer.from(engines[0](27,input))
    assert.equal(reference.subarray(0,4).toString(),'MFT1')
    assert.equal(reference.readUInt32LE(8),n+1)
    const offset=Math.ceil((16+reference.readUInt32LE(4))/8)*8
    let maxError=0
    for(let i=0;i<=n;i++){
        const t=reference.readDoubleLE(offset+i*8)
        assert.ok(Math.abs(t-2*i/n)<1e-14)
        const closed=1-Math.exp(-2*Math.max(0,t-.5))
        const exact=file==='moteur'?[6*(1-Math.exp(-t)*(Math.cos(t)+Math.sin(t)))]:
            file==='feedback'?[closed,closed,t>=.5?1:0]:[1-(1+t)*Math.exp(-t),t*Math.exp(-t)]
        assert.equal(reference.length,offset+(n+1)*(1+exact.length)*8)
        exact.forEach((value,k)=>{
            const y=reference.readDoubleLE(offset+((k+1)*(n+1)+i)*8)
            maxError=Math.max(maxError,Math.abs(y-value))
        })
    }
    assert.ok(maxError<1e-7)
    const samples=engines.map(()=>[])
    for(let i=0;i<62;i++){
        for(const j of engines.length===1?[0]:i%2?[1,0]:[0,1]){
            const start=performance.now()
            const bytes=engines[j](27,input)
            if(i>=11)samples[j].push(performance.now()-start)
            assert.ok(bytes.equals(reference),file+' '+solver+' MFT1 mismatch, iteration '+i)
        }
    }
    const stats=samples.map(raw=>{
        const sorted=[...raw].sort((a,b)=>a-b)
        return {p50:sorted[25],p95:sorted[48],raw}
    })
    console.log(JSON.stringify({file,n,solver,maxError,unit:'ms',node:process.version,stats}))
}
