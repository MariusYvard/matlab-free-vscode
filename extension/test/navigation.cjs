const test=require('node:test')
const assert=require('node:assert/strict')
const path=require('node:path')
const {buildSync}=require('esbuild')
const files=new Map([['/root/math/helper.m','function y=helper(a,b)\n% Add two values\ny=a+b;\nend'],
    ['/root/alt/helper.m','function y=helper(a)\ny=a;\nend']])
class Uri{
    constructor(p){this.path=p;this.scheme='file'}
    static joinPath(u,...p){return new Uri(path.posix.join(u.path,...p))}
    toString(){return this.path}
}
const root=new Uri('/root'),from=new Uri('/root/main.m')
const settings=['../other','link','math','math','alt']
const workspace={isTrusted:true,textDocuments:[],getWorkspaceFolder:()=>({uri:root}),
    getConfiguration:()=>({get:()=>settings}),fs:{
        stat:async u=>{if(files.has(u.path))return {type:1,size:files.get(u.path).length}
            if(u.path.endsWith('/link'))return {type:66}
            if(['/root/math','/root/alt'].includes(u.path))return {type:2}
            throw Error(u.path)},
        readFile:async u=>Buffer.from(files.get(u.path))
    }}
const host={workspace,Uri,FileType:{File:1,Directory:2}}
function load(file){
    const code=buildSync({entryPoints:[path.resolve(__dirname,'../src',file+'.ts')],platform:'node',bundle:true,
        external:['vscode'],write:false}).outputFiles[0].text
    const mod={exports:{}}
    new Function('module','require',code)(mod,key=>key==='vscode'?host:require(key))
    return mod.exports
}
const {activeCall,parameters,declarations}=load('Navigation')
const {mask}=load('CompatibilityScan')
const {searchDirs,additionalSource,relativeParts}=load('ProjectPath')
test('project • paths reject traversal, absolute paths and symbolic links, respect order and trust',async()=>{
    for(const s of ['../foo','C:/tmp','/a','a//b','a\\..\\b','.. ','x:stream','a/./b',false])assert.equal(relativeParts(s),undefined)
    assert.deepEqual(relativeParts('sub\\math'),['sub','math'])
    assert.deepEqual((await searchDirs(from)).map(u=>u.path),['/root/math','/root/alt'])
    assert.equal((await additionalSource(from,'helper')).target.path,'/root/math/helper.m')
    assert.equal(await additionalSource(from,'../helper'),undefined)
    workspace.textDocuments=[{uri:new Uri('/root/math/helper.m'),getText:()=>'unsaved'}]
    assert.equal((await additionalSource(from,'helper')).text,'unsaved')
    workspace.isTrusted=false
    assert.deepEqual(await searchDirs(from),[])
})
test('navigation • local function names, UTF16 offsets, CRLF, strings and block comments',()=>{
    const source="%{\r\nfunction ghost(x)\r\n%}\r\nx='function fake(x)';\r\nfunction [a,b] = gain(u, v)\r\n% Compute gain\r\nend"
    const defs=declarations(source)
    assert.deepEqual(defs,[{name:'gain',signature:'[a,b] = gain(u, v)',start:source.indexOf('gain('),help:'Compute gain'}])
})
test('signature help • nested calls, matrices, strings, continuation and ranges',()=>{
    assert.deepEqual(activeCall(mask("out=helper([1,2], ... %a,b\n f('x,y',3), ")),{name:'helper',index:2})
    assert.deepEqual(activeCall(mask('out=helper(x, inner(2,')),{name:'inner',index:1})
    assert.equal(activeCall(mask('out=foo(x) % a(')),undefined)
    assert.deepEqual(parameters('[a,b]=solve(fun,[a,b],n)'),['fun','[a,b]','n'])
})
