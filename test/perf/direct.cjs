// Compare trusted VSIX engines via the public WASM ABI, without Node Worker scheduling.
// Use compare.cjs and the numerical suite separately to validate complete workspaces.
const fs=require('node:fs')
const path=require('node:path')
const {performance}=require('node:perf_hooks')
const {createHash}=require('node:crypto')
const files=process.argv.slice(2)
if(files.length!==2)throw Error('Provide two mfv_core.wasm files')
const modules=files.map(file=>fs.readFileSync(file))
const builds=modules.map(buf=>createHash('sha256').update(buf).digest('hex'))
const engines=modules.map(buf=>new WebAssembly.Module(buf))
function session(module){
    const api=new WebAssembly.Instance(module).exports
    return bytes=>{
        const offset=api.reserve(bytes.length)
        new Uint8Array(api.memory.buffer,offset,bytes.length).set(bytes)
        const n=api.process(0)
        if(n<0)throw Error(Buffer.from(api.memory.buffer,api.output(),-n).toString())
    }
}
const fft=fs.readFileSync(path.join(__dirname,'fourier.m'),'utf8')
function stats(raw){
    const sorted=[...raw].sort((a,b)=>a-b)
    return {p50:sorted[15],p95:(sorted[28]+sorted[29])/2,raw}
}
const matrix=fs.readFileSync(path.join(__dirname,'matrix.m'),'utf8')
const prep=matrix.split('answer=')[0]
const cases={}
for(const [name,source,batch,setup] of [
    ['workspace','z=1+1;',64,'a=ones(1,262144);'],
    ['inputs',prep,4],
    ['matrix',matrix,4],
    ['multiply','answer=A*B;',4,prep],
    ['complex','answer=C*D;',32,'C=reshape(1:1536,48,32)+1i; D=reshape(1:1024,32,32)-2i;'],
    ['singular',fs.readFileSync(path.join(__dirname,'singular.m'),'utf8'),8],
    ['small','answer=[1 2; 3 4]*[3 2; 1 4];',128],
    ['fftOnly','answer=fft(x);',8,fft.split('answer=')[0]],
    ['fourier',fft,4],
    ['filtering',fs.readFileSync(path.join(__dirname,'filtering.m'),'utf8'),4],
]){
    const input=Buffer.from(source)
    const calls=engines.map(session)
    if(setup)for(const call of calls)call(Buffer.from(setup))
    const times=[[],[]]
    for(let i=0;i<36;i++)for(const k of i%2?[1,0]:[0,1]){
        const start=performance.now()
        for(let j=0;j<batch;j++)calls[k](input)
        if(i>=5)times[k].push((performance.now()-start)/batch)
    }
    const [old,current]=times.map(stats)
    cases[name]={batch,old,current,speedup:old.p50/current.p50}
    console.error(name,old.p50.toFixed(5),current.p50.toFixed(5),cases[name].speedup.toFixed(2)+'x')
}
console.log(JSON.stringify({node:process.version,platform:process.platform,unit:'ms',builds,cases},null,2))
