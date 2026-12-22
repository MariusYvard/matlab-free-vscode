// Produce isolated copies only. Never edit the original scripts or the reference files.
const {buildSync}=require('../../extension/node_modules/esbuild')
const assert=require('node:assert/strict')
const path=require('node:path')
const fs=require('node:fs')
const mod={}
const out=path.resolve(process.argv[2])
fs.mkdirSync(out,{recursive:true})
const code=buildSync({entryPoints:[path.resolve(__dirname,'../../extension/src/MatlabFormat.ts')],platform:'node',bundle:true,write:false}).outputFiles[0].text
new Function('module',code)(mod)
const settings={tabSize:4,insertSpaces:true}
for(const name of fs.readdirSync(__dirname).filter(n=>n.endsWith('.m')&&n!=='reference.m')){
    const input=fs.readFileSync(path.join(__dirname,name),'utf8')
    const lines=input.split(/\r?\n/)
    const edits=mod.exports.formatMatlab(lines,settings)
    for(const {text,line} of edits)lines[line]=text
    const separators=input.match(/\r?\n/g)??[]
    const text=lines.map((s,i)=>s+(separators[i]??'')).join('')
    assert.deepEqual(mod.exports.formatMatlab(lines,settings),[])
    assert.equal(text.replace(/[ \t]/g,''),input.replace(/[ \t]/g,''))
    fs.writeFileSync(path.join(out,name),text,{flag:'wx'})
    console.log(name,edits.length)
}
