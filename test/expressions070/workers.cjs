'use strict'
const fs=require('node:fs'),assert=require('node:assert/strict')
const {session}=require('../perf/worker.cjs')
const cases=JSON.parse(fs.readFileSync('measure/cases.json'))
async function run(){
 const samples={native:[],wasm:[]}
 for(const mode of Object.keys(samples))fs.mkdirSync('outputs-'+mode,{recursive:true})
 await session('native/extension/out/worker.js',native=>session('wasm/extension/out/worker.js',async wasm=>{
  const engines={native,wasm}
  async function check(){
   for(const [name,call] of Object.entries(engines))assert.equal((await call('runtime')).engine,name)
  }
  await check()
  for(const [i,[id,,,source,status]] of cases.entries()){
   const commands=['a070='+source+';','b070='+source+';']
   for(const mode of i%2?['wasm','native']:['native','wasm']){
    const call=engines[mode],row=[]
    await call('run','clear;')
    for(let j=1;j<=36;j++){
     const cmd=commands[j%2]
     const start=performance.now()
     try{
      const answer=await call('run',cmd)
      const elapsed=(performance.now()-start)*1000
      if(j>5)row.push(elapsed)
      assert.ok(answer.vars.some(x=>x.name===cmd.slice(0,4)))
     }catch(error){
      if(status!=='unsupported'||j!==1||!/singuli/i.test(error.message))throw Error([id,source,error].join(' '))
      break
     }
    }
    assert.equal(row.length,status==='unsupported'?0:31)
    if(row.length)fs.writeFileSync('outputs-'+mode+'/'+id+'.mat',await call('save',''))
    samples[mode].push(row)
   }
   if(i%500===0){await check();console.log('Workers',i,cases.length)}
  }
  await check()
 }))
 for(const [mode,rows] of Object.entries(samples))fs.writeFileSync('measure/'+mode+'.json',JSON.stringify(rows))
}
run().catch(e=>{console.error(e);process.exitCode=1})
