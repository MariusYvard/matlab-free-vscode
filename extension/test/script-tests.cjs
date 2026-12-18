const test=require('node:test')
const assert=require('node:assert/strict')
const fs=require('node:fs')
const os=require('node:os')
const path=require('node:path')
const {buildSync}=require('esbuild')
const bundle=buildSync({entryPoints:[path.resolve(__dirname,'../src/ScriptTests.ts')],
    bundle:true,external:['vscode'],platform:'node',write:false}).outputFiles[0].text
const token=()=>({isCancellationRequested:false,onCancellationRequested(){return {dispose(){}}}})
function setup(t,files={},trusted=true){
    const folder=fs.mkdtempSync(path.join(os.tmpdir(),'mfv-tests-'))
    t.after(()=>fs.rmSync(folder,{recursive:true,force:true}))
    const uri=fsPath=>({scheme:'file',fsPath,toString:()=>fsPath})
    const list=Object.entries(files).map(([name,body])=>{
        const file=path.join(folder,name)
        fs.writeFileSync(file,body)
        return uri(file)
    })
    let registered=0,probeCount=0
    const events=[]
    const items=new Map()
    items.replace=values=>{items.clear();for(const item of values)items.set(item.id,item)}
    const controller={
        items,
        createTestItem:(id,label,uri)=>({id,label,uri}),
        createRunProfile(label,kind,handler){this.run=handler},
        createTestRun(){
            const run={token:token(),end(){events.push(['end'])}}
            for(const type of ['started','enqueued','skipped','errored','failed','passed'])
                run[type]=(item,detail)=>events.push([type,item.label,detail?.message,detail?.location?.pos.line])
            run.appendOutput=(text,_,item)=>events.push(['output',item.label,text])
            return run
        },
        dispose(){}
    }
    const host={
        env:{language:'en'},TestRunProfileKind:{Run:1},
        tests:{createTestController(){registered++;return controller}},
        window:{setStatusBarMessage(){events.push(['partial'])}},
        workspace:{
            isTrusted:trusted,textDocuments:[],getWorkspaceFolder:()=>({uri:uri(folder)}),
            onDidGrantWorkspaceTrust(){},onDidSaveTextDocument(){},onDidChangeWorkspaceFolders(){},
            asRelativePath:u=>path.basename(u.fsPath),
            async findFiles(glob,exclude,count){
                probeCount++
                assert.match(glob,/est/)
                assert.match(exclude,/node_modules/)
                assert.equal(count,257)
                return list
            },
            fs:{stat:async u=>({type:1,size:fs.statSync(u.fsPath).size}),readFile:async u=>fs.readFileSync(u.fsPath)}
        },
        FileType:{File:1},Uri:{joinPath:(u,...parts)=>uri(path.join(u.fsPath,...parts))},
        Range:class{constructor(line){this.line=line}},
        Location:class{constructor(uri,pos){this.uri=uri;this.pos=pos}},
        Position:class{constructor(line){this.line=line}},
        TestMessage:class{constructor(message){this.message=message}}
    }
    const mod={exports:{}}
    new Function('module','require','__dirname',bundle)(mod,k=>k==='vscode'?host:require(k),path.resolve(process.env.MFV_TEST_OUT||'out'))
    const context={subscriptions:[]}
    mod.exports.registerScriptTests(context)
    t.after(()=>{for(const d of context.subscriptions)d?.dispose?.()})
    return {folder,controller,host,events,items,list,registered,probes:()=>probeCount,...mod.exports}
}
test('Test Explorer • no controller or file reads before trust',t=>{
    const f=setup(t,{},false)
    assert.equal(f.registered,0)
    assert.equal(f.probes(),0)
})
test('Test Explorer • bounded, lazy discovery excludes helper, function, class and comments',async t=>{
    const f=setup(t,{
        'testOne.m':"% assert(false)\r\nx='assert(2)';\r\nassert(1==1);",
        'testHelper.m':'function testHelper\nassert(false)\nend',
        'testClass.m':'classdef testClass\nassert(true)\nend',
        'testComment.m':'%{\nassert(true)\n%}',
        'testNested.m':'if false\nassert(true)\nend',
        'testReturn.m':'return;\nassert(1==1)',
        'testBig.m':' '.repeat(262145),
        'testNul.m':'assert(1==1);\0',
        'testLocal.m':'x=0;\nfunction test()\nassert(1==1);\nend',
        'other.m':'assert(1==1)'
    })
    assert.equal(f.probes(),0)
    await f.controller.resolveHandler()
    assert.equal(f.items.size,1)
    assert.equal([...f.items.values()][0].range.line,2)
    assert.deepEqual(f.events,[['partial']])
    f.list.length=0
    await f.controller.refreshHandler({isCancellationRequested:true})
    assert.equal(f.items.size,1)
    await f.controller.refreshHandler(token())
    assert.equal(f.items.size,0)
})
test('Test Explorer • real Rust script success, isolation, assertion failure, dependencies and exclusions',async t=>{
    const f=setup(t,{
        'testSignal.m':fs.readFileSync(path.resolve(__dirname,'../../examples/tests/testSignal.m')),
        'isolationTest.m':"assert(exist('samples','var') == 0);",
        'testBad.m':"x=3;\nassert(x==4,'expected four');",
        'testSkip.m':'assert(1==0);',
        'testCall.m':'assert(doubleMe(4)==8);'
    })
    fs.writeFileSync(path.join(f.folder,'doubleMe.m'),'function y=doubleMe(x)\ny=x*2;\nend')
    await f.controller.resolveHandler()
    await f.controller.run({exclude:[...f.items.values()].filter(i=>i.label==='testSkip.m')},token())
    assert.deepEqual(f.events.filter(e=>e[0]==='passed').map(e=>e[1]),['testSignal.m','isolationTest.m','testCall.m'],JSON.stringify(f.events))
    assert.ok(f.events.some(e=>e[0]==='output'&&e[2].includes('Signal OK')))
    const failed=f.events.filter(e=>e[0]==='failed')
    assert.equal(failed.length,1)
    assert.match(failed[0][2],/expected four/)
    assert.equal(failed[0][3],1)
    assert.ok(f.events.every(e=>e[1]!=='testSkip.m'))
    assert.deepEqual(f.events.at(-1),['end'])
})
test('Test Explorer • stale and dirty scripts cannot produce a false pass',async t=>{
    const f=setup(t,{'testDirty.m':'assert(1==1);','testStale.m':'assert(1==1);','testOk.m':'assert(1==1);'})
    await f.controller.resolveHandler()
    f.host.workspace.textDocuments.push({uri:f.list[0],isDirty:true})
    fs.writeFileSync(f.list[1].fsPath,'disp(1)')
    await f.controller.run({include:[...f.items.values()].slice(0,2)},token())
    assert.equal(f.events.filter(e=>e[0]==='errored').length,2)
    assert.equal(f.events.filter(e=>e[0]==='passed'||e[0]==='failed').length,0)
})
const suite=(...tests)=>[
    'function tests=testSuite()',
    'tests = functiontests(localfunctions);',
    'end',...tests.flatMap(([fn,...body])=>['function '+fn+'(tc)',...body,'end'])
].join('\r\n')
test('functiontests • independent selectable cases in a real Rust session',async t=>{
    const f=setup(t,{'testStructured048.m':fs.readFileSync(path.resolve(__dirname,'../../examples/tests/testStructured048.m'))})
    await f.controller.resolveHandler()
    const list=[...f.items.values()]
    assert.deepEqual(list.map(i=>i.label),['testCalibration','testTolerance','signalTest'].map(s=>'testStructured048.m › '+s))
    assert.deepEqual(list.map(i=>i.range.line),[4,11,15])
    await f.controller.run({include:[list[1]]},token())
    assert.deepEqual(f.events.filter(e=>e[0]==='passed').map(e=>e[1]),[list[1].label],JSON.stringify(f.events))
    f.events.length=0
    await f.controller.run({exclude:[list[1]]},token())
    assert.deepEqual(f.events.filter(e=>e[0]==='passed').map(e=>e[1]),[list[0].label,list[2].label],JSON.stringify(f.events))
})
test('functiontests • value, type, shape, original line and isolation',async t=>{
    const f=setup(t,{'testSuite.m':suite(
        ['testFirst',"a=7; assertEqual(tc,a,7); % tc.verifyTrue(0)"],
        ['secondTest',"tc.assertTrue(exist('a','var')==0);","verifyEqual(tc, mean([1,3]), 3,'Expected, three');"],
        ['testShape','tc.verifyEqual([1,1],1);'],
        ['testType','verifyTrue(tc,1);'],
        ['testDiff','tc.verifyEqual([2,4],[2,5]);'],
        ['testLogic','verifyEqual(tc,true,1);'],
        ['testLogical','verifyEqual(tc,[1 2]>1,[false true]);'],
        ['testTolerance',"verifyEqual(tc,0.2,0.1,'AbsTol',1e-4);"]
    )})
    await f.controller.resolveHandler()
    await f.controller.run({},token())
    const failed=f.events.filter(e=>e[0]==='failed')
    assert.deepEqual(f.events.filter(e=>e[0]==='passed').map(e=>e[1]),['testSuite.m › testFirst','testSuite.m › testLogical'],JSON.stringify(f.events))
    assert.equal(failed.length,6,JSON.stringify(f.events))
    assert.equal(failed[0][3],8)
    assert.match(failed[0][2],/Expected, three/)
    assert.equal(failed[1][3],11)
})
test('functiontests • unsupported fixtures, control flow and signatures never pass',async t=>{
    const f=setup(t,{
        'testSuite.m':suite(['testEmpty','% verifyTrue(tc,true)'],['testReturn','return; verifyTrue(tc,true)'],
            ['testOther','verifyTrue(other,true)'],['testHook','tc.verifyThat(true,anything)'],
            ['testBranch','if false','tc.verifyTrue(false)','end'],['testUnsafe','assert=1; tc.verifyTrue(false)'],
            ['testTol',"verifyEqual(tc,3,4,'RelTol',0.1)"],['testNoChecks','x=1;']),
        'testFixture.m':suite(['setup','x=2;'],['testAccidental','verifyEqual(tc,2,2)']).replace('=testSuite','=testFixture')
    })
    await f.controller.resolveHandler()
    await f.controller.run({},token())
    assert.equal(f.items.size,9)
    assert.equal(f.events.filter(e=>e[0]==='errored').length,9,JSON.stringify(f.events))
    assert.equal(f.events.filter(e=>e[0]==='passed').length,0)
})
test('functiontests • implicit end, changed and dirty suites',async t=>{
    const f=setup(t,{'testSuite.m':'function tests=testSuite\ntests=functiontests(localfunctions);\nfunction myTest(tc)\nverifyTrue(tc,true)'})
    await f.controller.resolveHandler()
    assert.equal(f.items.size,1)
    assert.equal([...f.items.values()][0].label,'testSuite.m › myTest')
    f.host.workspace.textDocuments.push({uri:f.list[0],isDirty:true})
    await f.controller.run({},token())
    f.host.workspace.textDocuments.length=0
    fs.writeFileSync(f.list[0].fsPath,'assert(true);')
    await f.controller.run({},token())
    assert.equal(f.events.filter(e=>e[0]==='errored').length,2)
    assert.equal(f.events.filter(e=>e[0]==='passed').length,0)
})
test('functiontests • size, scalar bounds and bounded program discovery',async t=>{
    const f=setup(t,{
        'testSuite.m':suite(
            ['testBounds','x=[3 5];','tc.verifySize(x,[1 2]);','verifyGreaterThan(tc,min(x),0);',
                'tc.verifyLessThanOrEqual(max(x),5);','assertGreaterThanOrEqual(tc,min(x),3);','tc.assertLessThan(max(x),6);'],
            ['testBadSize','verifySize(tc,[1 2],[2 1]);'],
            ['testBadBound','verifyGreaterThan(tc,3,3);']),
        'testFlood.m':suite(['testHuge','a=0;'.repeat(1025),'verifyTrue(tc,true)']).replace('=testSuite','=testFlood')
    })
    await f.controller.resolveHandler()
    await f.controller.run({},token())
    assert.deepEqual(f.events.filter(e=>e[0]==='passed').map(e=>e[1]),['testSuite.m › testBounds'],JSON.stringify(f.events))
    assert.equal(f.events.filter(e=>e[0]==='failed').length,2)
    assert.equal(f.events.filter(e=>e[0]==='errored').length,1)
})
