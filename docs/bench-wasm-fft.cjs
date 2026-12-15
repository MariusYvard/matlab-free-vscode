// Compare trusted WASM modules without Node worker scheduling or serialization.
// Keep the script interpreter, workspace transaction and JSON result creation.
const fs=require('node:fs')
const assert=require('node:assert/strict')
const {performance}=require('node:perf_hooks')
function engine(file){
    const api=new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(file))).exports
    return (code,op=0)=>{
        const ptr=api.reserve(code.length)
        new Uint8Array(api.memory.buffer,ptr,code.length).set(code)
        const n=api.process(op)
        if(n<0)throw Error(Buffer.from(api.memory.buffer,api.output(),-n).toString())
        if(op===3)return Buffer.from(new Uint8Array(api.memory.buffer,api.output(),n))
    }
}
const calls=process.argv.slice(2).map(engine)
assert.equal(calls.length,2)
const init=Buffer.from('t=0:8191; x=cos(2*pi*37*t/8192)+0.4*sin(2*pi*133*t/8192);')
const samples=Array.from({length:64},(_,i)=>Buffer.from('x(1)='+i+';answer=fft(x);'))
for(const run of calls){
    run(init)
    for(let i=0;i<4;i++)for(const src of samples)run(src)
}
const raw=[[],[]]
for(let j=0;j<21;j++){
    for(const k of j%2?[1,0]:[0,1]){
        const run=calls[k]
        const start=performance.now()
        for(const src of samples)run(src)
        raw[k].push((performance.now()-start)/samples.length)
    }
}
const [before,after]=raw.map(a=>[...a].sort((a,b)=>a-b)[10])
const check=Buffer.from('disp(real(answer(1)));')
for(const run of calls)run(check)
const {execFileSync}=require('node:child_process')
const path=require('node:path')
const work=fs.mkdtempSync(path.join(require('node:os').tmpdir(),'mfv-wasm-fft-'))
try {
    const mats=calls.map((run,i)=>{
        const target=path.join(work,i+'.mat')
        fs.writeFileSync(target,run(Buffer.alloc(0),3))
        return target
    })
    const maxAbs=JSON.parse(execFileSync(process.env.MFV_COMPARE_PYTHON||'python',
        [path.join(__dirname,'../test/perf/compare_mat.py'),...mats],{encoding:'utf8'}))
    console.log(JSON.stringify({unit:'ms',samples:64,before,after,raw,maxAbs}))
} finally {
    fs.rmSync(work,{force:true,recursive:true})
}
