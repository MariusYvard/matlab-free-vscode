// Diagnostic probes only. Never invoke a local project, an OS command or a MATLAB resolver.
'use strict'
const fs=require('node:fs'),path=require('node:path'),assert=require('node:assert/strict')
const [file,root]=process.argv.slice(2)
const mod=new WebAssembly.Module(fs.readFileSync(file))
assert.equal(WebAssembly.Module.imports(mod).length,0)
const api=new WebAssembly.Instance(mod).exports
const stem=['sweep071','sweep072','sweep073','filters073'].includes(process.argv[4])?process.argv[4]:'sweep066'
const cases=JSON.parse(fs.readFileSync(path.join(__dirname,stem+'.json')))
function call(op,src){
    const data=Buffer.from(src)
    const p=api.reserve(data.length)
    new Uint8Array(api.memory.buffer,p,data.length).set(data)
    const n=api.process(op)
    const result=Buffer.from(api.memory.buffer,api.output(),Math.abs(n))
    if(n<0)throw Error(result.toString())
    return result
}
const status=[]
for(let i=0;i<cases.length;i++){
    const name='r'+(i+1)
    if(i%128===0)call(0,'clear; guard066=0;')
    try{
        const reply=JSON.parse(call(0,name+'='+cases[i][2]+';').toString())
        status.push(reply.vars?.some(x=>x.name===name)?'ok':'rejected')
    }catch(e){
        if(e instanceof WebAssembly.RuntimeError)throw e
        status.push('rejected')
    }
    if(i%128===127||i===cases.length-1){
        const index=i-i%128+1
        fs.writeFileSync(path.join(root,'actual'+index+'.mat'),call(3,''))
    }
}
fs.writeFileSync(path.join(root,'status.json'),JSON.stringify(status))
console.log(status.length,'probes',status.filter(x=>x==='ok').length,'assignments')
