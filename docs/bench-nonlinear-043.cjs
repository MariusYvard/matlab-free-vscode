// Stiff nonlinear systems. Validate every stored value before collecting any timings.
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
// Independent RK4 reference (16 integration steps per output) for the resistor.
const n=2000
const heat=[0], h=2/n/16, rate=u=>10/(1+.025*u)-.25*u
for(let i=0;i<n;i++){
    let u=heat[i]
    for(let k=0;k<16;k++){
        const a=rate(u),b=rate(u+h*a/2),c=rate(u+h*b/2),d=rate(u+h*c)
        u+=h/6*(a+2*b+2*c+d)
    }
    heat.push(u)
}
for(const [file,exact,tolerances] of [
    ['croissance',t=>[1/(1+7*Math.exp(-2*t))],[1e-6]],
    ['joule_variable',t=>[290+heat[Math.round(t*n/2)]],[1e-6]]
]){
    const mdl=fs.readFileSync(path.join(__dirname,'../examples/',file+'.mdl'))
    const system=JSON.parse(engines[0](12,mdl)).systems[0]
    const input=Buffer.from(JSON.stringify([{...system,solver:'stiff'},2,2/n,1]))
    // Keep references detached from WASM memory growth and output buffer reuse.
    const frames=engines.map(run=>Buffer.from(run(27,input)))
    const errors=[]
    const delta=tolerances.map(()=>0)
    for (const frame of frames){
        const offset=Math.ceil((16+frame.readUInt32LE(4))/8)*8
        assert.equal(frame.subarray(0,4).toString(),'MFT1')
        assert.equal(frame.readUInt32LE(8),n+1)
        assert.ok(frame.subarray(0,offset).equals(frames[0].subarray(0,offset)))
        assert.equal(frame.length,offset+(n+1)*(1+tolerances.length)*8)
        const max=tolerances.map(()=>0)
        for(let i=0;i<=n;i++){
            const t=frame.readDoubleLE(offset+i*8)
            assert.ok(Math.abs(t-2*i/n)<1e-14)
            exact(t).forEach((value,k)=>{
                const index=offset+((k+1)*(n+1)+i)*8
                const y=frame.readDoubleLE(index)
                max[k]=Math.max(max[k],Math.abs(y-value))
                delta[k]=Math.max(delta[k],Math.abs(y-frames[0].readDoubleLE(index)))
            })
        }
        max.forEach((v,k)=>assert.ok(v<tolerances[k],file+' trace '+k+' analytical error '+v))
        errors.push(max)
    }
    delta.forEach((v,k)=>assert.ok(v<tolerances[k],file+' trace '+k+' change '+v))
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
    console.log(JSON.stringify({file,n,errors,delta,tolerances,unit:'ms',node:process.version,stats}))
}
