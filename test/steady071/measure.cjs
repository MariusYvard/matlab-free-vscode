'use strict'
const fs=require('node:fs'),os=require('node:os'),assert=require('node:assert/strict')
const {session}=require('../perf/worker.cjs')
const report={node:process.version,v8:process.versions.v8,cpu:os.cpus()[0].model,free:os.freemem(),load:os.loadavg(),unit:'us',cases:[]}
const rhs=[()=> 'abs(-0.75)',()=> 'sin([1 2;3 4])',()=> 'sum(reshape(1:12,2,3,2),3)',i=>'sin((1:64)+'+i+')',i=>'sum(sin((1:4096)+'+i+'))']
session('native/extension/out/worker.js',native=>session('wasm/extension/out/worker.js',async wasm=>{
    const engines={native,wasm}
    for(const [k,source] of rhs.entries()){
        const trial={}
        for(const mode of k%2?['wasm','native']:['native','wasm']){
            const call=engines[mode],times=[]
            assert.equal((await call('runtime')).engine,mode)
            await call('run','clear;')
            for(let i=1;i<=5500;i++){
                const name=i%2?'a':'b',cmd=name+'='+source(i)+';'
                const start=performance.now()
                const answer=await call('run',cmd)
                times.push((performance.now()-start)*1000)
                assert.ok(answer.vars.some(x=>x.name===name))
            }
            assert.equal((await call('runtime')).engine,mode)
            fs.writeFileSync('steady/'+mode+(k+1)+'.mat',await call('save',''))
            trial[mode]=times
        }
        report.cases.push(trial)
    }
    fs.writeFileSync('steady/workers.json',JSON.stringify(report))
})).catch(e=>{console.error(e);process.exitCode=1})
