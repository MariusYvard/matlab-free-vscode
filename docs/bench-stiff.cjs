// Usage: node docs/bench-stiff.cjs old.wasm [new.wasm]
// Direct calls, including compilation of the decoded model and MFT1 packing.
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
const solver='stiff'
for(const [file,n,tolerance,exact] of [
    ['feedback',1000,3e-7,t=>{
        const y=-Math.expm1(-2*Math.max(0,t-.5))
        return [y,y,t>=.5?1:0]
    }],
    ['asservissement',2000,1e-7,t=>[1-(1+t)*Math.exp(-t),t*Math.exp(-t)]],
    ['raide',2000,2e-5,t=>[Math.exp(-t),(1000*Math.exp(-t)-Math.exp(-1000*t))/999]]
]){
    const mdl=fs.readFileSync(path.join(__dirname,'../examples/',file+'.mdl'))
    const system=JSON.parse(engines[0](12,mdl)).systems[0]
    const input=Buffer.from(JSON.stringify([{...system,solver},2,2/n,1]))
    const frames=engines.map(run=>Buffer.from(run(27,input)))
    const offset=Math.ceil((16+frames[0].readUInt32LE(4))/8)*8
    const errors=[]
    let maxDelta=0
    for(const frame of frames){
        assert.equal(frame.subarray(0,4).toString(),'MFT1')
        assert.equal(frame.readUInt32LE(8),n+1)
        assert.ok(frame.subarray(0,offset).equals(frames[0].subarray(0,offset)))
        assert.equal(frame.length,offset+(n+1)*(1+exact(0).length)*8)
        let error=0
        for(let i=0;i<=n;i++){
            const t=frame.readDoubleLE(offset+i*8)
            assert.ok(Math.abs(t-2*i/n)<1e-14)
            exact(t).forEach((value,k)=>{
                const index=offset+((k+1)*(n+1)+i)*8
                const y=frame.readDoubleLE(index)
                error=Math.max(error,Math.abs(y-value))
                maxDelta=Math.max(maxDelta,Math.abs(y-frames[0].readDoubleLE(index)))
            })
        }
        assert.ok(error<tolerance,file+' analytical error '+error)
        errors.push(error)
    }
    assert.ok(maxDelta<1e-9,file+' difference from previous version '+maxDelta)
    const samples=engines.map(()=>[])
    for(let i=0;i<62;i++){
        for(const j of engines.length===1?[0]:i%2?[1,0]:[0,1]){
            const start=performance.now()
            const bytes=engines[j](27,input)
            if(i>=11)samples[j].push(performance.now()-start)
            assert.ok(bytes.equals(frames[j]),file+' MFT1 mismatch, iteration '+i)
        }
    }
    const stats=samples.map(raw=>{
        const sorted=[...raw].sort((a,b)=>a-b)
        return {p50:sorted[25],p95:sorted[48],raw}
    })
    console.log(JSON.stringify({file,n,solver,maxError:errors.at(-1),errors,maxDelta,tolerance,unit:'ms',node:process.version,stats}))
}
