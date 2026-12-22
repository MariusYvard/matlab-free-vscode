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
test('0.51 TestCase type and inequality checks report wrong types and identical arrays',async t=>{
    const name='testTypes051.m'
    const body=fs.readFileSync(path.resolve(__dirname,'../../examples/tests',name),'utf8')
    for(const broken of [false,true]){
        const f=setup(t,{[name]:broken?body.replace("'cell'","'double'").replace('[1 3 3]','[1 2 3]'):body})
        await f.controller.resolveHandler()
        assert.equal(f.items.size,2)
        await f.controller.run({},token())
        assert.equal(f.events.filter(x=>x[0]===(broken?'failed':'passed')).length,2,JSON.stringify(f.events))
    }
})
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
            ['testTol',"verifyEqual(tc,3,4,'RelTol',0.1)"],['testTolVector',"verifyEqual(tc,3,4,'RelTol',[0.1 0.1])"],['testNoChecks','x=1;']),
        'testFixture.m':suite(['setupOnce','x=2;'],['setupOnce','x=3;'],['testAccidental','verifyEqual(tc,2,2)']).replace('=testSuite','=testFixture')
    })
    await f.controller.resolveHandler()
    await f.controller.run({},token())
    assert.equal(f.items.size,10)
    assert.deepEqual(f.events.filter(e=>e[0]==='failed').map(e=>e[1]),['testSuite.m › testTol'])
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

test('Test Explorer • class methods and function fixtures run as individual tests',async t=>{
    const f=setup(t,Object.fromEntries(['testCalibration049.m','testFixtures049.m'].map(file=>[
        file,fs.readFileSync(path.resolve(__dirname,'../../examples/tests',file))
    ])))
    await f.controller.resolveHandler()
    const list=[...f.items.values()]
    assert.deepEqual(list.map(i=>i.label),[
        'testCalibration049.m › scalesSamples','testCalibration049.m › averagesSamples',
        'testFixtures049.m › testTotal','testFixtures049.m › testCenter'
    ])
    await f.controller.run({include:[list[1]]},token())
    assert.deepEqual(f.events.filter(e=>e[0]==='passed').map(e=>e[1]),[list[1].label],JSON.stringify(f.events))
    f.events.length=0
    await f.controller.run({},token())
    assert.equal(f.events.filter(e=>e[0]==='passed').length,4,JSON.stringify(f.events))
})
test('Test Explorer • setup, method and teardown state, isolation, two failures and navigation',async t=>{
    const src=[
        'classdef testScope < matlab.unittest.TestCase',
        'properties','Value','end',
        'methods (TestMethodSetup)','function before(self)','tmp=3; self.Value=tmp;','end','end',
        'methods (Test)',
        'function one(t)',"t.verifyTrue(exist('tmp','var')==0);",'t.Value=4;','t.verifyEqual(t.Value,5);','end',
        'function two(t)','t.verifyEqual(t.Value,3);','end',
        'function three(t)','t.Value=6; t.verifyEqual(t.Value,6);','end',
        'end',
        'methods (TestMethodTeardown)','function after(tc)',"tc.verifyEqual(tc.Value,3,'cleanup failure');",'end','end','end'
    ].join('\r\n')
    const f=setup(t,{'testScope.m':src})
    await f.controller.resolveHandler()
    await f.controller.run({},token())
    const failed=f.events.filter(e=>e[0]==='failed')
    assert.deepEqual(f.events.filter(e=>e[0]==='passed').map(e=>e[1]),['testScope.m › two'],JSON.stringify(f.events))
    assert.equal(failed.length,2)
    assert.equal(failed[0][3],13)
    assert.match(failed[0][2],/verifyEqual[\s\S]+Teardown.*cleanup failure/)
    assert.equal(failed[1][3],24)
    assert.match(failed[1][2],/Teardown.*cleanup failure/)
})
test('functiontests • failed setup prevents body and teardown still runs',async t=>{
    const f=setup(t,{'testSuite.m':suite(
        ['setup','tc.TestData.n=6;', "tc.assertEqual(tc.TestData.n,7,'prepare failed');"],
        ['testBlocked',"tc.assertTrue(false,'body ran');"],
        ['teardown',"tc.verifyEqual(tc.TestData.n,5,'cleanup ran');"]
    )})
    await f.controller.resolveHandler()
    await f.controller.run({},token())
    const failed=f.events.filter(e=>e[0]==='failed')
    assert.equal(failed.length,1,JSON.stringify(f.events))
    assert.equal(failed[0][3],5)
    assert.match(failed[0][2],/Setup.*prepare failed[\s\S]+Teardown.*cleanup ran/)
    assert.doesNotMatch(failed[0][2],/body ran/)
})
test('Test Explorer • malformed suites, unsupported fixtures and synthetic access cannot pass',async t=>{
    const variants=[
        'methods (TestClassSetup)\nfunction init(t)\nt.x=1;\nend\nfunction duplicate(t)\nt.x=2;\nend\nend',
        'methods (TestMethodSetup)\nfunction init(t)\nt.x=1;\nend\nfunction other(t)\nt.x=2;\nend\nend',
        'methods (TestMethodTeardown)\nfunction cleanup(t)\nclear all\nend\nend',
        'methods (Test)\nfunction testA(t)\nt.verifyTrue(true);\nend\nend'
    ]
    const files=Object.fromEntries(variants.map((s,i)=>['testX'+i+'.m',
        'classdef testX'+i+' < matlab.unittest.TestCase\nproperties\nx\nend\n'+s+
        '\nmethods (Test)\nfunction testA(t)\nt.verifyTrue(true);\nend\nend\nend']))
    files['testSuite.m']=suite(['testToken','mfvFixture0=4; tc.verifyTrue(true);'],
        ['testProperty','tc.Other=3; tc.verifyTrue(true);'])
    files['testContinue.m']=suite(['testA','tc.verifyTrue(true); ...','tc.verifyTrue(false);']).replace('=testSuite','=testContinue')
    const f=setup(t,files)
    await f.controller.resolveHandler()
    await f.controller.run({},token())
    assert.equal(f.events.filter(e=>e[0]==='errored').length,7,JSON.stringify(f.events))
    assert.ok(!f.events.some(e=>e[0]==='passed'))
})

