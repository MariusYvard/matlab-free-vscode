// Independent analytical checks on the actual VSIX workers.
const {Worker}=require('node:worker_threads')
const {resolve}=require('node:path')
const {readFileSync}=require('node:fs')
const assert=require('node:assert/strict')
const [engine,root]=process.argv.slice(2)
assert.ok(engine==='native'||engine==='wasm')
const worker=new Worker(resolve(root,'extension/out/worker.js'),{workerData:{profile:false,detail:2}})
let pending
worker.on('message',({error,result})=>error?pending.reject(Error(error)):pending.resolve(result))
worker.on('error',e=>{throw e})
const call=(operation,data='')=>new Promise((resolve,reject)=>{
    pending={resolve,reject}
    worker.postMessage({operation,data})
})
async function verify(){
    const example=name=>readFileSync(resolve(__dirname,'../../examples',name))
    await call('run',example('options069.m'))
    await call('run',Buffer.from('assert(a069(64)==64);assert(b069(32)==-189);assert(c069(16)==123);'))
    await call('run',readFileSync(resolve(__dirname,'signal068_cases.m')))
    await call('run',Buffer.from('assert(r14); assert(r15); assert(~r16); assert(~r17);assert(isa(r22,\'single\'));'))
    await call('run',readFileSync(resolve(__dirname,'signal069_cases.m')))
    await call('run',Buffer.from("assert(isequal(r12,[2;5]));assert(numel(r07)==384);assert(isa(r06,'single'));assert(r22(1)==1);"))
    const report={engine,arch:process.arch,platform:process.platform,node:process.version}
    for(const name of ['loop','bus','thermal']){
        const {systems}=await call('diagram',example(name+'069.mdl'))
        const grid=name==='thermal'?[0.05,0.00005]:[8,0.125]
        const {time,traces}=await call('simulate',JSON.stringify([systems[0],...grid,1]))
        assert.equal(time.length,name==='thermal'?1001:65)
        assert.equal(traces.length,name==='thermal'?39:2)
        for(const t of traces){
            assert.equal(t.values.length,time.length)
            assert.ok(t.values.every(Number.isFinite))
        }
        let max=0
        if(name!=='thermal'){
            let y=[.25,.25]
            const out=['Y1','Y2'].map(k=>traces.find(t=>t.scope===k).values)
            for(let i=0;i<65;i++){
                const v=i<8?-2:4
                const z=Math.max(-1,Math.min(3,2*v/3))
                y=name==='loop'?[2*(v-z),v-z]:[0.5*y[0]+v+0.5,0.5*y[1]+(i<16?1.5:-2.5)]
                for(let j=0;j<2;j++)max=Math.max(max,Math.abs(y[j]-out[j][i]))
            }
            assert.ok(max<1e-12)
        }
        report[name]={finite:time.length*traces.length,maxAnalyticalError:name==='thermal'?null:max}
    }
    const runtime=await call('runtime')
    assert.equal(runtime.engine,engine)
    console.log(JSON.stringify(report))
}
verify().catch(e=>{console.error(e);process.exitCode=1}).finally(()=>worker.terminate())
