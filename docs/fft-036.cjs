// Compare trusted, extracted modules. Run from the repository root.
const fs=require("node:fs"), assert=require("node:assert/strict")
const [old,current]=process.argv.slice(2)
function open(file){
 const api=new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(file))).exports
 return (code,op=0)=>{
    const ptr=api.reserve(code.length)
    new Uint8Array(api.memory.buffer,ptr,code.length).set(code)
    const n=api.process(op)
    if(n<0) throw Error(Buffer.from(api.memory.buffer,api.output(),-n).toString())
    if(op===3)return Buffer.from(new Uint8Array(api.memory.buffer,api.output(),n))
 }
}
const sweep=fs.readFileSync('test/perf/sweep.m','utf8')
const study={}, empty=Buffer.alloc(0)
for(const [name,src] of Object.entries({primefft:fs.readFileSync('test/perf/primefft.m','utf8'),sweep,changing:sweep.replace('133*t','(133+pass/31)*t'),inputs:sweep.split('answer=')[0],increment:'x(1)=pass;answer=fft(x);',repeated:'answer=fft(x);'})){
 const raw=[[],[]]
 const samples=Array.from({length:32},(_,i)=>Buffer.from('pass='+(i+1)+';\n'+src))
 for(let order=0;order<2;order++){
  const tests=[]
  for(const k of order?[1,0]:[0,1]){
    tests[k]=open(k?current:old)
    tests[k](Buffer.from('x=sin(1:8192);'))
  }
  for(let turn=0;turn<30;turn++){
   for(const k of (order+turn)%2?[1,0]:[0,1]){
    const start=performance.now()
    for(const input of samples) tests[k](input)
    if(turn>=10)raw[k].push((performance.now()-start)/samples.length)
   }
   assert.deepEqual(tests[1](empty,3),tests[0](empty,3))
  }
 }
 const [a,b]=raw.map(series=>[...series].sort((a,b)=>a-b)).map(v=>(v[19]+v[20])/2)
 study[name]={old:a,current:b,speedup:a/b,raw}
 console.error(name,a,b,a/b)
}
console.log(JSON.stringify({unit:'ms',node:process.version,samples:32,study}))
