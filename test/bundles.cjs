const fs=require('node:fs'),path=require('node:path')
const {execFileSync}=require('node:child_process')
const esbuild=require(path.resolve('extension/node_modules/esbuild'))
const inputs={},roots={}
for(const [file,platform] of [['extension','node'],['worker','node'],['viewer','browser']]){
 const result=esbuild.buildSync({entryPoints:['extension/src/'+file+'.ts'],platform,bundle:true,write:false,metafile:true,external:['vscode'],define:{MFV_TARGET:'""'},minify:true})
 Object.assign(inputs,result.metafile.inputs)
 roots[file]=Object.keys(result.metafile.inputs)
 console.log(file,roots[file].length,result.outputFiles[0].contents.length,'bytes',roots[file].filter(f=>!f.startsWith('extension/src/')))
}
const nodes=Object.keys(inputs)
const links=k=>inputs[k].imports.filter(i=>!i.external&&inputs[i.path]).map(i=>i.path)
const reach=k=>{const s=new Set(),todo=[k];while(todo.length){const x=todo.pop();if(!s.has(x)){s.add(x);todo.push(...links(x))}}return s}
const cycles=nodes.map(k=>[...reach(k)].filter(y=>reach(y).has(k)).sort()).filter(v=>v.length>1)
console.log('total',nodes.length,'edges',nodes.reduce((n,k)=>n+links(k).length,0),'cycles',[...new Set(cycles.map(group=>group.join(' ')))])
console.log('common',nodes.filter(f=>roots.worker.includes(f)&&roots.extension.includes(f)))
if(cycles.length||nodes.some(x=>links(x).includes(x)))throw Error('Circular bundle dependency')
