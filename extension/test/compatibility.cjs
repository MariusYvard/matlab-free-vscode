const test=require('node:test')
const assert=require('node:assert/strict')
const path=require('node:path')
const {buildSync}=require('esbuild')
const src=path.resolve(__dirname,'../src')
function bundle(file,host){
    const code=buildSync({entryPoints:[path.join(src,file+'.ts')],platform:'node',bundle:true,
        external:['vscode'],write:false}).outputFiles[0].text
    const mod={exports:{}}
    new Function('module','require','__dirname',code)(mod,key=>key==='vscode'?host:require(key),src)
    return mod.exports
}
const {analyzeCompatibility:scan}=bundle('CompatibilityScan')
const scope={names:new Set(['disp','zeros','ones','eye','plot','sin','helper']),binaries:new Map([['opaque','opaque.mexw64'],['secret','secret.p']])}

test('compatibility • unresolved targets, binary inputs and dynamic dispatch are distinct',()=>{
    const s='y = foo(1); x = opaque(3); z = secret(x); eval("abc()"); gpuArray(x);'
    const hits=scan(s,scope,false)
    assert.deepEqual(hits.map(h=>h.code),['MFV_UNKNOWN','MFV_BINARY','MFV_BINARY','MFV_DYNAMIC','MFV_UNSUPPORTED'])
    assert.deepEqual(hits.map(h=>s.slice(h.start,h.start+h.length)),['foo','opaque','secret','eval','gpuArray'])
    assert.match(hits[1].message,/opaque.mexw64/)
    assert.equal(scan('opaque(1)',{...scope,names:new Set(['opaque'])},false).length,0)
    assert.match(scan('odd(2)',scope,true)[0].message,/non résolu/)
})
test('compatibility • skip comments, literals, indexing, local functions and handles',()=>{
    const s=[
        '\uFEFF% noCall(1)','%{','bad(1)','%}',"s='call(''x'') %'; b=\"bad(\"\"x\"\")\";",
        'A = [1 2; 3 4]; b=A(1,:); c=A(end);',"z=A'; w=z(1);",'A(4,5)=0;',
        'f=@(u) u(1)+sin(u(2)); y=f(A); h=obj.method(2);',
        '[first,last]=helper(1); z=last(1); y=local(... and neverCall(2)','first);',
        'function y=local(v)','y=v(1);','end'
    ].join('\r\n')
    assert.deepEqual(scan(s,scope,true),[])
})
test('compatibility • dimension inference limits and invalidation',()=>{
    const s='A=ones(2,3); B=zeros(4,2); C=A*B;'
    const [hit]=scan(s,scope,true)
    assert.equal(hit.code,'MFV_SHAPE')
    assert.equal(hit.start,s.indexOf('*'))
    assert.match(hit.message,/2×3 \* 4×2/)
    assert.equal(scan('a = [1 2;3 4]; b=eye(3); z=a*b;',scope,false).length,1)
    assert.equal(scan('z=ones(2,3) * zeros(4,2)',scope,false)[0].code,'MFV_SHAPE')
    assert.deepEqual(scan('z=ones(2,3)*zeros(4,2); function a=ones(m,n); a=1; end',scope,false),[])
    for(const mid of ['B=eye(3);','B=ones(1);','B=helper(2);','B(4,1)=1;','if 1; B=eye(3); end;']){
        assert.deepEqual(scan(s.replace('C=',mid+'C='),scope,false),[])
    }
    assert.deepEqual(scan(s.replace('A*B','A.*B'),scope,false),[])
    assert.equal(scan('foo(1);\n'.repeat(1000),scope,false,8).length,8)
})
function fakeHost(){
    const commands=new Map(),reports=[],diagnostics=new Map()
    const files=new Map([['/workspace/other.m','unrelated(0)'],['/workspace/sub/demo.m','stale()'],
        ['/workspace/sub/helper.m','function y=helper(x)\ny=x(1);\nend'],
        ['/workspace/sub/native.p','secret bytes'],['/workspace/sub/native2.mexa64','binary bytes'],
        ['/workspace/sub/huge.m',' '.repeat(1024*1024+1)]])
    const reads=[]
    class Uri{
        constructor(p){this.path=p;this.scheme='file'}
        static joinPath(u,...parts){return new Uri(path.posix.join(u.path,...parts))}
        toString(){return this.path}
    }
    const subscribe=()=>({dispose(){}})
    const doc=(name,body)=>({uri:new Uri(name),languageId:'matlab',getText:()=>body})
    const open=doc('/workspace/sub/demo.m','x=helper(1);\r\nA=ones(2,3); B=zeros(4,2); C=A*B;\r\ny=native(x); missing(1);')
    const fs={
        async stat(uri){const file=files.get(uri.path);return file?{type:1,size:file.length}:{type:2,size:0}},
        async readDirectory(uri){
            assert.equal(uri.path,'/workspace/sub')
            return [...files.keys()].filter(p=>path.posix.dirname(p)===uri.path).map(p=>[path.posix.basename(p),1])
                .concat([['node_modules',2],['link',66]])
        },
        async readFile(uri){reads.push(uri.path);return Buffer.from(files.get(uri.path))}
    }
    const host={
        Uri,FileType:{File:1,Directory:2},env:{language:'en'},ProgressLocation:{Notification:1},
        DiagnosticSeverity:{Warning:1,Information:2},
        Range:class{constructor(line,col){this.line=line;this.col=col}},
        Diagnostic:class{constructor(range,message,severity){Object.assign(this,{range,message,severity})}},
        commands:{registerCommand(name,f){commands.set(name,f);return subscribe()}},
        languages:{createDiagnosticCollection(){return {
            clear(){diagnostics.clear()},set(batch){for(const [uri,ds] of batch)diagnostics.set(uri.path,ds)}
        }}},
        workspace:{textDocuments:[open],fs,asRelativePath:u=>u.path,onDidChangeTextDocument:subscribe,
            onDidDeleteFiles:subscribe,onDidRenameFiles:subscribe},
        window:{
            activeTextEditor:{document:doc('/workspace/other.m','unrelated()')},
            withProgress(_,f){return f({report(){}},{isCancellationRequested:false})},
            createOutputChannel(){return {show(){},clear(){reports.length=0},appendLine(line){reports.push(line)}}},
            showErrorMessage(msg){throw Error(msg)}
        }
    }
    bundle('Compatibility',host).registerCompatibility({subscriptions:[]})
    return {host,commands,reports,diagnostics,reads,open}
}
test('compatibility • file URI takes precedence, unsaved edits, folder limits, no binary reads',async()=>{
    const {host,commands,reports,diagnostics,reads,open}=fakeHost()
    const file=await commands.get('matlab-free.analyzeFile')(open.uri)
    assert.deepEqual(file,{files:1,warnings:2,unresolved:1,skipped:0,truncated:false})
    const hits=diagnostics.get(open.uri.path)
    assert.deepEqual(hits.map(h=>h.code),['MFV_SHAPE','MFV_BINARY','MFV_UNKNOWN'])
    assert.equal(hits[1].range.line,2)
    assert.equal(hits[1].range.col,2)
    assert.deepEqual(reads,[])
    const folder=await commands.get('matlab-free.analyzeFolder')(new host.Uri('/workspace/sub'))
    assert.deepEqual(folder,{...file,files:2,skipped:1})
    assert.deepEqual(reads,['/workspace/sub/helper.m'])
    assert.match(reports.join('\n'),/native.p/)
    assert.match(reports.join('\n'),/huge.m/)
})

test('0.67 • declarations, calls in defaults and unsupported options have distinct spans',()=>{
    const source='function y=f(x,opt)\r\narguments\r\n x (1,1) double {mustBeInRange(x,0,1)} = unknownDefault(3)\r\n opt.Gain (1,1) double = 1\r\nend\r\narguments (Output)\r\n y (1,1) double\r\nend\r\ny=unknownCall(x);\r\nend'
    const hits=scan(source,scope,true)
    assert.deepEqual(hits.map(h=>[h.code,source.slice(h.start,h.start+h.length)]),[
        ['MFV_UNKNOWN','unknownDefault'],['MFV_UNSUPPORTED','opt.Gain'],['MFV_UNKNOWN','unknownCall']])
    assert.match(hits[1].message,/nom-valeur/)
    assert.equal(scan('function y=f(x)\narguments (Output,Repeating)\ny\nend\nend',scope,false)[0].code,'MFV_UNSUPPORTED')
    assert.deepEqual(scan('classdef C\nproperties\nValue (1,1) single {mustBeGreaterThan(Value,0)} = 2\nend\nend',scope,false),[])
    assert.equal(scan('x=mustBeInRange(2,0,4)',scope,false)[0].code,'MFV_UNKNOWN')
})
