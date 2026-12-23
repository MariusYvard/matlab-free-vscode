// Isolated discovery. Only the import-free WASM is used, never a project, OS or MATLAB resolver.
'use strict'
const fs=require('node:fs'),assert=require('node:assert/strict')
const [binary,catalog]=process.argv.slice(2)
const moduleWasm=new WebAssembly.Module(fs.readFileSync(binary))
assert.equal(WebAssembly.Module.imports(moduleWasm).length,0)
const api=new WebAssembly.Instance(moduleWasm).exports
function call(code){
 const bytes=Buffer.from('clear; mfvResult062='+code+';')
 const ptr=api.reserve(bytes.length)
 new Uint8Array(api.memory.buffer,ptr,bytes.length).set(bytes)
 const size=api.process(0)
 const body=Buffer.from(api.memory.buffer,api.output(),Math.abs(size)).toString()
 if(size<0)return {error:body}
 const out=JSON.parse(body)
 if(out.error||out.missing)return {error:out.error||out.missing}
 return {assigned:out.vars?.some(v=>v.name==='mfvResult062')===true}
}
const names=JSON.parse(fs.readFileSync(catalog,'utf8'))
const results=[]
for(const name of names){
 if(typeof name!=='string'||!/^[A-Za-z][A-Za-z0-9_]{0,62}$/.test(name))throw Error('Simple identifier expected')
 const calls=[]
 for(const arg of ['1','[1 2 3]','1,2','']){
  const probe=name+'('+arg+')'
  const reply=call(probe)
  if(reply.assigned){calls.push([probe,'ok']);break}
  calls.push([probe,reply.error||'no assignment'])
 }
 results.push([name,calls])
}
console.log(JSON.stringify(results))
