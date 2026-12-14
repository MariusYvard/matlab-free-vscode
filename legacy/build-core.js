// Rebuild the isolated compatibility edition from the shared Rust sources.
const fs = require('node:fs')
const path = require('node:path')
const root = path.resolve(__dirname, '..')
const extension = path.join(root,'extension')
process.chdir(extension)
require('../extension/build-core.js')
process.chdir(__dirname)
for(const name of ['Core','viewer','Scope','ViewerStyle','Charts','RustSession','RustTools','VariableExplorerPanel','worker']){
    fs.copyFileSync(path.join(extension,'src',name+'.ts'), 'src/'+name+'.ts')
}
for(const name of ['out/mfv_core.wasm','out/THIRD_PARTY.txt','syntaxes','language-configuration.json','LICENSE']){
    fs.cpSync(path.join(extension,name),name,{recursive:true})
}
