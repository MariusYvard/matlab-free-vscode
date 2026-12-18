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
    new Function('module','require','__dirname',code)(mod,key=>key==='vscode'?host:require(key),path.resolve(process.env.MFV_TEST_OUT||'out'))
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

let registerSearch
function providerFixture(){
    const docs=new Map([
        ['/root/main.m','z=applyGain(6,7);\n% applyGain(0,0)\nmessage="applyGain(1,2)";'],
        ['/root/other.m',"s='é';\r\nx=applyGain(2,3);\r\nf=@applyGain;\r\na=obj.applyGain(4);"],
        ['/root/math/applyGain.m','function z=applyGain(x, gain)\nz=x*gain;\nend'],
        ['/root/alt/applyGain.m','function y=applyGain(x)\ny=x;\nend'],
        ['/root/alt/caller.m','x=applyGain(42);'],
        ['/root/shadow.m','y=applyGain(5);\nfunction y=applyGain(x)\ny=x+1;\nend'],
        ['/root/skip/unsafe.m','applyGain(1,2);']
    ])
    class Position{constructor(line,character){Object.assign(this,{line,character})}}
    class Range{
        constructor(line,a,end,b){this.start=new Position(line,a);this.end=new Position(end,b)}
        contains(p){return p.line===this.start.line&&p.character>=this.start.character&&p.character<=this.end.character}
    }
    class WorkspaceEdit{
        edits=[]
        replace(uri,range,name){this.edits.push([uri.path,range.start.line,range.start.character,name])}
        renameFile(from,to,options){this.move=[from.path,to.path,options]}
    }
    function open(p){
        const doc={uri:new Uri(p),lineCount:4,languageId:'matlab',isDirty:false,
            getText(range){const s=docs.get(p);return range?s.slice(range.start.character,range.end.character):s},
            getWordRangeAtPosition(pos){
                for(const m of docs.get(p).matchAll(/[a-zA-Z]\w*/g)){
                    const r=new Range(0,m.index,0,m.index+m[0].length)
                    if(r.contains(pos))return r
                }
            },
            offsetAt(pos){return pos.character}
        }
        workspace.textDocuments.push(doc)
        return doc
    }
    const reads=[]
    Object.assign(workspace,{textDocuments:[],isTrusted:true,fs:{
        async readDirectory(dir){
            const entries=[...docs.keys()].filter(p=>path.posix.dirname(p)===dir.path).map(p=>[path.posix.basename(p),1])
            if(dir.path==='/root')entries.push(['math',2],['alt',2],['skip',66])
            return entries
        },
        async stat(uri){
            if(docs.has(uri.path))return {type:1,size:Buffer.byteLength(docs.get(uri.path))}
            if(['/root/math','/root/alt','/root/+lab','/root/+lab/+signal','/root/private','/root/+lab/private'].includes(uri.path))return {type:2}
            if(uri.path==='/root/+link')return {type:66}
            throw Error(uri.path)
        },
        async readFile(uri){reads.push(uri.path);return Buffer.from(docs.get(uri.path))}
    }})
    const hooks={}
    Object.assign(host,{Position,Range,WorkspaceEdit,env:{language:'en'},
        Location:class{constructor(uri,range){Object.assign(this,{uri,range})}},
        languages:new Proxy({},{get:(_,key)=>(_lang,provider)=>{hooks[key]=provider}})
    })
    registerSearch??=load('Navigation').registerNavigation
    registerSearch({subscriptions:[]},{sin:'sin(x)'})
    const doc=open('/root/main.m'),pos=new Position(0,4)
    const token={isCancellationRequested:false}
    const ref=(includeDeclaration=true)=>hooks.registerReferenceProvider.provideReferences(doc,pos,{includeDeclaration},token)
    const rename=(name='multiplyGain',file=doc)=>hooks.registerRenameProvider.provideRenameEdits(file,pos,name,token)
    return {docs,open,reads,token,ref,rename,doc,hooks}
}

test('project • private precedence and qualified definitions without following directory links',async()=>{
    const {docs,doc,token,hooks}=providerFixture()
    const {specialSource}=load('ProjectPath')
    docs.set('/root/+lab/+signal/gain.m','function y=gain(x)\ny=x*3;\nend')
    docs.set('/root/private/gain.m','function y=gain(x)\ny=x*2;\nend')
    docs.set('/root/gain.m','function y=gain(x)\ny=x;\nend')
    docs.set('/root/+link/gain.m','function y=gain(x)\ny=x;\nend')
    const define=async(source,at)=>{
        docs.set(doc.uri.path,source)
        const loc=await hooks.registerDefinitionProvider.provideDefinition(doc,new host.Position(0,at),token)
        return loc?.uri.path
    }
    assert.equal(await define('result=lab.signal.gain(7);',20),'/root/+lab/+signal/gain.m')
    assert.equal(await define('result=gain(7);',9),'/root/private/gain.m')
    assert.equal(await define('lab=1;result=lab.signal.gain(7);',26),undefined)
    assert.deepEqual(activeCall('a=lab.signal.gain(3,'),{name:'lab.signal.gain',index:1})
    for(const bad of ['link.gain','../gain','lab..gain','lab/gain','lab.signal.gain.m','a.b.c.d.e.f'])
        assert.equal(await specialSource(doc.uri,bad),undefined)
    workspace.isTrusted=false
    assert.equal(await specialSource(doc.uri,'lab.signal.gain'),undefined)
})