test('Test Explorer • class and suite fixtures, numeric parameter selection, independent rerun',async t=>{
    const f=setup(t,Object.fromEntries(['testCoefficients050.m','testSuite050.m'].map(file=>[
        file,fs.readFileSync(path.resolve(__dirname,'../../examples/tests',file))
    ])))
    await f.controller.resolveHandler()
    const list=[...f.items.values()]
    assert.equal(list.length,5,JSON.stringify(list))
    assert.match(list[1].label,/scale \[gain=4 #2\]/)
    await f.controller.run({},token())
    assert.equal(f.events.filter(e=>e[0]==='passed').length,5,JSON.stringify(f.events))
    f.events.length=0
    await f.controller.run({include:[list[1]]},token())
    assert.deepEqual(f.events.filter(e=>e[0]==='passed').map(e=>e[1]),[list[1].label],JSON.stringify(f.events))
})
test('Test Explorer • shared failures are attributed to every selected case, with source line',async t=>{
    const f=setup(t,{'testSuite.m':suite(
        ['setupOnce','tc.TestData.n=6;', "tc.assertEqual(tc.TestData.n,7,'prepare failed');"],
        ['testBlocked',"tc.assertTrue(false,'body ran');"],
        ['testOther','tc.verifyTrue(true);'],
        ['teardownOnce',"tc.verifyEqual(tc.TestData.n,5,'cleanup ran');"]
    )})
    await f.controller.resolveHandler()
    await f.controller.run({},token())
    const failed=f.events.filter(e=>e[0]==='failed')
    assert.equal(failed.length,2,JSON.stringify(f.events))
    for(const result of failed){
        assert.equal(result[3],5)
        assert.match(result[2],/Suite setup.*prepare failed/)
        assert.doesNotMatch(result[2],/body ran/)
    }
    fs.writeFileSync(f.list[0].fsPath,fs.readFileSync(f.list[0].fsPath,'utf8').replace('n,7','n,6'))
    f.events.length=0
    await f.controller.run({},token())
    const cleanup=f.events.filter(e=>e[0]==='failed')
    assert.equal(cleanup.length,2,JSON.stringify(f.events))
    assert.match(cleanup[0][2],/body ran[\s\S]+Suite teardown.*cleanup ran/)
    assert.match(cleanup[1][2],/Suite teardown.*cleanup ran/)
    assert.equal(cleanup[1][3],14)
})
test('Test Explorer • rejects executable, oversized and unknown parameter lists',async t=>{
    const variants=['{1,sin(2)}','{'+Array(33).fill('1').join(',')+'}','{1,Inf}','{1}']
    const f=setup(t,Object.fromEntries(variants.map((values,i)=>['testX'+i+'.m',
        'classdef testX'+i+' < matlab.unittest.TestCase\nproperties(TestParameter)\nx='+values+
        '\nend\nmethods(Test)\nfunction check(tc,'+(i===3?'y':'x')+')\ntc.verifyTrue(true);\nend\nend\nend'])))
    await f.controller.resolveHandler()
    await f.controller.run({},token())
    assert.equal(f.events.filter(e=>e[0]==='errored').length,4,JSON.stringify(f.events))
})
test('Test Explorer • matching, wrong, absent and unsupported expected errors',async t=>{
    const f=setup(t,{'testSuite.m':suite(
        ['testExact',"tc.assertError(@() assert(false, 'A:B','condition'), 'A:B');","tc.verifyTrue(true);"],
        ['testWrong',"tc.verifyError(@() assert(false, 'A:BB','condition'), 'A:B');"],
        ['testMissing',"tc.verifyError(@() assert(true, 'A:B','condition'), 'A:B');"],
        ['testUnsupported',"tc.verifyError(@() other(2), 'A:B');"],
        ['testContinue',"tc.assertError(@() assert(false, 'A:B','condition'), 'A:B');","tc.verifyTrue(false,'continued');"]
    )})
    await f.controller.resolveHandler()
    await f.controller.run({},token())
    assert.equal(f.events.filter(e=>e[0]==='passed').length,1,JSON.stringify(f.events))
    const failures=f.events.filter(e=>e[0]==='failed')
    assert.equal(failures.length,3,JSON.stringify(f.events))
    assert.match(failures[0][2],/A:BB/)
    assert.match(failures[1][2],/Expected error not thrown/)
    assert.match(failures[2][2],/continued/)
    assert.equal(f.events.filter(e=>e[0]==='errored').length,1)
})

test('Test Explorer • exhaustive parameter pairs, rerun and relative tolerances',async t=>{
    const name='testTypes052.m'
    const body=fs.readFileSync(path.resolve(__dirname,'../../examples/tests',name),'utf8')
    const f=setup(t,{[name]:body})
    await f.controller.resolveHandler()
    const list=[...f.items.values()]
    assert.equal(list.length,5,JSON.stringify(list))
    assert.deepEqual(list.slice(0,4).map(x=>x.label),['gain=2 #1, offset=-1 #1','gain=2 #1, offset=1 #2',
        'gain=4 #2, offset=-1 #1','gain=4 #2, offset=1 #2'].map(p=>name+' › calibration ['+p+']'))
    await f.controller.run({},token())
    assert.equal(f.events.filter(e=>e[0]==='passed').length,5,JSON.stringify(f.events))
    f.events.length=0
    await f.controller.run({include:[list[2]]},token())
    assert.deepEqual(f.events.filter(e=>e[0]==='passed').map(e=>e[1]),[list[2].label],JSON.stringify(f.events))
})
test('Test Explorer • relative tolerance uses expected magnitude, zero and per-element OR',async t=>{
    const f=setup(t,{'testSuite.m':suite(
        ['testExact',"tc.assertEqual([0 -101],[0 -100],'RelTol',0.01);"],
        ['testUnion',"tc.verifyEqual([0.01 102],[0 100],'RelTol',0.025,'AbsTol',0.02);"],
        ['testZero',"tc.verifyEqual(0.1,0,'RelTol',2);"],
        ['testScale',"tc.verifyEqual(111,100,'RelTol',0.1);"],
        ['testShape',"tc.verifyEqual([1 1],1,'RelTol',1);"],
        ['testDuplicate',"tc.verifyEqual(1,1,'RelTol',0.1,'RelTol',0.2);"],
        ['testNegative',"tc.verifyEqual(1,1,'RelTol',-0.1);"]
    )})
    await f.controller.resolveHandler()
    await f.controller.run({},token())
    assert.equal(f.events.filter(e=>e[0]==='passed').length,2,JSON.stringify(f.events))
    assert.equal(f.events.filter(e=>e[0]==='failed').length,3,JSON.stringify(f.events))
    assert.equal(f.events.filter(e=>e[0]==='errored').length,2,JSON.stringify(f.events))
})
test('Test Explorer • duplicate, unknown and oversized parameter pairs are rejected at discovery',async t=>{
    const base=fs.readFileSync(path.resolve(__dirname,'../../examples/tests/testTypes052.m'),'utf8')
    for(const body of [base.replace('tc,gain,offset','tc,gain,gain'),base.replace('tc,gain,offset','tc,gain,unknown'),
        base.replace('{2,4}','{'+Array(16).fill(2).join(',')+'}').replace('{-1,1}','{'+Array(9).fill(1).join(',')+'}')]){
        const f=setup(t,{'testTypes052.m':body})
        await f.controller.resolveHandler()
        await f.controller.run({},token())
        assert.equal(f.events.filter(e=>e[0]==='errored').length,1,JSON.stringify(f.events))
        assert.ok(!f.events.some(e=>e[0]==='passed'))
    }
})

test('Test Explorer • distinguishes double-quoted string from char',async t=>{
    const f=setup(t,{'testSuite.m':suite(
        ['testExact',`tc.assertClass("rpm",'string');`,`tc.verifyClass('rpm','char');`],
        ['testWrong',`tc.verifyClass('rpm','string');`],
        ['testArray',`tc.verifyClass(["a","b"],'string');`]
    )})
    await f.controller.resolveHandler()
    await f.controller.run({},token())
    assert.deepEqual(f.events.filter(e=>e[0]==='passed').map(e=>e[1]),
        ['testSuite.m › testExact','testSuite.m › testArray'],JSON.stringify(f.events))
    assert.deepEqual(f.events.filter(e=>e[0]==='failed').map(e=>e[1]),['testSuite.m › testWrong'])
})

test('Test Explorer • distinguishes length from element count and rejects invalid expectations',async t=>{
    const name='testLength056.m'
    const body=fs.readFileSync(path.resolve(__dirname,'../../examples/tests',name),'utf8')
    for(const broken of [false,true]){
        const source=broken?body.replace('samples,3','samples,6').replace('[],0','[],[0 0]'):body
        const f=setup(t,{[name]:source})
        await f.controller.resolveHandler()
        await f.controller.run({},token())
        assert.deepEqual(f.events.filter(e=>e[0]===(broken?'failed':'passed')).map(e=>e[1]),
            [name+' › sampleWindow',name+' › noSamples'],JSON.stringify(f.events))
    }
})

test('Test Explorer • distinguishes missing labels and samples from valid measurements',async t=>{
    const name='testMissing054.m'
    const body=fs.readFileSync(path.resolve(__dirname,'../../examples/tests',name),'utf8')
    for(const broken of [false,true]){
        const source=broken?body.replace('[3 2 0]','[3 1 0]').replace('[1 -1 3]','[1 0 3]'):body
        const f=setup(t,{[name]:source})
        await f.controller.resolveHandler()
        assert.equal(f.items.size,2)
        await f.controller.run({},token())
        const result=broken?'failed':'passed'
        assert.deepEqual(f.events.filter(e=>e[0]===result).map(e=>e[1]),
            [name+' › sensorLabels',name+' › sensorReadings'],JSON.stringify(f.events))
    }
})
