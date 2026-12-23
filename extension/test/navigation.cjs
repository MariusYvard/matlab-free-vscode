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
workspace.asRelativePath=uri=>uri.path
const host={workspace,Uri,FileType:{File:1,Directory:2},
    MarkdownString:class{appendCodeblock(text){this.code=text;return this}appendText(help){this.help=help;return this}},
    Hover:class{constructor(contents){this.contents=contents}},
    SignatureInformation:class{constructor(label,help){Object.assign(this,{label,help})}},
    ParameterInformation:class{constructor(label){this.label=label}},SignatureHelp:class{},
    CompletionItem:class{constructor(label){this.label=label}},CompletionItemKind:{Function:3}}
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
        renameFile(from,to,options){assert.equal(this.edits.length,0);this.move=[from.path,to.path,options]}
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
            for(const p of docs.keys()){
                const parent=path.posix.dirname(p)
                if(path.posix.dirname(parent)===dir.path&&path.posix.basename(parent)==='@'+path.posix.basename(p,'.m'))
                    entries.push([path.posix.basename(parent),2])
            }
            if(dir.path==='/root')entries.push(['math',2],['alt',2],['skip',66])
            if(dir.path==='/root'&&docs.has('/root/private/applyGain.m'))entries.push(['private',2])
            if(docs.has('/root/+lab/+signal/gain.m')){
                if(dir.path==='/root')entries.push(['+lab',2])
                if(dir.path==='/root/+lab')entries.push(['+signal',2])
            }
            return entries
        },
        async stat(uri){
            if(docs.has(uri.path))return {type:1,size:Buffer.byteLength(docs.get(uri.path))}
            if(uri.path==='/root/@LinkTrap')return {type:66}
            if(/^\/root\/(models|shared)(\/\+\w+)?$/.test(uri.path)&&[...docs.keys()].some(p=>p.startsWith(uri.path+'/')))return {type:2}
            if(uri.path==='/root/+lab059'||/\/@\w+$/.test(uri.path)&&[...docs.keys()].some(p=>p.startsWith(uri.path+'/')))return {type:2}
            if(['/root/math','/root/alt','/root/+lab','/root/+lab056','/root/+lab/+signal','/root/private','/root/+lab/private'].includes(uri.path))return {type:2}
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

test('project • public confirmations reuse a source and never accept repeated or changed resolutions',async t=>{
    const {RustSession}=load('RustSession')
    const session=new RustSession()
    t.after(()=>session.dispose())
    const requests=['gain','lab.apply','lab.apply:gain']
    const files=[]
    session.execute=async(operation,payload)=>{
        if(operation==='project')files.push(JSON.parse(payload)[1])
        return requests.length?{missing:requests.shift(),error:'Unresolved'}:{text:'42'}
    }
    const resolver=Object.assign(()=>{}, {scoped:async request=>{
        const key=request.split(':').pop()
        return {key,body:key}
    }})
    assert.equal((await session.project('disp(42)',resolver)).text,'42')
    assert.deepEqual(files[2],{':':'v2\n:gain\nlab.apply:gain',gain:'gain','lab.apply':'lab.apply'})
    requests.push('gain','gain')
    await assert.rejects(session.project('disp(42)',resolver),/Unresolved/)
    requests.push('gain','lab.apply','lab.apply:gain')
    resolver.scoped=async request=>({key:request.split(':').pop(),body:request})
    await assert.rejects(session.project('disp(42)',resolver),/Unresolved/)
})

test('project • private and public collisions resolve per caller in both load orders, including explicit imports',async t=>{
    const {docs,doc}=providerFixture()
    const {projectResolver}=load('RustTools')
    const {RustSession}=load('RustSession')
    const session=new RustSession()
    t.after(()=>session.dispose())
    docs.set('/root/+lab/apply.m','function y=apply(x)\ny=gain(x);\nend')
    docs.set('/root/gain.m','function y=gain(x)\ny=x*2;\nend')
    const run=source=>session.project(source,projectResolver(doc.uri))
    const source='disp(gain(6)+lab.apply(6));'
    assert.equal((await run(source)).text,'24\n')
    docs.set('/root/+lab/private/gain.m','function y=gain(x)\ny=x*5;\nend')
    assert.equal((await run(source)).text,'42\n')
    assert.equal((await run('import lab.apply;\ndisp(gain(6)+apply(6));')).text,'42\n')
    docs.delete('/root/+lab/private/gain.m')
    docs.set('/root/private/gain.m','function y=gain(x)\ny=x*5;\nend')
    assert.equal((await run('disp(lab.apply(6)+gain(6));')).text,'42\n')
    await assert.rejects(run('import alt.gain\nimport lab.gain\ndisp(gain(2));'))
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

function privateFixture(){
    const f=providerFixture()
    const target='/root/private/applyGain.m'
    f.docs.set(target,'function z=applyGain(x, gain)\nz=x*gain;\nend')
    f.docs.set('/root/private/peer.m','z=applyGain(6,7);')
    f.docs.set('/root/math/caller.m','z=applyGain(2,3);')
    return {...f,target}
}

test('private • references and F2 isolate the owner and private peers from public and local names',async()=>{
    const f=privateFixture()
    const refs=await f.ref()
    assert.deepEqual(refs.map(r=>r.uri.path),[f.target,'/root/main.m','/root/other.m','/root/other.m','/root/private/peer.m'])
    const edit=await f.rename('privateScale')
    assert.deepEqual(edit.move,[f.target,'/root/private/privateScale.m',{overwrite:false}])
    assert.deepEqual(edit.edits.map(e=>e[0]),['/root/main.m','/root/other.m','/root/other.m',
        '/root/private/privateScale.m','/root/private/peer.m'])
    const declared=await f.hooks.registerRenameProvider.provideRenameEdits(
        f.open(f.target),new host.Position(0,12),'privateScale',f.token)
    assert.deepEqual(declared,edit)
    const publicEdit=await f.rename('publicScale',f.open('/root/math/caller.m'))
    assert.deepEqual(publicEdit.edits.map(e=>e[0]),['/root/math/publicScale.m','/root/math/caller.m'])
    const {projectResolver}=load('RustTools')
    const resolver=projectResolver(f.doc.uri)
    assert.equal((await resolver.scoped('peer')).key,':peer')
    assert.equal((await resolver.scoped(':peer:applyGain')).key,':peer:applyGain')
})

test('private • reject ambiguous renames, indexing expressions and private path leakage',async()=>{
    const f=privateFixture()
    f.docs.set('/root/publicScale.m','function z=publicScale(x)\nz=x;\nend')
    await assert.rejects(f.rename('publicScale'),/already/)
    f.docs.set('/root/other.m','import lab.*\nz=applyGain(2);')
    await assert.rejects(f.rename('privateScale'),/Ambiguous/)
    f.docs.set('/root/other.m','z=applyGain(2);')
    f.docs.set(f.target,f.docs.get(f.target)+'\nfunction x=local(x)\nend')
    await assert.rejects(f.rename('privateScale'),/Ambiguous/)
    for(const source of ['z=applyGain(2);\napplyGain=[1,2];','function z=f(applyGain)\nz=applyGain(1);']){
        f.docs.set('/root/main.m',source)
        const pos=new host.Position(0,source.lastIndexOf('applyGain(')+2)
        assert.equal(await f.hooks.registerDefinitionProvider.provideDefinition(f.doc,pos,f.token),undefined)
        assert.equal(await f.hooks.registerRenameProvider.prepareRename(f.doc,pos,f.token),undefined)
    }
    settings.unshift('private')
    try{
        const outsider=new Uri('/root/alt/caller.m')
        assert.deepEqual((await searchDirs(outsider)).map(d=>d.path),['/root/math'])
        assert.equal((await additionalSource(outsider,'applyGain')).target.path,'/root/math/applyGain.m')
    }finally{settings.shift()}
})

function packageFixture(){
    const f=providerFixture()
    const file='/root/+lab/+signal/gain.m'
    f.docs.set(file,'function y=gain(x)\n% Scale an input\n y=x*3;\nend')
    f.docs.set('/root/gain.m','function y=gain(x)\n y=x;\nend')
    f.docs.set('/root/main.m','z=lab.signal.gain(4); y=gain(9);')
    f.docs.set('/root/other.m',"s='lab.signal.gain(7)';\r\nf=@lab.signal.gain; % lab.signal.gain(3)")
    const pos=new host.Position(0,14)
    const refs=()=>f.hooks.registerReferenceProvider.provideReferences(f.doc,pos,{includeDeclaration:true},f.token)
    const renamePackage=(doc=f.doc,position=pos)=>f.hooks.registerRenameProvider.provideRenameEdits(doc,position,'scale',f.token)
    return {...f,file,refs,renamePackage}
}
test('package • F2 from call or declaration targets qualified calls and handles only',async()=>{
    const f=packageFixture()
    const refs=await f.refs()
    assert.deepEqual(refs.map(r=>[r.uri.path,r.range.start.line,r.range.start.character]),[
        [f.file,0,11],['/root/main.m',0,13],['/root/other.m',1,14]
    ])
    const edit=await f.renamePackage()
    assert.deepEqual(edit.edits.map(e=>e[0]),['/root/main.m','/root/other.m','/root/+lab/+signal/scale.m'])
    assert.deepEqual(edit.move,[f.file,'/root/+lab/+signal/scale.m',{overwrite:false}])
    assert.deepEqual(await f.renamePackage(f.open(f.file),new host.Position(0,12)),edit)
})
test('package • object shadowing, import, dynamic references and uncertain syntax block F2',async()=>{
    for(const source of ['lab=struct();z=lab.signal.gain(1);','function y=f(lab)\ny=lab.signal.gain(1);\nend',
        '[lab,k]=other(); lab.signal.gain(1);','import lab.signal.*','lab.signal.gain;', 'lab.signal. gain(1);',
        "f=str2func('lab.signal.gain');"]){
        const f=packageFixture()
        f.docs.set('/root/other.m',source)
        await assert.rejects(f.renamePackage(),/Ambiguous/,source)
    }
})
test('package • simple script import resolves a short name and rejects ambiguous imports',async()=>{
    const f=packageFixture()
    const name='import lab.signal.gain\n'
    const resolve=async prefix=>{
        f.docs.set(f.doc.uri.path,prefix+'z=gain(4);')
        return f.hooks.registerDefinitionProvider.provideDefinition(f.doc,new host.Position(0,prefix.length+3),f.token)
    }
    assert.equal((await resolve(name)).uri.path,f.file)
    assert.equal(await resolve(name+'import alt.gain\n'),undefined)
    assert.equal(await resolve(name+'gain=1;\n'),undefined)
})

const sensorClass=[
    '% Sensor','classdef (Sealed) Sensor','    methods','        function obj = Sensor()','        end',
    '        function y = read(obj)','            y = 1;','        end','    end',
    '    methods (Static, Access = public)','        function y = gain(x)','            % Calibration',
    '            if x > 0','                y = 7*x;','            end','        end','    end',
    '    methods (Static, Access = private)','        function y = hidden(x)','            y=x;','        end','    end','end'
].join('\r\n')

function classFolderFixture(){
    const f=providerFixture()
    const put=(name,source)=>f.docs.set('/root/'+name,source)
    const ask=async(text,hook,method,where=text.length)=>{
        f.docs.set(f.doc.uri.path,text)
        return f.hooks[hook][method](f.doc,new host.Position(0,where),f.token)
    }
    return {...f,put,
        complete:async text=>(await ask(text,'registerCompletionItemProvider','provideCompletionItems')).map(item=>item.label),
        locate:(text,key)=>ask(text,'registerDefinitionProvider','provideDefinition',text.lastIndexOf(key)+1),
        hover:(text,key)=>ask(text,'registerHoverProvider','provideHover',text.lastIndexOf(key)+1),
        signature:text=>ask(text,'registerSignatureHelpProvider','provideSignatureHelp')}
}
// Optional fixture tree outside the repository. Treat third-party .m files
// strictly as UTF-8 data and pin the Git blobs to the qualified revisions.
if(process.env.MFV_CLASS_SAMPLES)test('classes • real Chebfun folders and Robotics Toolbox accessors',async()=>{
    const f=classFolderFixture()
    const blobs={
        '@classicfun/classicfun.m':'939442c2e083a05dc67b497c7adb6c2999bc0dcc',
        '@classicfun/abs.m':'c876e33cb1836140ede2ffbe20d2f5c0feb86134',
        '@deltafun/deltafun.m':'bf12e75d14f6f8c0c1e0798b0b892b04d84191a6',
        '@deltafun/abs.m':'8578593c45ac3c11f9ffee9cc799580792d829ce',
        '@singfun/singfun.m':'7b21834946e326a273e86d27848309d44f55ba41',
        '@singfun/abs.m':'f77772acc69aa6de264dea830b105ebae122bd71',
        '@SerialLink/SerialLink.m':'55e52c7dacb60dff6d5231250bd7fcdc4ca155e8',
        '@SerialLink/fkine.m':'4dbfd9e099d4f00e5d51efc772c1aa98e80ec84d',
        'Link.m':'f67b3951cd266a4e2e55337376688049accd8741'
    }
    for(const [relative,sha] of Object.entries(blobs)){
        const bytes=require('node:fs').readFileSync(path.resolve(process.env.MFV_CLASS_SAMPLES,relative))
        assert.equal(require('node:crypto').createHash('sha1').update('blob '+bytes.length+'\0').update(bytes).digest('hex'),sha)
        const library=relative.includes('fun/')?'math/':'alt/'
        f.put(library+relative,bytes.toString('utf8'))
    }
    for(const name of ['classicfun','deltafun','singfun']){
        const prefix='obj='+name+'();'
        assert.equal((await f.locate(prefix,name)).uri.path,'/root/math/@'+name+'/'+name+'.m')
        assert.equal((await f.locate(prefix+'obj.abs();','abs')).uri.path,'/root/math/@'+name+'/abs.m')
    }
    const prefix='robot=SerialLink(links);'
    assert.equal((await f.locate(prefix+'robot.fkine(q);','fkine')).uri.path,'/root/alt/@SerialLink/fkine.m')
    assert.equal((await f.locate(prefix+'x=robot.offset;','offset')).range.line,679)
    assert.equal((await f.locate(prefix+'robot.offset=values;','offset')).range.line,668)
    const inertia=await f.hover('link=Link(); link.I=I3;','I=')
    assert.equal(inertia.contents.help,'set.I(l, v)')
})

function splitProject(t){
    const f=classFolderFixture()
    const project=path.resolve(__dirname,'../../examples/project060')
    const read=file=>require('node:fs').readFileSync(path.join(project,file),'utf8')
    const config=JSON.parse(read('project060.code-workspace'))
    const before=settings.splice(0,settings.length,...config.settings['matlabFree.sourceFolders'])
    t.after(()=>settings.splice(0,settings.length,...before))
    const child='models/+lab060/@Gauge060/Gauge060.m'
    const parent='shared/+sensors060/@Sensor060/'
    for(const file of [child,parent+'Sensor060.m',parent+'scale.m',parent+'zeroShift.m'])f.put(file,read(file))
    return {...f,child,parent,main:read('main060.m')}
}
test('classes • wildcard constructor, getter, external instance and static methods across configured roots',async t=>{
    const f=splitProject(t)
    const prefix='import lab060.*\ngauge = Gauge060(6);\n'
    assert.equal((await f.locate(prefix,'Gauge060')).uri.path,'/root/'+f.child)
    assert.ok((await f.complete('import lab060.*\nz=Gau')).includes('Gauge060'))
    assert.deepEqual(await f.complete(prefix+'gauge.'),['Reading','scale'])
    assert.deepEqual(await f.complete(prefix+'Gauge060.'),['zeroShift'])
    const getter=await f.locate(f.main,'Reading')
    assert.equal(getter.uri.path,'/root/'+f.parent+'Sensor060.m')
    assert.equal(getter.range.line,8)
    assert.equal(await f.locate(prefix+'gauge.Reading=2;','Reading'),undefined)
    assert.equal(await f.locate(prefix+'v=gauge.Raw;','Raw'),undefined)
    assert.equal((await f.locate(f.main,'scale(')).uri.path,'/root/'+f.parent+'scale.m')
    assert.equal((await f.locate(f.main,'zeroShift')).uri.path,'/root/'+f.parent+'zeroShift.m')
    assert.equal((await f.signature(prefix+'gauge.scale(')).signatures[0].label,'output = scale(factor)')
    assert.equal((await f.hover(f.main,'zeroShift')).contents.help,'Subtract the baseline from the given measurement.')
    // Without a class validator, only direct function files are included.
    assert.deepEqual(await load('ProjectPath').wildcardNames(f.doc.uri,['lab060']),[])
    settings.pop()
    assert.equal(await f.locate(f.main,'scale('),undefined)
    assert.equal((await f.locate(prefix,'Gauge060')).uri.path,'/root/'+f.child)
})
test('classes • project resolver follows wildcard classes and external members without crossing links',async t=>{
    const f=splitProject(t)
    const {projectResolver}=load('RustTools')
    const resolve=projectResolver(f.doc.uri)
    assert.deepEqual(await resolve.wildcard(['lab060']),['lab060.Gauge060'])
    assert.equal((await resolve.scoped('lab060.Gauge060')).key,'lab060.Gauge060')
    assert.equal((await resolve.scoped('sensors060.Sensor060.zeroShift')).key,'sensors060.Sensor060')
    assert.equal((await resolve.scoped('sensors060.Sensor060.zeroShift')).key,'sensors060.Sensor060.zeroShift')
    assert.match((await resolve.scoped('sensors060.Sensor060.scale')).body,/function output = scale/)
    assert.equal(resolve.locations.get('sensors060.Sensor060.scale').path,'/root/'+f.parent+'scale.m')
    assert.equal(await resolve.scoped('sensors060.Sensor060.nonexistent'),undefined)
    assert.equal(await resolve.scoped('sensors060.Sensor060../scale'),undefined)
    f.put('@LinkTrap/LinkTrap.m','classdef LinkTrap\nend')
    assert.equal(await resolve.scoped('LinkTrap'),undefined)
    assert.ok(!f.reads.some(name=>name.includes('@LinkTrap')))
})
test('classes • wildcard homonyms suppress suggestions, explicit names win and scans stay bounded',async t=>{
    const f=splitProject(t)
    f.put('shared/+other/@Gauge060/Gauge060.m','classdef Gauge060\nend')
    const imports='import lab060.*\nimport other.*\n'
    const call='obj=Gauge060(6);'
    assert.equal(await f.locate(imports+call,'Gauge060'),undefined)
    assert.ok(!(await f.complete(imports+'z=Gau')).includes('Gauge060'))
    assert.equal((await f.locate(imports+'import lab060.Gauge060\n'+call,'Gauge060')).uri.path,'/root/'+f.child)
    f.put('shared/+other/@Ghost/Ghost.m','function obj=Ghost()\nend')
    assert.ok(!(await f.complete('import other.*\nz=Gh')).includes('Ghost'))
    for(let i=0;i<17;i++)f.put('shared/+other/@C'+i+'/C'+i+'.m','classdef C'+i+'\nend')
    assert.equal(await f.locate('import other.*\n'+call,'Gauge060'),undefined)
    workspace.isTrusted=false
    try{assert.deepEqual(await f.complete('import lab060.*\n'+call+'obj.'),[])}
    finally{workspace.isTrusted=true}
})

test('classes • package @folder prioritizes getter and setter bodies and resolves external methods',async()=>{
    const f=classFolderFixture(),base='+lab059/@Meter059/'
    for(const file of ['Meter059.m','scale.m','rawSample.m']){
        f.put(base+file,require('node:fs').readFileSync(path.resolve(__dirname,'../../examples/project059',base+file),'utf8'))
    }
    const prefix='m=lab059.Meter059(6);'
    assert.deepEqual(await f.complete('lab059.'),['Meter059'])
    assert.equal((await f.locate(prefix,'Meter059')).uri.path,'/root/'+base+'Meter059.m')
    assert.deepEqual(await f.complete(prefix+'m.'),['Reading','scale'])
    assert.equal((await f.locate(prefix+'x=m.scale(7);','scale')).uri.path,'/root/'+base+'scale.m')
    assert.equal((await f.signature(prefix+'x=m.scale(')).signatures[0].label,'output = scale(factor)')
    assert.equal((await f.hover(prefix+'x=m.Reading;','Reading')).contents.help,'value = get.Reading(obj)')
    assert.equal((await f.locate(prefix+'x=m.Reading;','Reading')).range.line,11)
    assert.equal((await f.locate(prefix+'m.Reading=8;','Reading')).range.line,14)
    assert.equal((await f.locate(prefix+'m.Reading==8;','Reading')).range.line,11)
    assert.equal(await f.locate(prefix+'x=m.rawSample();','rawSample'),undefined)
    assert.equal(await f.locate(prefix+'x=m.Raw;','Raw'),undefined)
    assert.ok(!f.reads.some(name=>name.endsWith('rawSample.m')))
    f.put(base+'scale.m','function y=wrong(obj,x)\ny=x;\nend')
    assert.equal(await f.locate(prefix+'x=m.scale(7);','scale'),undefined)
})
test('classes • folder navigation rejects links, private setters and untrusted access',async()=>{
    const f=classFolderFixture()
    f.put('@LinkTrap/LinkTrap.m','classdef LinkTrap\nend')
    assert.equal(await f.locate('x=LinkTrap();','LinkTrap'),undefined)
    assert.ok(!f.reads.some(name=>name.includes('@LinkTrap')))
    f.put('@Meter/Meter.m','classdef Meter\nproperties (SetAccess=private)\nReading\nend\nend')
    f.put('@Meter/measure.m','function y=measure(obj,x)\ny=x;\nend')
    const prefix='m=Meter();'
    assert.equal(await f.locate(prefix+'m.Reading=8;','Reading'),undefined)
    assert.equal((await f.locate(prefix+'m.measure(8);','measure')).uri.path,'/root/@Meter/measure.m')
    workspace.isTrusted=false
    try{assert.deepEqual(await f.complete(prefix+'m.'),[])}
    finally{workspace.isTrusted=true}
})
test('classes • properties support read navigation, inherited getters, constants and hidden overrides',async()=>{
    const f=providerFixture(),target='/root/Probe058.m'
    const source=require('node:fs').readFileSync(path.resolve(__dirname,'../../examples/project058/Probe058.m'),'utf8')
    f.docs.set(target,source)
    f.docs.set('/root/Child.m','classdef Child < Probe058\nend')
    const ask=async(text,hook,method,where=text.length)=>{
        f.docs.set(f.doc.uri.path,text)
        return f.hooks[hook][method](f.doc,new host.Position(0,where),f.token)
    }
    const complete=async(text)=>(await ask(text,'registerCompletionItemProvider','provideCompletionItems')).map(i=>i.label)
    const locate=(text,key)=>ask(text,'registerDefinitionProvider','provideDefinition',text.lastIndexOf(key)+1)
    const prefix='p=Child();v=p.'
    assert.deepEqual(await complete(prefix),['Gain','Unit'])
    assert.deepEqual(await complete('Probe058.'),['Unit'])
    assert.equal((await locate(prefix+'Gain;','Gain')).uri.path,target)
    assert.equal((await locate('unit=Probe058.Unit;','Unit')).range.line,5)
    assert.equal(await locate(prefix+'Calibration;','Calibration'),undefined)
    assert.equal(await locate(prefix+'DebugState;','DebugState'),undefined)
    assert.equal(await locate('x=Probe058.Gain;','Gain'),undefined)
    assert.equal(await locate('p=Child();p=42;v=p.Gain;','Gain'),undefined)
    const hover=await ask(prefix+'Gain;','registerHoverProvider','provideHover',prefix.length+1)
    assert.equal(hover.contents.code,'Gain (1,1) double')
    assert.equal(await ask(prefix+'Gain;','registerRenameProvider','prepareRename',prefix.length+1),undefined)
    f.docs.set('/root/Child.m','classdef Child < Probe058\nproperties (Access=private)\nGain\nend\nend')
    assert.deepEqual(await complete(prefix),['Unit'])
})

test('classes • inherited public methods resolve to their owner and respect visibility and overrides',async()=>{
    const f=providerFixture()
    const parent='/root/+lab056/Transducer056.m',child='/root/+lab056/Probe056.m'
    for(const file of [parent,child]){
        const source=require('node:fs').readFileSync(path.resolve(__dirname,'../../examples/project056',file.slice(6)),'utf8')
        f.docs.set(file,source)
    }
    const prefix='p=lab056.Probe056();p.'
    const ask=async(text,hook,method,where=text.length)=>{
        f.docs.set(f.doc.uri.path,text)
        return f.hooks[hook][method](f.doc,new host.Position(0,where),f.token)
    }
    const complete=async(text)=> (await ask(text,'registerCompletionItemProvider','provideCompletionItems')).map(i=>i.label)
    const locate=(text,name)=>ask(text,'registerDefinitionProvider','provideDefinition',text.lastIndexOf(name)+1)
    assert.deepEqual(await complete(prefix),['zero','convert'])
    assert.deepEqual(await complete('lab056.Probe056.'),['coefficient'])
    assert.equal((await locate(prefix+'convert(6,7);','convert')).uri.path,parent)
    assert.equal((await locate('lab056.Probe056.coefficient();','coefficient')).uri.path,parent)
    assert.equal(await locate(prefix+'correction();','correction'),undefined)
    const sig=await ask(prefix+'convert(6,','registerSignatureHelpProvider','provideSignatureHelp')
    assert.equal(sig.signatures[0].label,'y = convert(samples, gain)')
    assert.equal(sig.activeParameter,1)
    const source=f.docs.get(child)
    f.docs.set(child,source.replace('zero(obj)','convert(obj)'))
    assert.equal((await locate(prefix+'convert();','convert')).uri.path,child)
    f.docs.set(child,f.docs.get(child).replace('methods','methods (Access = private)'))
    assert.deepEqual(await complete(prefix),[])
    f.docs.set(child,source.replace('methods','methods (Access = private)').replace('zero(obj)','Probe056()'))
    assert.deepEqual(await complete(prefix),[])
    assert.equal(await locate('p=lab056.Probe056();','Probe056'),undefined)
    f.docs.set(child,source)
    f.docs.set(parent,f.docs.get(parent).replace('classdef Transducer056','classdef Transducer056 < lab056.Probe056'))
    assert.deepEqual(await complete(prefix),['zero','convert'])
})

test('classes • class outline preserves ranges, attributes, CRLF and excludes nested functions',()=>{
    const {classOutline}=load('Navigation')
    const source=sensorClass.replace('y = 7*x;','y = 7*x;\r\nfunction z = nested()\r\nz=0;\r\nend')
    const cls=classOutline(source)
    assert.equal(cls.name,'Sensor')
    assert.equal(cls.last,25)
    assert.deepEqual(cls.methods.map(m=>[m.name,m.exposed]),[['Sensor',false],['read',false],['gain',true],['hidden',false]])
    assert.equal(cls.methods[2].help,'Calibration')
    assert.equal(classOutline(source+'\r\nfunction z=local()\nend').hasHelpers,true)
    for(const m of cls.methods)assert.equal(source.slice(m.start,m.start+m.name.length),m.name)
    assert.equal(classOutline(source.slice(0,-3)),undefined)
    assert.equal(classOutline('x="classdef Sensor";'),undefined)
})

test('classes • constructors, static methods, package imports and shadowing use read-only navigation',async()=>{
    const f=providerFixture()
    const target='/root/+lab/Sensor.m'
    f.docs.set(target,sensorClass)
    const locate=async(text,name,hook='registerDefinitionProvider')=>{
        f.docs.set(f.doc.uri.path,text)
        const pos=new host.Position(0,text.lastIndexOf(name)+1)
        const provider=f.hooks[hook]
        return (provider.provideDefinition??provider.prepareRename)(f.doc,pos,f.token)
    }
    const constructor=await locate('s=lab.Sensor();','Sensor')
    assert.equal(constructor.uri.path,target)
    assert.equal(constructor.range.line,3)
    const method=await locate('z=lab.Sensor.gain(6);','gain')
    assert.equal(method.uri.path,target)
    assert.equal(method.range.line,10)
    const hover=await f.hooks.registerHoverProvider.provideHover(f.doc,new host.Position(0,14),f.token)
    assert.equal(hover.contents.help,'Calibration')
    assert.equal(hover.contents.code,'y = gain(x)')
    const signature=await f.hooks.registerSignatureHelpProvider.provideSignatureHelp(f.doc,new host.Position(0,18),f.token)
    assert.equal(signature.signatures[0].parameters[0].label,'x')
    assert.equal((await locate('import lab.Sensor\nz=Sensor.gain(6);','gain')).uri.path,target)
    assert.equal(await locate('lab.Sensor.hidden(2);','hidden'),undefined)
    assert.equal(await locate('lab.Sensor.read(2);','read'),undefined)
    assert.equal(await locate('lab=1;lab.Sensor.gain(2);','gain'),undefined)
    assert.equal(await locate('z=lab.Sensor.gain(6);','gain','registerRenameProvider'),undefined)
    f.docs.set(f.doc.uri.path,'lab.Sensor.')
    const items=await f.hooks.registerCompletionItemProvider.provideCompletionItems(f.doc,new host.Position(0,11),f.token)
    assert.deepEqual(items.map(item=>item.label),['gain'])
    assert.equal(items[0].documentation,'Calibration')
})

test('wildcards • F12 and completion suppress ambiguous short names and prefer explicit imports',async()=>{
    const f=packageFixture()
    const wildcard='import lab.signal.*;\n'
    const resolve=async prefix=>{
        f.docs.set(f.doc.uri.path,prefix+'z=gain(4);')
        return f.hooks.registerDefinitionProvider.provideDefinition(f.doc,new host.Position(0,prefix.length+3),f.token)
    }
    workspace.asRelativePath=uri=>uri.path
    const complete=async prefix=>{
        f.docs.set(f.doc.uri.path,prefix+'z=ga')
        const items=await f.hooks.registerCompletionItemProvider.provideCompletionItems(f.doc,new host.Position(0,prefix.length+4),f.token)
        return items.find(item=>item.label==='gain')
    }
    assert.equal((await resolve(wildcard)).uri.path,f.file)
    assert.equal((await complete(wildcard)).detail,'lab.signal.gain')
    f.docs.set('/root/+lab/gain.m','function y=gain(x)\ny=x;\nend')
    const conflict=wildcard+'import lab.*\n'
    assert.equal(await resolve(conflict),undefined)
    assert.equal(await complete(conflict),undefined)
    assert.equal((await resolve(conflict+'import lab.signal.gain\n')).uri.path,f.file)
    assert.equal(await resolve('import link.*\n'),undefined)
})

test('wildcards • bounded inventory rejects invalid, missing, oversized or untrusted package scans',async()=>{
    const f=packageFixture()
    const {wildcardNames}=load('ProjectPath')
    const names=packages=>wildcardNames(f.doc.uri,packages)
    assert.ok((await names(['lab.signal'])).includes('lab.signal.gain'))
    for(const bad of [['../lab'],['lab.*'],['missing'],['lab','lab'],['link']])await assert.rejects(names(bad))
    for(let i=0;i<257;i++)f.docs.set('/root/+lab/f'+i+'.m','')
    await assert.rejects(names(['lab']),/oversized/)
    workspace.isTrusted=false
    try{await assert.rejects(names(['lab.signal']))}finally{workspace.isTrusted=true}
})

test('wildcards • project replay stores the inventory and loads only requested dependencies',async t=>{
    const {doc,docs,reads}=packageFixture()
    const {projectResolver}=load('RustTools')
    const {RustSession}=load('RustSession')
    const session=new RustSession()
    t.after(()=>session.dispose())
    docs.set('/root/+lab/+signal/unused.m','function y=unused(x)\ny=x;\nend')
    const requests=['*lab.signal','lab.signal.gain','gain']
    const frames=[]
    session.execute=async(operation,payload)=>{
        if(operation==='project')frames.push(JSON.parse(payload)[1])
        return requests.length?{missing:requests.shift()}:{text:'42'}
    }
    await session.project('import lab.signal.*\ndisp(gain(14))',projectResolver(doc.uri))
    const inventory='v2\n*lab.signal.gain\n*lab.signal.unused'
    assert.deepEqual(frames[0],{':':inventory})
    assert.equal(frames[1][':'],inventory)
    assert.equal(frames[2][':'],inventory+'\n:gain')
    assert.equal(frames[2]['lab.signal.gain'],docs.get('/root/+lab/+signal/gain.m'))
    assert.ok(!reads.includes('/root/+lab/+signal/unused.m'))
})

test('wildcards • packaged worker resolves imported names without leaking them into the next script',async t=>{
    const {doc,docs}=packageFixture()
    const {projectResolver}=load('RustTools')
    const {RustSession}=load('RustSession')
    const session=new RustSession(true)
    t.after(()=>session.dispose())
    docs.set('/root/+lab/+signal/gain.m','function y=gain(x)\ny=x*7;\nend')
    docs.set('/root/+lab/gain.m','function y=gain(x)\ny=x;\nend')
    const run=source=>session.project(source,projectResolver(doc.uri))
    const src='import lab.signal.*\nz=gain(6);disp(z);'
    assert.equal((await run(src)).text,'42\n')
    await assert.rejects(run('import lab.*\n'+src),/Ambiguous import/)
    assert.equal((await run('disp(z);')).text,'42\n')
    assert.equal((await run('disp(gain(6));')).text,'6\n')
    assert.equal((await run('import lab.*\ndisp(gain(6));')).text,'6\n')
})

test('package • apply and reverse provider edits on a disposable disk copy, compare all bytes',async t=>{
    const fs=require('node:fs/promises')
    const folder=await fs.mkdtemp(path.join(require('node:os').tmpdir(),'mfv-project050-'))
    t.after(()=>fs.rm(folder,{recursive:true,force:true}))
    await fs.cp(path.resolve(__dirname,'../../examples/project049'),folder,{recursive:true})
    const disk=p=>{
        assert.ok(p.startsWith('/root/')&&!p.includes('..'))
        return path.join(folder,p.slice(6))
    }
    const {docs,open,hooks,token}=providerFixture()
    docs.clear()
    const snapshot=async()=>{
        const files={}
        for(const entry of await fs.readdir(folder,{recursive:true})){
            const p='/root/'+entry.replaceAll('\\','/')
            if((await fs.stat(disk(p))).isFile())files[p]=await fs.readFile(disk(p))
        }
        return files
    }
    const before=await snapshot()
    const refresh=async()=>{
        docs.clear()
        for(const [p,bytes] of Object.entries(await snapshot()))docs.set(p,bytes.toString())
        workspace.textDocuments=[]
    }
    workspace.fs={
        async stat(uri){
            const s=await fs.lstat(disk(uri.path))
            return {size:s.size,type:s.isFile()?1:s.isDirectory()?2:64}
        },
        async readFile(uri){return fs.readFile(disk(uri.path))},
        async readDirectory(uri){
            const entries=await fs.readdir(disk(uri.path+'/'),{withFileTypes:true})
            return entries.map(e=>[e.name,e.isFile()?1:e.isDirectory()?2:64])
        }
    }
    async function apply(from,to,caller='/root/main049.m'){
        await refresh()
        const doc=open(caller)
        // The small document double reports a flat offset. Use the actual
        // line and character for range.contains on the captured edits.
        const offset=doc.getText().lastIndexOf(from)
        const lines=doc.getText().slice(0,offset).split(/\r?\n/)
        const pos=new host.Position(lines.length-1,lines.at(-1).length)
        doc.getWordRangeAtPosition=()=>new host.Range(0,offset,0,offset+from.length)
        const edit=await hooks.registerRenameProvider.provideRenameEdits(doc,pos,to,token)
        assert.equal(edit.edits.length,2)
        const [oldFile,newFile]=edit.move
        await assert.rejects(fs.stat(disk(newFile)),e=>e.code==='ENOENT')
        await fs.rename(disk(oldFile),disk(newFile))
        await refresh()
        for(const [p,line,column,name] of edit.edits){
            assert.notEqual(p,oldFile)
            const source=docs.get(p)
            const at=source.split('\n').slice(0,line).reduce((n,s)=>n+s.length+1,0)+column
            assert.equal(source.slice(at,at+from.length),from)
            await fs.writeFile(disk(p),source.slice(0,at)+name+source.slice(at+from.length))
        }

    }
    await apply('apply049','multiply050')
    assert.match(await fs.readFile(disk('/root/main049.m'),'utf8'),/lab049\.signal049\.multiply050\(6\)/)
    await apply('multiply050','apply049')
    assert.deepEqual(await snapshot(),before)
    const pkg='/root/+lab049/+signal049'
    await apply('gain049','privateScale051')
    assert.match(await fs.readFile(disk('/root/main049.m'),'utf8'),/direct = privateScale051\(6\)/)
    assert.deepEqual(await fs.readFile(disk(pkg+'/private/gain049.m')),before[pkg+'/private/gain049.m'])
    await apply('privateScale051','gain049')
    assert.deepEqual(await snapshot(),before)
    await apply('gain049','nestedScale051',pkg+'/apply049.m')
    assert.match(await fs.readFile(disk(pkg+'/apply049.m'),'utf8'),/y = nestedScale051\(x\)/)
    assert.deepEqual(await fs.readFile(disk('/root/private/gain049.m')),before['/root/private/gain049.m'])
    await apply('nestedScale051','gain049',pkg+'/apply049.m')
    assert.deepEqual(await snapshot(),before)
})

test('classes • constructor bindings resolve public instance methods, signatures and completion only',async()=>{
    const f=providerFixture(),target='/root/+lab/Sensor.m'
    f.docs.set(target,sensorClass.replace('read(obj)','read(obj, x, scale)\r\n            % Calibrated output')
        .replace('Static, Access = private','Access = private'))
    const text='s=lab.Sensor();\r\ny=s.read(6,7);'
    const set=code=>{f.docs.set(f.doc.uri.path,code);return new host.Position(0,code.lastIndexOf('read')+1)}
    const locate=code=>f.hooks.registerDefinitionProvider.provideDefinition(f.doc,set(code),f.token)
    const method=await locate(text)
    assert.equal(method.uri.path,target)
    assert.equal(method.range.line,5)
    const hover=await f.hooks.registerHoverProvider.provideHover(f.doc,set(text),f.token)
    assert.equal(hover.contents.code,'y = read(x, scale)')
    assert.equal(hover.contents.help,'Calibrated output')
    const sig=await f.hooks.registerSignatureHelpProvider.provideSignatureHelp(f.doc,new host.Position(0,text.indexOf('7')),f.token)
    assert.deepEqual(sig.signatures[0].parameters.map(p=>p.label),['x','scale'])
    assert.equal(sig.activeParameter,1)
    assert.equal(await f.hooks.registerRenameProvider.prepareRename(f.doc,set(text),f.token),undefined)
    assert.equal((await locate('import lab.Sensor\ns=Sensor();s.read(4);')).uri.path,target)
    assert.equal((await locate('s=lab.Sensor(max([1;2]),f(g(3)));s.read(4);')).uri.path,target)
    for(const text of ['s=lab.Sensor(f(1))+other();s.read(1);','s=lab.Sensor(f([2)));s.read(1);',
        's=lab.Sensor(1).other();s.read(1);','s=lab.Sensor((1);s.read(1);'])
        assert.equal(await locate(text),undefined,text)
    const prefix='s=lab.Sensor();s.'
    set(prefix)
    const items=await f.hooks.registerCompletionItemProvider.provideCompletionItems(f.doc,new host.Position(0,prefix.length),f.token)
    assert.deepEqual(items.map(i=>i.label),['read'])
    assert.equal(items[0].detail,'y = read(x, scale)')
    for(const code of ['s.read(1);s=lab.Sensor();','s=lab.Sensor();s=42;s.read(1);',
        's=lab.Sensor();clear s;s.read(1);','if x\ns=lab.Sensor();\nend\ns.read(1);',
        's=lab.Sensor()+2;s.read(1);','s=lab.Sensor();[s,x]=f();s.read(1);'])
        assert.equal(await locate(code),undefined,code)
})