test('project • resolver binds private sources to their caller, including a package',async()=>{
    const {docs,doc}=providerFixture()
    const {projectResolver}=load('RustTools')
    const resolve=projectResolver(doc.uri)
    docs.set('/root/+lab/apply.m','function y=apply(x)\ny=gain(x);\nend')
    docs.set('/root/private/gain.m','function y=gain(x)\ny=x*2;\nend')
    docs.set('/root/+lab/private/gain.m','function y=gain(x)\ny=x*5;\nend')
    assert.equal((await resolve.scoped('gain')).key,':gain')
    assert.equal((await resolve.scoped('lab.apply')).key,'lab.apply')
    assert.deepEqual(await resolve.scoped('lab.apply:gain'),{key:'lab.apply:gain',body:docs.get('/root/+lab/private/gain.m')})
})

test('project • packaged worker resolves two private files with the same name and two package outputs',async t=>{
    const {docs,doc}=providerFixture()
    const {projectResolver}=load('RustTools')
    const {RustSession}=load('RustSession')
    const session=new RustSession()
    t.after(()=>session.dispose())
    docs.set('/root/+lab/apply.m','function [y,original]=apply(x)\ny=gain(x);\noriginal=x;\nend')
    docs.set('/root/private/gain.m','function y=gain(x)\ny=x*2;\nend')
    docs.set('/root/+lab/private/gain.m','function y=gain(x)\ny=x*5;\nend')
    const run=source=>session.project(source,projectResolver(doc.uri))
    const source='direct=gain(6); [scaled,original]=lab.apply(6); assert(original==6); disp(scaled+direct);'
    assert.equal((await run(source)).text,'42\n')
    docs.delete('/root/private/gain.m')
    await assert.rejects(run('direct=100; gain(6);'))
    assert.equal((await run('disp(direct)')).text,'12\n')
})

test('references • closed callers, handles and declaration, excluding shadowed names, fields, comments, strings and links',async()=>{
    const {ref,reads,open}=providerFixture()
    const refs=await ref()
    assert.deepEqual(refs.map(x=>[x.uri.path,x.range.start.line,x.range.start.character]),[
        ['/root/math/applyGain.m',0,11],['/root/main.m',0,2],['/root/other.m',1,2],['/root/other.m',2,3]
    ])
    assert.ok(!reads.includes('/root/skip/unsafe.m'))
    const other=open('/root/other.m')
    other.isDirty=true
    other.getText=()=>'result=0;'
    assert.equal((await ref(false)).length,1)
})
test('rename • same WorkspaceEdit rewrites calls, handle, declaration and source filename without writing to disk',async()=>{
    const {rename,docs}=providerFixture()
    const result=await rename()
    assert.equal(result.edits.length,4)
    assert.ok(result.edits.every(e=>e[3]==='multiplyGain'))
    assert.deepEqual(result.move,['/root/math/applyGain.m','/root/math/multiplyGain.m',{overwrite:false}])
    assert.ok(docs.has('/root/math/applyGain.m'))
    const local=providerFixture()
    const edit=await local.rename('increment',local.open('/root/shadow.m'))
    assert.equal(edit.edits.length,2)
    assert.ok(edit.edits.every(e=>e[0]==='/root/shadow.m'))
    assert.equal(edit.move,undefined)
})
test('rename • refuses unsafe names, ambiguity, dirty files, collisions, incomplete projects and restricted workspaces',async()=>{
    for(const name of ['sin','CON','for','../escape','x-y','A'.repeat(64),'ApplyGain'])
        await assert.rejects(providerFixture().rename(name))
    for(const source of ['applyGain=[1 2];x=applyGain(1);','applyGain(1)=0;','multiplyGain=0;','applyGain x;', "f=str2func('applyGain');"]){
        const f=providerFixture()
        f.docs.set('/root/other.m',source)
        await assert.rejects(f.rename())
    }
    const dirty=providerFixture()
    dirty.open('/root/other.m').isDirty=true
    await assert.rejects(dirty.rename(),/Save/)
    const exists=providerFixture()
    exists.docs.set('/root/math/MULTIPLYGAIN.m','x=0;')
    await assert.rejects(exists.rename(),/already/)
    const huge=providerFixture()
    huge.docs.set('/root/other.m',' '.repeat(1024*1024+1))
    await assert.rejects(huge.rename(),/Incomplete/)
    const stopped=providerFixture()
    stopped.token.isCancellationRequested=true
    assert.equal(await stopped.rename(),undefined)
    const restricted=providerFixture()
    workspace.isTrusted=false
    assert.equal(await restricted.rename(),undefined)
    assert.deepEqual(restricted.reads,[])
})
test('rename • a closed caller modified during the scan invalidates the edits',async()=>{
    const f=providerFixture()
    const read=workspace.fs.readFile
    workspace.fs.readFile=async uri=>{
        const bytes=await read(uri)
        if(uri.path==='/root/other.m')f.docs.set(uri.path,'x=10;')
        return bytes
    }
    await assert.rejects(f.rename(),/Save/)
})
