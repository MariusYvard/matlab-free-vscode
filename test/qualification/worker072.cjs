'use strict'
const fs=require('node:fs'),path=require('node:path'),assert=require('node:assert/strict')
const {session}=require(path.resolve('test/perf/worker.cjs'))
const [worker,cases,root]=process.argv.slice(2)
const source=JSON.parse(fs.readFileSync(cases))
session(worker,async call=>{
 const status=[],diagnostics=[]
 const runtime=async()=>{
   const state=await call('runtime')
   assert.equal(state.engine,process.argv[5],JSON.stringify({processed:status.length,state}))
 }
 await runtime()
 for(const [i,[,,expr]] of source.entries()){
   const name='r'+(i+1)
   if(i%128===0){
     // Keep the 128-expression workspace, but commit clear as a standalone
     // command so the worker can discard its journal of previous batches.
     await call('run','clear;')
     await call('run','guard066=0;')
   }
   try{
     const answer=await call('run',name+'='+expr+';')
     status.push(answer.vars?.some(x=>x.name===name)?'ok':'rejected')
     if(answer.text)diagnostics.push([i+1,answer.text])
   }catch(e){
     if(!/Ligne [0-9]+/.test(e.message))throw e
     status.push('rejected')
     diagnostics.push([i+1,e.message])
   }
   if(i%128===127||i===source.length-1){
     await runtime()
     fs.writeFileSync(path.join(root,'actual'+(i-i%128+1)+'.mat'),await call('save',''))
   }
 }
 fs.writeFileSync(path.join(root,'status.json'),JSON.stringify(status))
 fs.writeFileSync(path.join(root,'diagnostics.json'),JSON.stringify(diagnostics))
 console.log(process.platform,process.arch,status.length,'calls',status.filter(x=>x==='ok').length,'assignments')
}).catch(e=>{console.error(e);process.exitCode=1})
