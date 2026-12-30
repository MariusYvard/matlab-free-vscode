const test = require('node:test')
const assert = require('node:assert/strict')
const { buildSync } = require('esbuild')
const { readFileSync } = require('node:fs')
const path = require('node:path')

require('./format.cjs')(bundle)
require('./networks065.cjs')(bundle)
require('./process0661.cjs')(bundle)
require('./runtime067.cjs')(bundle)

test('0.61 • stable scope geometry at subnormal, small and extreme amplitudes',()=>{
    const {amplitudeAxis,timeAxis}=bundle('ScopeGeometry')
    for(const scale of [Number.MIN_VALUE,1e-310,1e-30,.01,1,1e300,Number.MAX_VALUE]){
        const {y,ticks}=amplitudeAxis(-scale,scale,true,10,200)
        assert.ok(y(scale)<110&&y(-scale)>110)
        assert.ok(Math.abs(y(0)-110)<1e-10)
        assert.ok(ticks.every(n=>Number.isFinite(n)&&Number.isFinite(y(n))))
        assert.ok(ticks.length&&new Set(ticks).size===ticks.length)
    }
    const {nearest,x}=timeAxis([0,.002,1,2],1,3,450)
    for(const i of [1,2,3])assert.equal(nearest(x(i)),i)
    assert.equal(nearest(-5),1)
    assert.equal(nearest(700),3)
    assert.equal(timeAxis([0],0,0,1).nearest(30),0)
})

test('0.61 • CSV streamed on demand, protected header, cancellation and no overwrite',async t=>{
    const fs=require('node:fs')
    const dir=fs.mkdtempSync(path.join(require('node:os').tmpdir(),'mfv-stream-'))
    t.after(()=>fs.rmSync(dir,{recursive:true,force:true}))
    const target=path.join(dir,'traces.csv')
    const messages=[],errors=[]
    let dispose,done=0
    const {measurementReceiver}=bundle('SaveMeasurements',{window:{
        showSaveDialog:async()=>({scheme:'file',path:target,fsPath:target}),
        showErrorMessage:m=>errors.push(m),showInformationMessage:()=>done++
    }})
    const receive=measurementReceiver({onDidDispose:f=>dispose=f,webview:{
        postMessage:async m=>{messages.push(m);return true}
    }})
    const {chunks}=bundle('Measurements')
    function* rows(){for(let i=0;i<20000;i++)yield [i,-i]}
    const data=[...chunks(['=1+2','T (°C)'],rows())]
    assert.ok(data.length>=3&&data[0].startsWith('"\'=1+2"'))
    await receive({action:'begin',id:1})
    await receive({action:'chunk',id:4,content:'"wrong"'})
    for(const content of data){
        assert.equal(fs.existsSync(target),false)
        await receive({action:'chunk',id:1,content})
    }
    await receive({action:'end',id:1})
    assert.equal(done,1)
    assert.equal(messages.length,data.length+2)
    assert.equal(messages.at(-1).done,true)
    await receive({action:'begin',id:2})
    await receive({action:'chunk',id:2,content:'"replacement"'})
    await receive({action:'end',id:2})
    assert.equal(errors.length,1)
    assert.equal(fs.readFileSync(target,'utf8'),'\ufeff'+data.join(''))
    await receive({action:'begin',id:3})
    dispose()
    for(let i=0;i<40&&fs.readdirSync(dir).length>1;i++)await new Promise(r=>setTimeout(r,10))
    assert.deepEqual(fs.readdirSync(dir),['traces.csv'])
})

test('0.61 • sparse products with several complex right-hand sides and cancellation',()=>{
    const {parseColumns,sparseBlock,denseProduct,productPreview}=bundle('MatSparseProduct')
    const A={shape:[3,2],csc:{real:[1,2,1],indices:[0,1,0],columns:[0,2,3]}}
    const result=sparseBlock(A,parseColumns('1 -1 | 0 0 | 1+i 2',2),'Y')
    assert.deepEqual([...result.csc.columns],[0,1,1,3])
    assert.deepEqual([...denseProduct(result).real],[0,2,0,0,0,0,3,2,0])
    assert.deepEqual([...denseProduct(result).imag],[0,0,0,0,0,0,1,2,0])
    assert.match(productPreview(result),/\(1,3\) = 3\+1i/)
    for(const bad of ['1|2','ones |','ones|ones()','ones|'+Array(16).fill('ones').join('|')])
        assert.throws(()=>parseColumns(bad,2))
})

test('0.60 • only a newly chosen local CSV receives a measurement export',async t=>{
    const fs=require('node:fs')
    const dir=fs.mkdtempSync(path.join(require('node:os').tmpdir(),'mfv-csv-'))
    t.after(()=>fs.rmSync(dir,{recursive:true}))
    const target=path.join(dir,'traces.csv')
    const valid={scheme:'file',path:target,fsPath:target}
    let selected,written=0
    const errors=[]
    const {saveMeasurements}=bundle('SaveMeasurements',{window:{
        showSaveDialog:async()=>selected,
        showErrorMessage:m=>errors.push(m),
        showInformationMessage:()=>written++
    }})
    const csv='"Temps (ms)","T (K)"\r\n100,293\r\n'
    await saveMeasurements(csv)
    assert.deepEqual(errors,[])
    for(const bad of [{authority:'share'},{scheme:'other'},{path:'out.m'}]){
        selected={...valid,...bad}
        await saveMeasurements(csv)
    }
    assert.equal(fs.existsSync(target),false)
    selected=valid
    await saveMeasurements(csv)
    await saveMeasurements('"replacement"')
    assert.equal(errors.length,4)
    assert.equal(written,1)
    assert.equal(fs.readFileSync(target,'utf8'),'\ufeff'+csv)
})

test('0.59 • replay only a closed final display and return a fresh report on every call',async t=>{
    const {closedDisplay}=bundle('Repeat')
    const vars=[{name:'a'},{name:'b'}]
    assert.ok(closedDisplay('a=1:4;b=a*2;disp(b(1));',vars))
    for(const src of ['a=1;disp(b)','a=a+1;disp(a)','a=1;disp(a+1)','a=1;disp(a);clear','a=rand(1);disp(a)'])
        assert.equal(closedDisplay(src,vars),false,src)
    assert.equal(closedDisplay('a=1;disp(a)',[...vars,{name:'disp'}]),false)
    const {RustSession}=bundle('RustSession')
    const s=new RustSession(true)
    t.after(()=>s.dispose())
    const run=source=>s.project(source,async()=>undefined,true)
    const text='a=reshape(1:16,4,4);b=a*a;disp(b(1,1))'
    const first=await run(text)
    assert.equal(first.text,'90\n')
    first.vars.length=0
    const again=await run(text)
    assert.equal(again.text,'90\n')
    assert.ok(again.vars.length>=2)
    assert.equal(s.literals?.eligible,true)
    again.vars[0].name='changed';again.plots.push({})
    const third=await run(text)
    assert.notEqual(third.vars[0].name,'changed')
    assert.equal(third.plots.length,0)
    await run('q=0;')
    for(let i=1;i<=5;i++)assert.equal(+(await run('q=q+1;disp(q)')).text,i)
    await run('b=0;')
    assert.equal((await run(text)).text,'90\n')
})

test('0.61 • short batches drain early and sustained output stays throttled',t=>{
    const log=[]
    const {RustTools}=bundle('RustTools',{window:{createOutputChannel:()=>({
        show(){},append:x=>log.push(x),dispose(){}
    })}})
    t.mock.timers.enable({apis:['setTimeout']})
    const tools=new RustTools()
    try{
        tools.write('a');tools.write('b')
        t.mock.timers.tick(7)
        assert.deepEqual(log,['a'])
        t.mock.timers.tick(1)
        tools.write('c')
        t.mock.timers.tick(8)
        assert.deepEqual(log,['a','b','c'])
        tools.write('d');tools.write('e')
        t.mock.timers.tick(23)
        assert.deepEqual(log,['a','b','c'])
        t.mock.timers.tick(1)
        assert.deepEqual(log,['a','b','c','de'])
        t.mock.timers.tick(24)
        tools.write('f')
        assert.deepEqual(log,['a','b','c','de','f'])
    }finally{tools.dispose()}
})

test('0.58 • output bursts keep order, errors flush and disposal is idempotent',async()=>{
    const log=[]
    let shown=0,closed=0
    const output={show:()=>shown++,append:x=>log.push(x),appendLine:x=>log.push(x+'\n'),dispose:()=>closed++}
    const {RustTools}=bundle('RustTools',{window:{createOutputChannel:()=>output}})
    const tools=new RustTools()
    try{
        tools.reveal(); tools.reveal()
        assert.equal(shown,1)
        tools.write('a');tools.write('b');tools.write('c')
        assert.deepEqual(log,['a'])
        tools.line('error')
        assert.deepEqual(log,['a','bc','error\n'])
        tools.write('d');tools.write('e')
        await new Promise(resolve=>setTimeout(resolve,45))
        assert.equal(log.join(''),'abcerror\nde')
        tools.write('f');tools.write('g')
        tools.dispose();tools.dispose()
        assert.equal(closed,1)
        assert.equal(log.join(''),'abcerror\ndefg')
    }finally{tools.dispose()}
})

test('0.55 • one routing policy covers all wire operations exactly once',()=>{
    const {mutations,standalone,readers,journalAction}=bundle('SessionPolicy')
    const registry=require('../../interop/operations.json')
    assert.deepEqual([...mutations,...standalone,...readers].sort(),Object.keys(registry).sort())
    assert.equal(journalAction('run',' clear; '),'clear')
    assert.equal(journalAction('projectSource',Buffer.from('clear')),'clear')
    assert.equal(journalAction('run','clear; n=1;'),'append')
    assert.equal(journalAction('restoreCheckpoint',Buffer.alloc(10)),'replace')
})

test('0.55 • mixed checkpoint preserves missing, empty, literal text and complex numbers',async t=>{
    const {RustSession}=bundle('RustSession')
    const a=new RustSession(true),b=new RustSession(true)
    t.after(()=>{a.dispose();b.dispose()})
    await a.call('run',`labels=["rpm",string(missing),"","<missing>"]; z=[1+2i 3]; unit='Hz';`)
    const bytes=await a.call('save','checkpoint-v2')
    assert.equal(Buffer.from(bytes).subarray(0,8).toString(),'MFVS0002')
    await assert.rejects(b.call('restoreCheckpoint',bytes.slice(0,-1)))
    await b.call('restoreCheckpoint',bytes)
    if(process.env.MFV_EXPECT==='native')assert.equal((await b.runtime()).engine,'native')
    await assert.rejects(b.call('restoreCheckpoint',bytes),/MFV_NOT_EMPTY/)
    const check=async()=>{
        await b.call('run',`m=ismissing(labels)+0; counts=strlength(fillmissing(labels,'constant',"Hz")); v=[length(unit) imag(z(1))];`)
        for(const [name,values] of Object.entries({m:[0,1,0,0],counts:[3,2,0,9],v:[2,2]}))
            assert.deepEqual(Array.from((await b.getMatrix(name)).real),values)
    }
    await check()
    const pending=b.call('run','z=0;')
    await Promise.resolve()
    assert.equal(b.interrupt(),true)
    await assert.rejects(pending,/Interrupted/)
    await check()
})

test('0.51 sensor records, cell labels and extraction in packaged engines',async t=>{
    const s=new (bundle('RustSession').RustSession)()
    t.after(()=>s.dispose())
    await s.call('run',readFileSync(path.join(__dirname,'../../test/parity/scripts051.m'),'utf8'))
    for(const [name,values] of Object.entries({fields051:[7,3,0],prefix051:[4,5],suffix051:[2,3],types051:[1,0,3]})){
        assert.deepEqual(Array.from((await s.getMatrix(name)).real),values)
    }
})

test('0.54 stopping a pending dependency does not discard the worker or commit late data',async t=>{
    const s=new (bundle('RustSession').RustSession)(true)
    t.after(()=>s.dispose())
    await s.call('run','A=[40 2];')
    let notify,finish
    const started=new Promise(resolve=>{notify=resolve})
    const pending=s.project('A=latefile054(5);',()=>new Promise(resolve=>{finish=resolve;notify()}))
    await started
    const original=s.worker
    assert.ok(original)
    assert.equal(s.interrupt(),true)
    await assert.rejects(pending,/Interrupted/)
    finish('function y=latefile054(x)\ny=0;\nend')
    assert.equal((await s.call('run','disp(sum(A))')).text.trim(),'42')
    assert.equal(s.worker,original)
    assert.equal(s.interrupt(),false)
})

test('0.53 numeric snapshots validate before replacing an empty workspace',async t=>{
    const {RustSession}=bundle('RustSession')
    const a=new RustSession(true),b=new RustSession(true)
    t.after(()=>{a.dispose();b.dispose()})
    await a.call('run','x=7;')
    const scalar=await a.call('save','checkpoint-v1')
    assert.ok(scalar.length>=128)
    await b.call('restoreCheckpoint',scalar)
    assert.equal((await b.call('run','disp(x)')).text.trim(),'7')
    await a.call('run','A=[1+2i 3;4 5];')
    const bytes=await a.call('save','checkpoint-v1')
    await assert.rejects(b.call('restoreCheckpoint',bytes),/MFV_NOT_EMPTY/)
    assert.equal((await b.call('run','disp(x)')).text.trim(),'7')
    await b.call('run','clear')
    await assert.rejects(b.call('restoreCheckpoint',bytes.slice(0,-12)))
    await b.call('restoreCheckpoint',bytes)
    assert.equal((await b.call('run','disp(x+imag(A(1)))')).text.trim(),'9')
})

test('0.52 • bounded numeric snapshots survive interruption past 512 writes',async t=>{
    const s=new (bundle('RustSession').RustSession)(true)
    t.after(()=>s.dispose())
    await s.call('run','A=[1+2i 3;4 5]; keep=A;')
    for(let i=1;i<=515;i++)await s.call('run','n='+i+';')
    assert.equal(s.journal.entries[0].operation,'load')
    assert.ok(s.journal.entries.length<128)
    const p=s.call('run','n=0;')
    await Promise.resolve()
    assert.equal(s.interrupt(),true)
    await assert.rejects(p,/Interrupted/)
    assert.equal((await s.call('run','disp(n+imag(keep(1)))')).text.trim(),'517')
    await s.call('run',"label='abc';")
    assert.deepEqual(Array.from(await s.call('save','checkpoint-v1')),[0])
})

test('0.51 interrupt excludes the in-flight write and replays committed inputs only',async t=>{
    const {RustSession}=bundle('RustSession')
    const s=new RustSession(true)
    t.after(()=>s.dispose())
    assert.equal(s.interrupt(),false)
    await s.call('run','saved=42;')
    await s.project('A=[1 2;3 4];',async()=>undefined,true)
    await s.setMatrix('B',1,2,new Float64Array([7,9]))
    await assert.rejects(s.call('run','saved=999;noSuchVariable051;'))
    for(let i=0;i<2;i++){
        const pending=s.call('run','saved=0;A=zeros(32);')
        await Promise.resolve()
        assert.equal(s.interrupt(),true)
        await assert.rejects(pending,/Interrupted/)
        assert.deepEqual(Array.from((await s.getMatrix('A')).real),[1,3,2,4])
        assert.equal((await s.call('run','disp(saved+B(2))')).text.trim(),'51')
    }
})

test('0.50 • MATLAB label script and three changed bands on the packaged engine',async t=>{
    const s=new (bundle('RustSession').RustSession)()
    t.after(()=>s.dispose())
    const script=name=>readFileSync(path.join(__dirname,'../../test',name),'utf8')
    await s.call('run',script('parity/scripts050.m'))
    for(const [name,values] of Object.entries({split050:[1,0,4,0],label050:[1],join050:[1],values050:[1.25,-3,200],cell050:[7]})){
        assert.deepEqual(Array.from((await s.getMatrix(name)).real),values)
    }
    const source=script('perf/bands.m')
    for(const pass of [1,2,3]){
        await s.call('run','pass='+pass+';\n'+source)
        const result=(await s.getMatrix('answer')).real
        for(const [i,k,v] of [[2,40,pass/36],[71,19,-pass],[117,0,pass/7],[24,-1,0]]){
            let expected=0
            for(let j=0;j<128;j++)expected+=(j===k?v:Math.sin(i+128*j+1))*Math.cos(j+1)
            assert.ok(Math.abs(result[i]-expected)<1e-10)
        }
    }
})

test('0.45 repeatable matrix assignments survive reads but never mask a write',async t=>{
    const s=new (bundle('RustSession').RustSession)()
    t.after(()=>s.dispose())
    const run=source=>s.project(source,async()=>undefined)
    await run('clear')
    const worker=s.worker, post=worker.postMessage.bind(worker)
    let packets=0
    worker.postMessage=(...args)=>{packets++;return post(...args)}
    const code='k=1:256;\nM=reshape(cos(k.*k),16,16);\ns=svd(M);'
    const reply=await run(code)
    reply.vars.length=0
    const original=await s.call('save')
    const spectrum=(await s.getMatrix('s')).real
    spectrum.fill(0)
    const count=packets
    assert.equal((await run(code)).vars.length,3)
    assert.equal(packets,count)
    assert.ok((await s.getMatrix('s')).real[0]>0)
    await s.setMatrix('M',1,1,Float64Array.of(0))
    await run(code)
    assert.deepEqual(await s.call('save'),original)
    await s.sequence(['s=1;','s=s+3;'])
    await run(code)
    assert.deepEqual(await s.call('save'),original)
    await run('clear')
    await run(code)
    assert.deepEqual(await s.call('save'),original)
    await s.call('run','M=0;')
    await run(code)
    assert.deepEqual(await s.call('save'),original)
})

test('0.45 rejecting an update once never suppresses future executions',async t=>{
    const s=new (bundle('RustSession').RustSession)()
    t.after(()=>s.dispose())
    const run=source=>s.call('run',source)
    const code='A(2)=A(2)+1;'
    await run('A=ones(2,2);')
    for(let i=0;i<8;i++)await run(code)
    assert.equal(s.excluded,code)
    assert.equal(s.literals,undefined)
    assert.equal((await s.getMatrix('A')).real[1],9)
    await run('clear')
    assert.equal(s.excluded,undefined)
})

test('0.45 read-before-write, shadowing, indexing and project dependencies execute every time',async t=>{
    const s=new (bundle('RustSession').RustSession)()
    t.after(()=>s.dispose())
    const run=source=>s.call('run',source)
    await run('x=1:4;')
    for(const src of ['y=x; x=y+1;', 'x(1)=x(1)+1;', 'x=x+1; % suite']){
        await run(src)
        const x=(await s.getMatrix('x')).real[0]
        await run(src)
        assert.equal((await s.getMatrix('x')).real[0],x+1)
    }
    await run('sin=1:4;')
    const src='v=sin(1); sin=sin+1;'
    await run(src)
    await run(src)
    assert.equal((await s.getMatrix('v')).real[0],2)
    for(const n of [2,3]){
        await s.project('q=scale(2);',async()=> 'function y=scale(x)\ny=x*'+n+';\nend')
        assert.equal((await s.getMatrix('q')).real[0],2*n)
    }
})

test('0.44 scalar instance reuse and a single worker request for the first matrix',async t=>{
    for(const automatic of [false,true]){
        const {RustSession}=bundle('RustSession')
        RustSession.preferWasm=()=>!automatic
        RustSession.automatic=()=>automatic
        const s=new RustSession()
        t.after(()=>s.dispose())
        const run=source=>s.call('run',source)
        await run('clear')
        const worker=s.worker,post=worker.postMessage.bind(worker)
        let packets=0
        worker.postMessage=(...args)=>{packets++;return post(...args)}
        await run('x=4; y=3;')
        const lane=s.local
        assert.ok(lane)
        assert.equal((await run('v=x+(1:4);disp(sum(v)+y)')).text,'29\n')
        assert.equal(packets,1)
        await run('clear')
        const result=await run('x=7;')
        assert.equal(s.local,lane)
        assert.deepEqual(result.vars.map(v=>v.name),['x'])
        const save=s.local.save.bind(s.local)
        s.local.save=()=>Uint8Array.of(1,2,3)
        await assert.rejects(run('v=x+(1:4);'))
        assert.equal(s.local,lane)
        s.local.save=save
        assert.equal((await run('disp(x)')).text,'7\n')
        await s.setMatrix('v',2,1,new Float64Array([2,4]))
        assert.equal((await run('disp(x+sum(v))')).text,'13\n')
        await run('clear')
        await run('a=42;')
        await run('clear')
        assert.deepEqual((await run('q=1;')).vars.map(v=>v.name),['q'])
    }
})

test('0.43 scalar execution admits only bounded expressions over known names',()=>{
    const {acceptsScalars}=bundle('ScalarSession')
    assert.ok(acceptsScalars('a=3; b=a^2+2*a; disp(b)'))
    assert.ok(acceptsScalars('a=a+1;',new Set(['a'])))
    for(const source of ['a=a+1;', 'if=1;', 'a=1:1e9;', 'A=ones(10);', 'b=x(0);',
        'x=1;\nclear','a=1; disp(a(1))','x=rand;', 'a=1;'.repeat(7), 'x=1; % note',
        'x=1; x=1...','x='+ '1'.repeat(200), 'x=1; while 1; end', 'x=[1 2];'])
        assert.equal(acceptsScalars(source),false,source)
    assert.equal(acceptsScalars('z=1;',new Set(Array.from({length:16},(_,i)=>'x'+i))),false)
})

test('0.43 scalar handoff preserves committed variables, isolation and rollback',async t=>{
    const {RustSession}=bundle('RustSession')
    RustSession.preferWasm=()=>true
    const s=new RustSession(), u=new RustSession()
    t.after(()=>{s.dispose();u.dispose()})
    const run=code=>s.project(code,async()=>undefined)
    const replies=await Promise.all([run('a=3;'),run('a=a+2; b=a/4; disp(b)')])
    assert.equal(replies[1].text,'1.25\n')
    assert.match((await s.runtime()).reason,/scalaires/)
    assert.equal((await s.getMatrix('b')).real[0],1.25)
    const saved=await s.call('save')
    await assert.rejects(run('a=20; c=a(0);'),/Ligne 1/)
    assert.deepEqual(await s.call('save'),saved)
    assert.doesNotMatch((await s.runtime()).reason,/scalaires/)
    assert.equal((await run('disp(a+b)')).text,'6.25\n')
    await u.call('load',saved)
    assert.equal((await u.call('run','disp(a)')).text,'5\n')
    await run('clear')
    await run('x=2;')
    assert.equal((await s.sequence(['x=x+2;','disp(x)'])).steps[1].text,'4\n')
    await run('clear;')
    await run('x=5;')
    await run('clear')
    await assert.rejects(run('disp(x)'))
})

test('0.43 fixed spectrum pipeline invalidates a single changed coefficient',async t=>{
    const s=new (bundle('RustSession').RustSession)()
    t.after(()=>s.dispose())
    const run=code=>s.call('run',code)
    await run('x=1:1024; y=x;')
    const code='A=reshape(sin(x.*y),32,32); s=svd(A);'
    for(let i=0;i<4;i++)await run(code)
    const old=(await s.getMatrix('s')).real
    await run('y(411)=0;'+code)
    assert.notDeepEqual((await s.getMatrix('s')).real,old)
    assert.equal((await s.getMatrix('A')).real[410],0)
    await run('y=x;'+code)
    assert.deepEqual((await s.getMatrix('s')).real,old)
})

test('0.42 sequence wire matches binary frames at UTF-8 boundaries and survives rollback',async t=>{
    const {sequenceSource,sequenceFrame}=bundle('Core')
    for (const n of [0,1,63,64,126,127,128,4096]){
        for(const text of ['x','λ','🚀']){
            const scripts=['','a=1;',text.repeat(n),'% \0\na=a+1;']
            const wire=sequenceSource(scripts)
            assert.equal(typeof wire,Buffer.byteLength(scripts[2])<128?'string':'object')
            assert.deepEqual(Buffer.from(wire),Buffer.from(sequenceFrame(scripts)))
        }
    }
    const s=new (bundle('RustSession').RustSession)()
    t.after(()=>s.dispose())
    const init=await s.sequence(['a=1;',"disp('résultat 🚀')",'a=a+2; disp(a)'])
    assert.deepEqual(init.steps.map(v=>v.text),['','résultat 🚀\n','3\n'])
    await assert.rejects(s.sequence(['a=98;','bad_name;']),/Script 2/)
    const large=await s.sequence(['% '+'x'.repeat(130)+'\nplot(1:15000);','disp(a)'])
    assert.equal(large.steps[0].plots[0].y.length,15000)
    assert.equal(large.steps[1].text,'3\n')
    const values=await Promise.all(Array.from({length:12},(_,i)=>s.sequence(['a=a+'+i+';','disp(a)'])))
    assert.equal(values.at(-1).steps[1].text,'69\n')
})

test('0.42 dense scatter and curve limit is distinct from shape errors',async t=>{
    const s=new (bundle('RustSession').RustSession)()
    t.after(()=>s.dispose())
    for(const kind of ['scatter3','plot3']){
        const run=n=>s.call('run','t=1:'+n+'; '+kind+'(t,t,t);')
        const chart=(await run(32768)).plots[0]
        assert.equal(chart.z.length,32768)
        assert.equal(chart.x[32767],32768)
        await assert.rejects(run(32769),/32 768/)
        assert.equal((await s.call('run','disp(length(t))')).text,'32768\n')
        await assert.rejects(s.call('run',kind+'(1:2,1:3,1:2)'),/longueur/)
    }
    for(const kind of ['mesh','surf']){
        const chart=(await s.call('run',kind+'(reshape(1:32768,128,256));')).plots[0]
        assert.deepEqual([chart.rows,chart.cols,chart.z[32767]],[128,256,32768])
        await assert.rejects(s.call('run',kind+'(ones(129,256))'),/32 768/)
    }
    await assert.rejects(s.call('run','imagesc(ones(101,100))'),/10 000/)
})

test('0.41 closed arithmetic, UTF-8 input, grid reuse and rollback',async t=>{
    const s=new (bundle('RustSession').RustSession)(true)
    t.after(()=>s.dispose())
    const run=code=>s.project(code,async()=>undefined,true)
    const src='x=(2+4)/3; y=2^(-1);'
    const first=await run(src)
    first.vars.length=0
    assert.equal((await run(src)).vars.length,2)
    await run('x=x+1;')
    await run('x=x+1;')
    assert.equal((await run('disp(x)')).text,'4\n')
    await run(src)
    assert.equal((await run('disp(x+y)')).text,'2.5\n')
    const utf="disp('café — λ 🚀')"
    assert.equal((await run(utf)).text,'café — λ 🚀\n')
    for(let i=0;i<4;i++)await run('v=1:512; w=sin(v); v(1)=9;')
    await assert.rejects(run('v=1:512; bad=0:0:1;'))
    assert.equal((await run('disp(v(1))')).text,'9\n')
    await run('v=1:512;')
    assert.deepEqual(Array.from((await s.getMatrix('v')).real),Array.from({length:512},(_,i)=>i+1))
})

test('0.39 short source preserves FIFO, invalidation and isolation across repeated settings',async t=>{
    const s=new (bundle('RustSession').RustSession)(true)
    t.after(()=>s.dispose())
    const run=code=>s.project(code,async()=>undefined,true)
    const init='a = -3; b = 4.5e+1;'
    const first=await run(init)
    first.vars[0].name='changed'
    assert.deepEqual((await run(init)).vars.map(v=>v.name),['a','b'])
    const replies=await Promise.all([run('a=a+1;'),run('a=a+1;'),run('disp(a)'),run(init),run('disp(a+b)')])
    assert.equal(replies[2].text,'-1\n')
    assert.equal(replies[4].text,'42\n')
    await run(init)
    await s.setMatrix('a',1,1,new Float64Array([99]))
    await run(init)
    assert.equal((await s.getMatrix('a')).real[0],-3)
    await assert.rejects(run('a=42; unbound(1)'))
    assert.equal((await run('disp(a)')).text,'-3\n')
    await run(init)
    await run('clear')
    await run(init)
    assert.equal((await run('disp(b)')).text,'45\n')
})

test('0.39 projected solid paths preserve peaks, reversals and endpoints',()=>{
    const {chordEnd}=bundle('Projection')
    const line=Array.from({length:17},(_,x)=>({x,y:2*x}))
    assert.equal(chordEnd(line,0,.18),16)
    line[7].y+=5
    assert.ok(chordEnd(line,0,.18)<=7)
    assert.equal(chordEnd([{x:0,y:0},{x:2,y:0},{x:1,y:0}],0,.18),1)
    assert.equal(chordEnd([{x:0,y:0},{x:1,y:0},{x:0,y:0}],0,.18),1)
})

test('0.36 figures cross the worker as doubles, isolated from the command response',async t=>{
    const {RustSession}=bundle('RustSession')
    const {readFigures,unpackPlots,packPlots}=bundle('PlotFrame')
    const s=new RustSession()
    t.after(()=>s.dispose())
    const src='x=1:512; y=sin(x); plot(x,y); plot3(x,y,x);'
    const plain=await s.call('projectSource',src)
    const bytes=await s.project(src,async()=>undefined,true)
    assert.equal(Buffer.from(bytes).toString('ascii',0,4),'MFP1')
    const {report,packet}=readFigures(bytes)
    assert.deepEqual(report,plain)
    assert.equal(packet.values.byteLength,512*5*8)
    const typed=unpackPlots(packet)
    assert.equal(typed[0].x.buffer,typed[1].z.buffer)
    assert.deepEqual(unpackPlots(packPlots(plain.plots),true),plain.plots)
    report.plots[0].x[0]=42
    assert.equal(typed[0].x[0],1)
    assert.equal((await s.getMatrix('x')).real[0],1)
    assert.throws(()=>readFigures(bytes.slice(0,7)),/En-tête/)
    assert.throws(()=>unpackPlots({...packet,values:packet.values.slice(8)}),/Longueur/)
    assert.throws(()=>unpackPlots({...packet,spec:[]}),/excédentaires/)
    const multi=await s.project('q=quadruple(3); plot([1 2],[q 3]);',async name=>name==='quadruple'?'function y=quadruple(x)\ny=4*x;\nend':undefined,true)
    assert.equal(readFigures(multi).report.plots[0].y[0],12)
    await assert.rejects(s.project('q=99; noSuchFunc(0);',async()=>undefined,true))
    assert.equal((await s.call('run','disp(q)')).text,'12\n')
})

test('0.38 function files with implicit end and scalar diagnostics survive worker replay',async t=>{
    const s=new (bundle('RustSession').RustSession)()
    t.after(()=>s.dispose())
    const files={
        sensor:"function y=sensor(v)\ny=vecnorm(v); assert(min(y)>eps,'sample:zero','Null reading');",
        finalValue:"function y=finalValue(x)\nif numel(x)>1\ny=x(end);\nelse\ny=x;\nend"
    }
    const run=code=>s.project(code,async name=>files[name],true)
    const r=await run('a=finalValue(sensor([3 5;4 12]));disp(a)')
    assert.equal(r.text,'13\n')
    await assert.rejects(run('a=0; sensor([0;0]);'),/sample:zero/)
    assert.equal((await run('disp(a)')).text,'13\n')
})

test('0.38 split WASM figures retain doubles, mixed subplots and private session data',async t=>{
    const {RustSession}=bundle('RustSession')
    RustSession.preferWasm=()=>true
    const s=new RustSession(true)
    const {readFigures,isFigureFrame,unpackPlots}=bundle('PlotFrame')
    t.after(()=>s.dispose())
    const run=code=>s.project(code,async()=>undefined,true)
    const script="disp('private-message'); x=1:1024; subplot(1,2,1); plot(x,x); subplot(1,2,1); plot3(x,-x,x/2,'r--'); title('Spirale'); subplot(1,2,2); errorbar([3 5],[1 2]);"
    const frame=await run(script)
    assert.ok(isFigureFrame(frame))
    assert.ok(frame.values instanceof ArrayBuffer)
    const {report,packet}=readFigures(frame)
    assert.equal(packet.values,frame.values)
    assert.equal(packet.values.byteLength,(3*1024+8)*8)
    assert.equal(Buffer.from(packet.values).includes('private-message'),false)
    assert.ok(report.text.includes('private-message'))
    assert.deepEqual(report,await s.call('projectSource',script))
    const stable=Buffer.from(new Uint8Array(packet.values))
    const multi=await s.project('q=quadruple(3); scatter3([1 2],[q 3],[4 5]);',async name=>name==='quadruple'?'function y=quadruple(x)\ny=4*x;\nend':undefined,true)
    assert.equal(readFigures(multi).report.plots[0].y[0],12)
    await assert.rejects(run('q=0; plot3(x,x,[1 2]);'))
    assert.equal((await run('disp(q)')).text,'12\n')
    assert.deepEqual(Buffer.from(packet.values),stable)
    assert.throws(()=>readFigures({...frame,values:new ArrayBuffer(7)}))
    assert.throws(()=>unpackPlots({...packet,values:packet.values.slice(8)}))
})

test('0.37 compact replies keep isolated, ordered workspace snapshots and errors',async t=>{
    const {RustSession}=bundle('RustSession')
    const s=new RustSession()
    t.after(()=>s.dispose())
    await s.call('run','x=0;')
    const values=await Promise.all(Array.from({length:32},()=>s.call('run','x=x+1; disp(x)')))
    assert.deepEqual(values.map(r=>Number(r.text)),Array.from({length:32},(_,i)=>i+1))
    values[0].vars[0].name='changed'
    assert.equal(values[31].vars[0].name,'x')
    await assert.rejects(s.call('run','x=1234; missing037;'))
    const report=await s.project("disp('Été à 25 °C'); disp(x)",async()=>undefined,true)
    assert.equal(report.text,"Été à 25 °C\n32\n")
    assert.equal(report.vars[0].name,'x')
    await s.call('run','clear')
    const next=await s.project('q=2; disp(q)',async()=>undefined)
    assert.deepEqual(next.vars.map(v=>v.name),['q'])
    s.dispose()
    await assert.rejects(s.call('run','x=1;'),/fermée/)
})

test('0.37 JSON forwarding requires a script response and leaves binary payloads alone',()=>{
    const {scriptText}=bundle('Core')
    const reply=Buffer.from('{"text":"résultat","plots":[],"vars":[]}')
    assert.ok(scriptText('projectSource',reply))
    assert.ok(!scriptText('save',reply))
    assert.ok(!scriptText('run',Buffer.from('{"missing":"f","error":"absent"}')))
    assert.ok(!scriptText('chartSource',Buffer.from('MFP1')))
    assert.ok(!scriptText('run',Buffer.concat([reply,Buffer.alloc(65536)])))
})

function bundle(file,host) {
    const { outputFiles } = buildSync({
        entryPoints: ['src/' + file + '.ts'], platform: 'node', bundle: true, write: false, external:['vscode']
    })
    const mod = {}
    new Function('module','require','__dirname',outputFiles[0].text)(mod,k=>k==='vscode'?host:require(k),path.resolve('out'))
    return mod.exports
}

test('toolbox activation, explicit consent, dependencies and independent API sessions', async t=>{
    const fs=require('node:fs')
    const dir=fs.mkdtempSync(path.join(require('node:os').tmpdir(),'mfv-pack-'))
    t.after(()=>fs.rmSync(dir,{recursive:true}))
    fs.writeFileSync(path.join(dir,'triple.m'),'function y=triple(x)\ny=plusone(x)*3;\nend')
    fs.writeFileSync(path.join(dir,'plusone.m'),'function y=plusone(x)\ny=x+1;\nend')
    fs.writeFileSync(path.join(dir,'startup.m'),'function y=startup(x)\ny=1;\nend')
    fs.copyFileSync('../examples/melangeur.mdl',path.join(dir,'library.mdl'))
    for(const name of ['assembly.mdl','Regulateur.mdl'])fs.copyFileSync('../examples/'+name,path.join(dir,name))
    const host={workspace:{isTrusted:false},window:{showOpenDialog:async()=>[{scheme:'file',fsPath:dir}],
        showInformationMessage:async()=>undefined,showQuickPick:async list=>list.find(x=>x.path==='library.mdl'||x.block?.child)}}
    const lib=bundle('Addons',host)
    await assert.rejects(lib.activatePackage(true),/confiance/)
    host.workspace.isTrusted=true
    await lib.activatePackage(true)
    assert.equal(lib.lookup('triple'),undefined)
    host.window.showInformationMessage=async()=>'Activer'
    await lib.activatePackage(true)
    assert.deepEqual(lib.toolboxNames().sort(),['plusone','triple'])
    const s=new (bundle('RustSession').RustSession)()
    t.after(()=>s.dispose())
    assert.match((await s.project('answer=triple(2)',lib.lookup)).text,/answer =\n9/)
    const model=await s.diagram(lib.libraryModel('assembly',''),async name=>lib.libraryModel(name,'assembly.mdl'))
    assert.equal(model.missingModels.length,0)
    const block=await lib.chooseBlock(s)
    assert.equal(block.kind,'SubSystem')
    assert.ok(block.child.blocks.length)
    const api=lib.extensionApi()
    assert.ok((await api.readDiagram((await lib.browse()).data)).systems.length>1)
    await assert.rejects(api.evaluate('triple(1)'))
    lib.unload()
    assert.equal(lib.lookup('triple'),undefined)
})

test('portable MEX, active Simscape component and App Designer calculation', async t=>{
    const host={workspace:{isTrusted:true},window:{
        showOpenDialog:async()=>[{scheme:'file',fsPath:path.resolve('../examples/extensions')}],
        showInformationMessage:async()=>'Activer'
    }}
    const lib=bundle('Addons',host)
    const report=await lib.activatePackage(true)
    assert.equal(report.components.length,5)
    assert.deepEqual(report.names.sort(),['hypot2','quadratic'])
    const s=new (bundle('RustSession').RustSession)()
    t.after(()=>s.dispose())
    assert.equal((await s.project('disp(hypot2(3,4))',lib.lookup)).text,'5\n')
    assert.equal((await lib.extensionApi().evaluateMex(readFileSync('../examples/extensions/quadratic.c','utf8'),'disp(gateway(3))')).text,'16\n')
    const {systems}=await s.call('diagram',readFileSync('../examples/extensions/isolant.mdl'))
    const simulate=()=>s.call('simulate',JSON.stringify([systems[0],4,.01,1]))
    await assert.rejects(simulate())
    lib.bindComponents(systems)
    const {traces}=await simulate()
    assert.ok(Math.abs(traces[0].values[400]-(290+20/Math.E))<.02)
    const {readApp,runAction,appPage}=bundle('AppDesigner')
    const app=readApp(readFileSync('../examples/Amplifier.m','utf8'))
    assert.match(appPage(app),/Calculer/)
    const values={Input:4,Gain:3,Result:0}
    assert.match(await runAction(app,'Calculate',values,s),/data-spectrum/)
    assert.equal(app.fields.get('Result').value,12)
    await assert.rejects(runAction(app,'Calculate',{...values,Gain:11},s),/limites/)
    app.handlers.set('CalculatePushed',["system('bad')"])
    await assert.rejects(runAction(app,'Calculate',values,s),/non prise/)
    assert.equal(app.fields.get('Result').value,12)
})

test('worker: selection, plot, MAT import/export, error recovery', async t => {
    const { RustSession } = bundle('RustSession')
    const s = new RustSession()
    t.after(() => s.dispose())
    const { text, plots } = await s.call('run',readFileSync('../examples/signal.m'))
    assert.match(text,/residu =\n0/)
    assert.equal(plots[0].x.length,201)
    const bytes = await s.call('save')
    assert.ok(bytes instanceof Uint8Array)
    const [, empty] = await Promise.all([s.call('run','clear'),s.call('inspect',bytes)])
    assert.equal(empty.vars.length,0)
    await s.call('load',bytes)
    await assert.rejects(s.call('run','x=2; x(0)'),/Ligne 1/)
    await assert.rejects(s.call('extract',bytes),/MLX/)
    assert.equal((await s.call('run','disp(x)')).text,'2\n3\n')
})

test('project: sibling function, isolation, MAT types and complex FFT', async t => {
    const { RustSession } = bundle('RustSession')
    const s = new RustSession()
    t.after(() => s.dispose())
    const run = await s.project(readFileSync('../examples/measure.m','utf8'), async name => {
        assert.equal(name,'bandPower')
        return readFileSync('../examples/bandPower.m','utf8')
    })
    assert.match(run.text,/^2\n/)
    assert.equal(run.vars.find(v=>v.name==='record').class,'struct')
    assert.equal(run.vars.find(v=>v.name==='spectrum').class,'complex double')
    assert.ok(!run.vars.some(v=>v.name==='signal'))
    const saved = await s.call('save')
    await s.call('run','clear')
    await s.call('load',saved)
    assert.equal((await s.call('run','disp(-imag(record.channels{2}(2)))')).text,'2\n')
    await assert.rejects(s.project('energy=9; x=missing(3);',async ()=>'energy=4;'),/fonction attendu/)
    assert.equal((await s.call('run','disp(energy)')).text,'2\n')
    const local = await s.call('run',readFileSync('../examples/spectrum.m','utf8'))
    assert.match(local.text,/peak =\n5\n/)
    assert.ok(Math.abs(local.plots[0].y[5]-1)<1e-12)
})

test('filter: persistent closures, logical arrays and MAT flags', async t => {
    const { RustSession } = bundle('RustSession')
    const s = new RustSession()
    t.after(() => s.dispose())
    const run = await s.call('run', readFileSync('../examples/filter.m','utf8'))
    assert.match(run.text, /power =\n100\n/)
    assert.equal(run.vars.find(v=>v.name==='valid').class,'logical')
    const data = await s.call('save')
    await s.call('load',data)
    assert.equal((await s.call('run','disp(samples(valid))')).text, '3\t4\n')
    await s.call('run','a=2; f=@(x) a*x; a=3;')
    assert.equal((await s.call('run','disp(f(4))')).text, '8\n')
    await assert.rejects(s.call('save'), /clear/)
})

test('scientific workflow in WebAssembly and SVG rendering', async t => {
    const { RustSession } = bundle('RustSession')
    const { charts } = bundle('Charts')
    const s = new RustSession()
    t.after(() => s.dispose())
    const run = await s.call('run', readFileSync('../examples/science.m','utf8'))
    assert.deepEqual(run.plots.map(p=>p.kind),['plot','scatter','surf','mesh'])
    assert.ok(Math.abs(run.plots[0].y.at(-1)-Math.exp(-4))<1e-8)
    const html = charts(run.plots)
    assert.equal(html.match(/<canvas /g).length,2)
    assert.equal(html.match(/<circle /g).length,41)
    assert.ok(!html.includes('NaN'))
    assert.equal(run.vars.find(v=>v.name==='pages').size,'2 × 2 × 2')
    const bytes = await s.call('saveXlsx','A')
    await s.call('loadXlsx',Buffer.concat([Buffer.from('copy\0'),bytes]))
    assert.equal((await s.call('run',"disp(norm(A-copy,'fro'))")).text,'0\n')
    const csv = await s.call('saveCsv','A')
    await s.call('loadCsv',Buffer.concat([Buffer.from('copy2\0'),csv]))
    assert.equal((await s.call('run','disp(copy2(2,1))')).text,'1\n')
    const info = await s.call('analyze','if true\nA=missing(1);')
    assert.ok(info.symbols.includes('A'))
    assert.match(info.errors[0].message,/sans end/)
    assert.equal((await s.call('run','disp(A(1,1))')).text,'3\n')
})

test('diagrams and additional figures are rendered from data only', async t => {
    const { RustSession } = bundle('RustSession')
    const { charts, diagrams } = bundle('Charts')
    const s = new RustSession()
    t.after(() => s.dispose())
    const { systems } = await s.call('diagram',readFileSync('../test/diagram.mdl'))
    assert.equal(systems[0].links.length,2)
    assert.equal(systems[0].blocks.length,3)
    systems[0].blocks[0].name='<script>alert(1)</script>'
    const diagram=diagrams(systems)
    assert.ok(!diagram.includes('<script>'))
    assert.ok(diagram.includes('2 connexions'))
    const grid=await s.call('run', readFileSync('../examples/figures.m','utf8'))
    assert.equal(charts(grid.plots).match(/<canvas /g).length,4)
    const gallery=charts(grid.plots,'a"><script>.m')
    assert.ok(gallery.includes('a&quot;&gt;&lt;script&gt;.m'))
    assert.equal(gallery.match(/data-action="link"/g).length,1)
    assert.equal(gallery.match(/data-action="expand"/g).length,4)
    assert.equal(gallery.match(/id="help"/g).length,1)
    const single=charts([grid.plots[1]])
    assert.ok(!single.includes('data-action="link"'))
    assert.ok(!single.includes('data-action="expand"'))
    assert.ok(!single.includes('grid-column:2'))
    const more=await s.call('run', readFileSync('../examples/charts.m','utf8'))
    assert.equal(charts(more.plots).match(/<svg role="img"/g).length,6)
    const p=await s.call('run', "area(1:4);title('<script>');xlabel('temps')")
    assert.ok(charts(p.plots).includes('&lt;script&gt;'))
    await assert.rejects(s.call('diagram','Model {'),/incomplet/)
})

test('continuous simulation through WebAssembly, independent of script variables', async t=>{
    const { RustSession }=bundle('RustSession')
    const s=new RustSession()
    t.after(()=>s.dispose())
    const {systems}=await s.call('diagram',readFileSync('../examples/feedback.mdl'))
    const report=await s.call('run',readFileSync('../examples/control.m','utf8'))
    assert.equal(report.plots.length,4)
    const result=await s.call('simulate',JSON.stringify([systems[0],5,0.01,1]))
    assert.equal(result.traces.length,3)
    assert.equal(result.time.length,501)
    assert.ok(Math.abs(result.traces[0].values[150]-(1-Math.exp(-2)))<1e-8)
    await assert.rejects(s.call('simulate',JSON.stringify([systems[0],5,0,1])),/pas/)
    assert.equal((await s.call('run','disp(gain)')).text,'1\n')
})

test('worker: frequency plots and nested sampled feedback', async t => {
    const { RustSession } = bundle('RustSession')
    const s = new RustSession()
    t.after(() => s.dispose())
    const { plots } = await s.call('run',readFileSync('../examples/frequency.m','utf8'))
    assert.equal(plots.length,3)
    assert.ok(plots[0].logX && plots[1].logX && plots[2].nyquist)
    const { systems } = await s.call('diagram',readFileSync('../examples/nested.mdl'))
    const result = await s.call('simulate',JSON.stringify([systems[0],1,0.01,1]))
    assert.ok(Math.abs(result.traces[1].values[5]-1.2)<1e-10)
})

test('worker: MIMO, class files, error bars and referenced model files',async t=>{
    const { RustSession }=bundle('RustSession')
    const s=new RustSession()
    t.after(()=>s.dispose())
    const example=name=>readFileSync('../examples/'+name)
    const { plots }=await s.call('run',example('mimo.m'))
    assert.deepEqual(plots[3].layout,[2,2,4])
    const r=await s.project(example('calibration.m').toString(),async name=>example(name+'.m').toString())
    assert.equal(r.plots[0].intervals.lower.length,13)
    const project=await s.diagram(example('assembly.mdl'),async name=>{
        assert.equal(name,'Regulateur')
        return example('Regulateur.mdl')
    })
    assert.deepEqual(project.missingModels,[])
    const result=await s.call('simulate',JSON.stringify([project.systems[0],1,0.01,1]))
    assert.equal(result.traces[1].values[5],1.2)
    const missing=await s.diagram(example('assembly.mdl'),async ()=>undefined)
    assert.deepEqual(missing.missingModels,['Regulateur'])
    await assert.rejects(s.call('models',Buffer.from([0,5,0,0,0,6])),/incomplet/)
})

test('stiff integration, filter response and physical networks through WebAssembly',async t=>{
    const { RustSession }=bundle('RustSession')
    const s=new RustSession()
    t.after(()=>s.dispose())
    for(const name of ['raide','filtre']){
        const {plots}=await s.call('run',readFileSync('../examples/'+name+'.m'))
        assert.equal(plots.length,2)
        if(name==='raide')assert.ok(Math.max(...plots[1].y)<2e-6)
        else assert.ok(Math.abs(plots[1].y[0]-.2)<1e-12)
    }
    for(const name of ['thermique','ressort']){
        const {systems}=await s.call('diagram',readFileSync('../examples/'+name+'.mdl'))
        const result=await s.call('simulate',JSON.stringify([{...systems[0],solver:'adaptive'},1,.01,1]))
        assert.match(result.method,/Euler implicite adaptatif/)
        assert.ok(Math.abs(result.traces[0].values.at(-1)-(name==='thermique'?302.13:-.269))<.02)
    }
})

test('multiport editor preserves numbered channels through MDL, SLX and editable copy',async t=>{
    const { RustSession }=bundle('RustSession')
    const {mixer,resizePorts,encode,decode}=bundle('BlockModel')
    const {editableCopy}=bundle('ImportModel')
    const s=new RustSession()
    t.after(()=>s.dispose())
    const m=mixer(), original=encode(m)
    for(const k of ['Inport','Outport']){
        assert.throws(()=>resizePorts(m,2,k,1),/Débranchez/)
        resizePorts(m,2,k,4)
        assert.deepEqual(await decode(encode(m),x=>s.call('diagram',x)),m)
        resizePorts(m,2,k,2)
        assert.equal(encode(m),original)
    }
    const {systems}=await s.call('diagram',await s.call('saveSlx',original))
    const copy=editableCopy(systems[0],systems)
    const result=await s.call('simulate',JSON.stringify([(await s.call('diagram',encode(copy))).systems[0],1,0.1,1]))
    assert.deepEqual(result.traces.map(t=>[t.values[0],t.values.at(-1)]),[[.25,1.25],[-.25,.75]])
    m.blocks[2].child.blocks[1].params.Port='1'
    assert.throws(()=>encode(m),/invalide/)
})

test('nested edit, SLX archive, hierarchy and routing survive WebAssembly round-trips',async t=>{
    const { RustSession }=bundle('RustSession')
    const {encode,decode,readTree,makeBlock,feedback}=bundle('BlockModel')
    const {editableCopy}=bundle('ImportModel')
    const s=new RustSession()
    t.after(()=>s.dispose())
    const read=data=>s.call('diagram',data)
    const run=async (sys,solver='fixed')=>s.call('simulate',JSON.stringify([{...sys,solver},1,0.01,1]))
    const block=(k,i)=>makeBlock(k,i*190+40,70)
    const model={blocks:['Constant','SubSystem','Scope'].map(block),wires:[[0,1,1],[1,2,1]]}
    model.blocks[1].child.blocks[1]=block('SubSystem',1)
    model.blocks[1].child.blocks[1].child.blocks[1].params.Gain='7'
    for(const graph of [model,feedback()]){
        const text=encode(graph)
        assert.deepEqual(await decode(text,read),graph)
        const archive=await s.call('saveSlx',text)
        assert.equal(Buffer.from(archive.slice(0,2)).toString(),'PK')
        const {systems}=await read(archive)
        assert.equal(systems.length,graph===model?3:1)
        const restored=readTree(systems)
        const reimported=editableCopy(systems[0],systems)
        if(graph===model)assert.equal(reimported.blocks[1].child.blocks[1].child.blocks[1].params.Gain,'7')
        const result=await run(systems[0])
        if(graph===model)assert.equal(result.traces[0].values[100],7)
        for(const m of [restored,reimported,graph]){
            const [root]=(await read(encode(m))).systems
            assert.deepEqual((await run(root)).traces,result.traces)
        }
    }
    for(const [group,split] of [['Mux','Demux'],['BusCreator','BusSelector']]){
        const blocks=['Constant','Constant',group,split,'Scope'].map(block)
        blocks[0].params.Value='3'
        blocks[1].name='Autre';blocks[1].params.Value='9'
        blocks[4].params.NumInputPorts='2'
        if(group==='BusCreator')blocks[3].params.OutputSignals='B,A'
        const routed={blocks,wires:[[0,2,1],[1,2,2],[2,3,1],[3,4,1],[3,4,2,2]]}
        const text=encode(routed)
        assert.deepEqual(await decode(text,read),routed)
        const {systems}=await read(await s.call('saveSlx',text))
        const values=(await run(systems[0])).traces.map(t=>t.values[0])
        assert.deepEqual(values,group==='Mux'?[3,9]:[9,3])
        const copy=editableCopy(systems[0],systems)
        assert.deepEqual((await run((await read(encode(copy))).systems[0])).traces.map(t=>t.values[0]),values)
        systems[0].blocks[3].params[group==='Mux'?'Outputs':'OutputSignals']=group==='Mux'?'3':'missing'
        await assert.rejects(run(systems[0]))
    }
    await assert.rejects(s.call('saveSlx','Model {}'))
})

test('editable copies: flattened hierarchy, branch routing, rejected losses and new control template',async t=>{
    const { RustSession }=bundle('RustSession')
    const { editableCopy }=bundle('ImportModel')
    const { feedback,encode,decode,catalog }=bundle('BlockModel')
    const s=new RustSession()
    t.after(()=>s.dispose())
    const read=data=>s.call('diagram',data)
    const run=sys=>s.call('simulate',JSON.stringify([sys,2,sys.blocks.some(b=>b.type==='PWMBuck') ? 0.0005 : 0.01,1]))
    const compare=async sys=>{
        const copy=editableCopy(sys)
        const text=encode(copy)
        assert.deepEqual(await decode(text,read),copy)
        const projected=(await read(text)).systems[0]
        const traces=async graph=>(await run(graph)).traces.map(t=>t.values)
        assert.deepEqual(await traces(projected),await traces(sys))
        return copy
    }
    assert.equal(Object.keys(catalog).length,64)
    const tiles = Array.from(bundle('Library').library().matchAll(/data-block="([^"]+)"/g), m => m[1])
    assert.equal(tiles.length,62)
    assert.deepEqual(tiles.sort(),Object.keys(catalog).filter(k=>!['Inport','Outport'].includes(k)).sort())
    for(const file of ['feedback.mdl','nested.mdl','assembly.mdl','moteur.mdl','moteur_charge.mdl','triphase.mdl','decoupage.mdl','trigonometrie.mdl','modulo.mdl']){
        const {systems}=await s.diagram(readFileSync('../examples/'+file),async name=>readFileSync('../examples/'+name+'.mdl'))
        await compare(systems[0])
    }
    const model=(await read(encode(feedback()))).systems[0]
    assert.equal((await compare(model)).wires.length,6)
    assert.throws(()=>editableCopy({...model,parameters:['K']}),/externes/)
    model.links[0].physical=true
    assert.throws(()=>editableCopy(model),/scalaires/)
    model.blocks[1].type='Unknown'
    assert.throws(()=>editableCopy(model),/Unknown/)
})

test('diagram editor: round trip, all block types, feedback, foreign and unsafe input',async t=>{
    const { RustSession }=bundle('RustSession')
    const { starter,encode,decode,makeBlock,ports,catalog }=bundle('BlockModel')
    const s=new RustSession()
    t.after(()=>s.dispose())
    const read=source=>s.call('diagram',source)
    const source=readFileSync('../examples/diagramme.mdl','utf8').replace(/\r\n/g,'\n')
    assert.equal(source,encode(starter()))
    assert.equal(encode(await decode(source,read)),source)
    const empty={blocks:[],wires:[]}
    assert.deepEqual(await decode(encode(empty),read),empty)
    await assert.rejects(decode(source.replace('    Block {','    Unrecognized 42\n    Block {'),read),/supplémentaires/)
    await assert.rejects(decode(readFileSync('../examples/feedback.mdl','utf8'),read),/uniquement/)
    const bad=starter()
    bad.blocks[0].name='bad"\n    Block {'
    assert.throws(()=>encode(bad))
    const invalid=starter()
    invalid.blocks[1].params.Gain='system(1)'
    assert.throws(()=>encode(invalid))
    const fan=starter()
    fan.wires.push([0,2,1])
    assert.throws(()=>encode(fan))
    for(const kind of Object.keys(catalog)){
        if(['Scope','Inport','Outport','Demux','BusSelector'].includes(kind))continue
        const tested=makeBlock(kind,200,20)
        const model={blocks:[tested,makeBlock('Scope',400,20)],wires:[[0,1,1]]}
        if(ports(tested)){
            model.blocks.push(makeBlock('Constant',10,20))
            model.wires.push([2,0,1])
            for(let p=2;p<=ports(tested);p++)model.wires.push([2,0,p])
        }
        if(kind==='Terminator')model.wires[0]=[2,1,1]
        const src=encode(model)
        assert.equal(encode(await decode(src,read)),src,kind)
        const {systems}=await read(src)
        const out=await s.call('simulate',JSON.stringify([systems[0],1,.01,1]))
        assert.equal(out.traces.length,['Mux','BusCreator'].includes(kind)?2:1,kind)
    }
    const model={blocks:['Constant','Sum','Integrator','Scope'].map((k,i)=>makeBlock(k,i*160,40)),wires:[[0,1,1],[1,2,1],[2,1,2],[2,3,1]]}
    const {systems}=await read(encode(model))
    const out=await s.call('simulate',JSON.stringify([systems[0],1,.01,1]))
    assert.ok(Math.abs(out.traces[0].values[100]-1+Math.exp(-1))<1e-8)
})

test('MFT1 import reuses columns, validates malformed frames and commits atomically',async t=>{
    const s=new (bundle('RustSession').RustSession)()
    t.after(()=>s.dispose())
    const {systems}=await s.call('diagram',readFileSync('../examples/atelier.mdl'))
    const bindings={K:4,a:1,b:1,'Signal:drive':'0:0 1:1 2:0'}
    const data=JSON.stringify([{...systems[0],bindings},2,.0001,1])
    const frame=await s.traceFrame(data)
    assert.equal(frame.byteLength,frame.buffer.byteLength)
    for (const i of [0,4,8,12,16]) {
        const bad=frame.slice()
        bad[i+1]^=255
        await assert.rejects(s.call('importBinary',bad))
    }
    await assert.rejects(s.call('importBinary',frame.subarray(0,frame.length-1)))
    const bad=frame.slice()
    new DataView(bad.buffer).setFloat64(bad.length-8,NaN,true)
    await assert.rejects(s.call('importBinary',bad))
    await assert.rejects(s.getMatrix('mesures'))
    await s.call('importBinary',frame)
    const saved=await s.call('save')
    assert.equal((await s.getMatrix('mesures')).rows,20001)
    await assert.rejects(s.call('importBinary',frame),/existe/)
    await s.call('run','clear')
    await s.call('importTraces',JSON.stringify(await s.call('simulate',data)))
    const fromJson=await s.getMatrix('mesures')
    await s.call('load',saved)
    const fromFrame=await s.getMatrix('mesures')
    assert.equal(fromFrame.real.length,fromJson.real.length)
    for(let i=0;i<fromJson.real.length;i++)
        assert.ok(Math.abs(fromJson.real[i]-fromFrame.real[i])<1e-12)
})

test('closed workspace loop, named vectors and atomic export',async t=>{
    const s=new (bundle('RustSession').RustSession)()
    t.after(()=>s.dispose())
    const file=readFileSync('../examples/atelier.mdl'),code=readFileSync('../examples/atelier.m','utf8')
    const {bindings,result,variables}=await bundle('Addons',{}).extensionApi().simulateProject(file,code,2,.01)
    assert.deepEqual(bindings,{K:4,a:1,b:1,'Signal:drive':'0:0 1:1 2:0'})
    assert.equal(result.traces[1].values[100],4)
    assert.ok(variables.some(v=>v.name==='mesures'))
    await s.call('importTraces',JSON.stringify(result))
    assert.equal((await s.call('run','disp(mesures(51,3))')).text.trim(),'1')
    await assert.rejects(s.call('importTraces',JSON.stringify(result)),/existe/)
    await s.call('run','G=tf([1],[1 2]); den=[1 2];')
    assert.deepEqual(await s.call('modelBindings','["Coeffs:den","LTI:G"]'),{'Coeffs:den':'1 2','LTI:G':'1;1 2'})
})
test('conditional UI updates read previous writes, retain precision and fail atomically',async t=>{
    const s=new (bundle('RustSession').RustSession)()
    t.after(()=>s.dispose())
    const {readApp,runAction,appPage}=bundle('AppDesigner')
    const source=readFileSync('../examples/Amplifier.m','utf8').replace(/gain = app[\s\S]+?sin\(t\)\);/,`
            if app.Input.Value > 0
                app.Result.Value=round(app.Input.Value,2); % round once
            elseif app.Input.Value < 0
                app.Result.Value=-1;
            else
                app.Result.Value=1/3;
            end
            app.Result.Value=2*app.Result.Value;`)
    const app=readApp(source)
    const run=Input=>runAction(app,'Calculate',{Input,Result:0,Gain:2},s)
    for(const [x,y] of [[.1234,.24],[-1,-2],[0,2/3]]){
        await run(x)
        assert.equal(app.fields.get('Result').value,y)
    }
    const unsafe=readApp(source.replace('2*app.Result.Value','system(1)'))
    assert.doesNotMatch(appPage(unsafe),/data-action-app=/)
    app.handlers.get('CalculatePushed').push('app.Gain.Value=42')
    await assert.rejects(run(1),/limites/)
    assert.equal(app.fields.get('Result').value,2/3)
})

test('portable MEX C: two equal arrays, scalar coefficient, reject incompatible arguments',async()=>{
    const api=bundle('Addons',{}).extensionApi()
    const source=readFileSync('../examples/blend.c','utf8')
    assert.equal((await api.evaluateMex(source,'disp(gateway([0 4],[4 0]))')).text,'3\t1\n')
    await assert.rejects(api.evaluateMex(source,'disp(gateway([0 4],[4;0]))'),/taille/)
    const scalar=source.replace('*b = mxGetDoubles','b = mxGetScalar').replace('b[i]','b')
    assert.equal((await api.evaluateMex(scalar,'disp(gateway([0 4],4))')).text,'3\t4\n')
    await assert.rejects(api.evaluateMex(scalar,'disp(gateway([0 4],[4 0]))'),/scalaire/)
    await assert.rejects(api.evaluateMex(source.replace('b[i]','b[i+1]'),'gateway([0 4],[4 0])'))
})

test('real FFT, inverse symmetry, 2-D convolution and analytic signals in the worker', async t=>{
    const s=new (bundle('RustSession').RustSession)()
    t.after(()=>s.dispose())
    await s.call('run',readFileSync('../test/parity/dsp.m'))
    const {text}=await s.call('run',"disp(tiny); disp(conv2([1 2;3 4],[1 2;3 4],'valid')); disp(real(hilbert(6)));")
    assert.equal(text,'5\t10\n13\t22\n20\n6\n')
    await assert.rejects(s.call('run',"ifft(1,'unknown')"))
})

test('window boundaries, differences and pulse source in the packaged engine',async t=>{
    const s=new (bundle('RustSession').RustSession)()
    t.after(()=>s.dispose())
    const {text}=await s.call('run',"disp(movmean([1 2 3 4],2)); disp(diff([1 4 9],2));")
    assert.equal(text,'1\t1.5\t2.5\t3.5\n2\n')
    const {catalog}=bundle('BlockModel')
    const blocks=[{id:'p',name:'p',type:'DiscretePulseGenerator',params:{...catalog.DiscretePulseGenerator.params,Period:'0.4',PulseWidth:'50'}},{id:'out',name:'out',type:'Scope'}]
    const links=[{from:'p',to:'out'}]
    const r=await s.call('simulate',JSON.stringify([{blocks,links},0.4,0.1,0]))
    assert.deepEqual(r.traces[0].values,[1,1,0,0,1])
})

test('0.23 examples, workspace metadata and transactional errors',async t=>{
    const s=new (bundle('RustSession').RustSession)()
    t.after(()=>s.dispose())
    const {encode,decode}=bundle('BlockModel')
    const src=readFileSync('../examples/impulsions.mdl','utf8').replace(/\r\n/g,'\n')
    const read=data=>s.call('diagram',data)
    assert.equal(encode(await decode(src,read)),src)
    const {systems}=await read(src)
    const {traces}=await s.call('simulate',JSON.stringify([systems[0],2,0.01,0]))
    assert.equal(traces.length,2)
    assert.ok(traces.some(tr=>Math.abs(tr.values.at(-1)-1.5)<1e-10))
    const result=await s.call('run',readFileSync('../examples/fenetres.m'))
    assert.equal(result.plots.length,1)
    assert.equal(result.plots[0].x.length,4096)
    const before=await s.call('run','cube=reshape(1:24,2,3,4); z=1+2i;')
    assert.deepEqual(before.vars.find(x=>x.name==='cube'),{name:'cube',size:'2 × 3 × 4',class:'double',bytes:192})
    assert.deepEqual(before.vars.find(x=>x.name==='z'),{name:'z',size:'1 × 1',class:'complex double',bytes:16})
    await assert.rejects(s.call('run','z=3; error_demo_local(1);'))
    const after=await s.call('run','disp(z)')
    assert.deepEqual(after.vars,before.vars)
    assert.match(after.text,/1\+2i/)
})

test('runtime choice is real, including forced WebAssembly', async t => {
    const { RustSession } = bundle('RustSession')
    const expected = process.env.MFV_EXPECT || 'wasm'
    const s = new RustSession()
    t.after(() => s.dispose())
    assert.equal((await s.runtime()).engine, expected)
    await s.call('run','a = 3;')
    await assert.rejects(s.call('run','a = 99; a(0)'), /Ligne 1/)
    assert.equal((await s.call('run','disp(a)')).text,'3\n')
    assert.equal((await s.runtime()).engine, expected)
    RustSession.preferWasm = () => true
    const portable = new RustSession()
    t.after(() => portable.dispose())
    assert.equal((await portable.runtime()).engine, 'wasm')
})

test('auto preserves variables across simulation, MAT and explicit clear', async t => {
    const {RustSession} = bundle('RustSession')
    RustSession.automatic = () => true
    const s = new RustSession()
    t.after(() => s.dispose())
    const target = process.env.MFV_EXPECT || 'wasm'
    await s.project('v=17; % svd(A)',async()=>undefined)
    assert.equal((await s.runtime()).engine,'wasm')
    const {systems} = await s.call('diagram',readFileSync('../examples/feedback.mdl'))
    const report = await s.call('simulate',JSON.stringify([systems[0],5,0.01,1]))
    assert.equal(report.time.length,501)
    const info = await s.runtime()
    assert.equal(info.engine,'wasm')
    if (target === 'native') assert.equal(info.last,'native')
    assert.equal((await s.call('run','b=svd(eye(2)); disp(v)')).text,'17\n')
    assert.equal((await s.runtime()).engine,'wasm')
    const saved = await s.call('save')
    await s.project('clear;',async()=>undefined)
    await assert.rejects(s.call('run','x=9; x(0)'))
    await s.project('b=svd(eye(32));',async()=>undefined)
    assert.equal((await s.runtime()).engine,target)
    await s.call('load',saved)
    await s.call('analyze','a=3;')
    assert.equal((await s.call('run','disp(v)')).text,'17\n')
    assert.equal((await s.runtime()).engine,target)
    await s.call('run','clear v')
    assert.equal((await s.runtime()).engine,target)
    await s.call('run','clear')
    await s.call('run','v=3;')
    assert.equal((await s.runtime()).engine,'wasm')
})

test('native crash recovers committed inputs, binary data and resolved source', {
    skip: process.env.MFV_EXPECT !== 'native', timeout: 60000
}, async t => {
    const { Worker } = require('node:worker_threads')
    const { once } = require('node:events')
    // Keep the child handle private to the fixture. Kill only its own process.
    const worker = new Worker(`
        const {parentPort,workerData} = require('node:worker_threads')
        const cp = require('node:child_process')
        const spawn = cp.spawn
        let child
        cp.spawn = (...args) => child = spawn(...args)
        parentPort.on('message',request => {
            if (request.crash) {
                child.once('exit', () => parentPort.postMessage({stopped:true}))
                child.kill()
            }
        })
        require(workerData.file)
    `, {eval:true, workerData:{file:path.resolve('out/worker.js')}})
    t.after(() => worker.terminate())
    async function call(operation,data,crash=false) {
        const response = once(worker,'message')
        worker.postMessage({operation,data,crash})
        const [{error,result}] = await response
        if(error) throw Error(error)
        return result
    }
    assert.equal((await call('runtime')).engine, 'native')
    await call('run','a = 4;')
    const mat = await call('save')
    await call('run','clear')
    await call('load',mat)
    await call('loadCsv',Buffer.from('x\0' + '1,2\n3,4\n'))
    const code = 'z = triple(a);'
    assert.equal((await call('project',JSON.stringify([code,{}]))).missing,'triple')
    await call('project',JSON.stringify([code,{triple:'function y=triple(a)\ny=a*3;\nend'}]))
    const {sequenceFrame} = bundle('Core')
    await call('sequence', sequenceFrame(['d=z+1;', 'd=d+1;']))
    await call('putMatrix',bundle('Binary').matrixFrame('binaryColumn',2,1,new Float64Array([5,12])))
    await assert.rejects(call('sequence',sequenceFrame(['d=999;', 'bad_var;'])), /Script 2/)
    await assert.rejects(call('run','a=90; a(0)'),/Ligne 1/)
    await call('run','label="kHz";')
    for(let n=0;n<1030;n++)await call('run','count='+n+';')
    assert.equal((await call('runtime')).engine,'native')
    const stopped = new Promise(resolve => {
        worker.on('message',msg => { if (msg.stopped) resolve() })
    })
    await call('runtime','',true)
    await stopped
    assert.equal((await call('run','disp(a+x(2,2)+z)')).text,'20\n')
    assert.equal((await call('run','disp(count+strlength(label))')).text,'1032\n')
    assert.equal((await call('run','disp(d)')).text,'14\n')
    assert.equal((await call('run','disp(sum(binaryColumn))')).text,'17\n')
    assert.equal((await call('runtime')).engine, 'wasm')
})

test('a missing packaged executable falls back before the first assignment', {
    skip: process.env.MFV_EXPECT !== 'native'
}, async t => {
    const fs = require('node:fs')
    const dir = fs.mkdtempSync(path.join(require('node:os').tmpdir(),'mfv-portable-'))
    t.after(() => fs.rmSync(dir,{recursive:true}))
    for (const file of ['mfv_core.wasm','worker.js']) fs.copyFileSync(path.resolve('out',file),path.join(dir,file))
    const { session } = require('../../test/perf/worker.cjs')
    await session(path.join(dir,'worker.js'),async call => {
        await call('run','v = 19;')
        assert.equal((await call('runtime')).engine,'wasm')
        assert.equal((await call('run','disp(v+1)')).text,'20\n')
    })
    await session(path.join(dir,'worker.js'),async call => {
        await call('run','b=svd(eye(32));')
        assert.equal((await call('runtime')).engine,'wasm')
        assert.equal((await call('run','disp(b(1))')).text,'1\n')
    },{auto:true})
})

test('journal checkpoints retain native state across the operation cap', {
    skip: process.env.MFV_EXPECT !== 'native'
}, async t => {
    const { RustSession } = bundle('RustSession')
    const s = new RustSession()
    t.after(() => s.dispose())
    await assert.rejects(s.call('run',new Uint8Array(32*1024*1024+1)),/32 Mio/)
    await s.call('run','a=0;')
    for(let i=0;i<1023;i++) await s.call('run','a=a+1;')
    assert.equal((await s.runtime()).engine,'native')
    assert.equal((await s.call('run','disp(a+1)')).text,'1024\n')
    assert.equal((await s.runtime()).engine,'native')
    await s.call('run','label="Hz";')
    for(let i=0;i<1100;i++)await s.call('run','a=a+1;')
    assert.equal((await s.runtime()).engine,'native')
    assert.equal((await s.call('run','disp(a+strlength(label))')).text.trim(),'2125')
})

test('0.25 binary transfers, moving extrema and integer powers', async t=>{
    const s=new (bundle('RustSession').RustSession)()
    t.after(()=>s.dispose())
    const run=code=>s.call('run',code)
    assert.equal((await run('disp(movmin([5 2 4 1],3))')).text.trim().split(/\s+/).join(','),'2,2,1,1')
    assert.equal((await run("disp(movmax([5 2 4 1],3,'Endpoints','discard'))")).text.trim().split(/\s+/).join(','),'5,4')
    assert.equal((await run('disp(movmin(1+2i,2)==1+2i)')).text.trim(),'1')
    assert.equal((await run('disp(all(movmin([5 1+2i 2],3)==[1+2i 2 2]))')).text.trim(),'1')
    await assert.rejects(run('movmax([1 2],0)'),/Entier/)
    assert.equal((await run('A=[1 1;0 1]; B=A^63; disp(B(1,2))')).text,'63\n')
    assert.equal((await run('C=A^-13; disp(C(1,2))')).text,'-13\n')
    await run('v=1:65536;')
    const data=await s.call('save')
    assert.ok(data.byteLength>65536)
    await run('clear')
    await s.call('load',data)
    assert.ok(data.byteLength>65536)
    assert.equal((await run('disp(v(65536))')).text,'65536\n')
    assert.deepEqual(await s.call('save'),data)
    assert.equal((await s.runtime()).engine, process.env.MFV_EXPECT || 'wasm')
})

test('quantization, rounding and four stateful blocks survive editable copies', async t=>{
    const s=new (bundle('RustSession').RustSession)()
    t.after(()=>s.dispose())
    const {makeBlock,encode,decode}=bundle('BlockModel')
    const {editableCopy}=bundle('ImportModel')
    const source=readFileSync('../examples/quantification.mdl','utf8').replace(/\r\n/g,'\n')
    const model=await decode(source,bytes=>s.call('diagram',bytes))
    assert.equal(encode(model),source)
    const run=async text=>{
        const slx=await s.call('saveSlx',text)
        const system=(await s.call('diagram',slx)).systems[0]
        const copy=editableCopy(system)
        const cloned=(await s.call('diagram',encode(copy))).systems[0]
        return (await s.call('simulate',JSON.stringify([cloned,3,0.125,0]))).traces
    }
    const traces=await run(source)
    assert.equal(traces.length,3)
    for(let i=0;i<=24;i++){
        const x=i/8-1.5
        assert.ok(traces[0].values[i]===x)
        assert.ok(traces[1].values[i]===Math.sign(x)*Math.round(Math.abs(x)*4)/4)
        assert.ok(traces[2].values[i]===Math.trunc(x))
    }
    model.blocks[1].params.QuantizationInterval='0'
    assert.throws(()=>encode(model),/quantification/)
    for(const [kind,input,final] of [['Relay','2',1],['Backlash','2',1.5],['TransportDelay','2',2],['RateLimiter','2',2]]){
        const blocks=['Constant',kind,'Scope'].map((k,i)=>makeBlock(k,i*180,40))
        blocks[0].params.Value=input
        const [trace]=await run(encode({blocks,wires:[[0,1,1],[1,2,1]]}))
        assert.equal(trace.values.at(-1),final,kind)
    }
})

test('fixed dead zone in editor, SLX and simulator', async t=>{
    const s=new (bundle('RustSession').RustSession)()
    t.after(()=>s.dispose())
    const {makeBlock,encode}=bundle('BlockModel')
    const source=readFileSync('../examples/zone-morte.mdl','utf8').replace(/\r\n/g,'\n')
    const {decode}=bundle('BlockModel')
    assert.equal(encode(await decode(source,bytes=>s.call('diagram',bytes))),source)
    const example=(await s.call('diagram',source)).systems[0]
    const trace=(await s.call('simulate',JSON.stringify([example,2,0.01,0]))).traces[0]
    assert.equal(trace.values.length,201)
    for(const [i,y] of trace.values.entries()){
        const u=3-2*Math.max(0,i/100-0.25)
        assert.ok(Math.abs(y-(u<-0.25?u+0.25:u>1.25?u-1.25:0))<1e-10)
    }
    const blocks=['Constant','DeadZone','Scope'].map((k,i)=>makeBlock(k,i*180,40))
    const sys=async()=>{
        const mdl=encode({blocks,wires:[[0,1,1],[1,2,1]]})
        const bytes=await s.call('saveSlx',mdl)
        return (await s.call('diagram',bytes)).systems[0]
    }
    const simulate=async()=>s.call('simulate',JSON.stringify([await sys(),1,0.1,0]))
    blocks[1].params={LowerValue:'-1',UpperValue:'2'}
    const params=(await sys()).blocks.find(b=>b.type==='DeadZone').params
    assert.deepEqual([params.LowerValue,params.UpperValue],['-1','2'])
    for(const [x,y] of [[-2,-1],[-1,0],[0,0],[2,0],[5,3]]) {
        blocks[0].params.Value=String(x)
        assert.ok((await simulate()).traces[0].values.every(v=>v===y))
    }
    blocks[1].params.LowerValue='3'
    await assert.rejects(simulate(),/inversés/)
})

test('CSC coefficients, MAT round trip and bounded expansion', async t=>{
    const s=new (bundle('RustSession').RustSession)()
    t.after(()=>s.dispose())
    const run=code=>s.call('run',code)
    await run(readFileSync('../examples/creuses.m','utf8'))
    assert.equal((await run('disp(full(K(2,2)))')).text.trim(),'14')
    await run('T=speye(20000); L=sparse(logical([0 1;1 0]));')
    const bytes=await s.call('save')
    assert.ok(bytes.length<400000)
    await run('clear')
    await s.call('load',bytes)
    assert.equal((await run('disp(nnz(T))')).text.trim(),'20000')
    assert.equal((await run('disp(full(T(end,end)))')).text.trim(),'1')
    assert.equal((await run('disp(full(K(2,2)))')).text.trim(),'14')
    assert.equal((await run('disp(nnz(L))')).text.trim(),'2')
    await assert.rejects(run('bad=full(T);'))
    await assert.rejects(run('bad=T(:);'))
    assert.equal((await s.runtime()).engine,process.env.MFV_EXPECT||'wasm')
})

test('raw project handles missing files transactionally and sees edits', async t=>{
    const s=new (bundle('RustSession').RustSession)()
    t.after(()=>s.dispose())
    const unexpected=()=>assert.fail('unnecessary resolution')
    await s.project('counted=0;',unexpected)
    for (const n of [4,9]){
        const report=await s.project('counted=counted+1; disp(extra(counted))',async name=>{
            assert.equal(name,'extra')
            return 'function y=extra(x)\ny=x+'+n+';\nend'
        })
        assert.equal(report.text.trim(),n===4?'5':'11')
    }
    await assert.rejects(s.project('counted=100; missingfunc(1);',async()=>undefined))
    assert.equal((await s.project('disp(counted)',unexpected)).text.trim(),'2')
})

test('sparse direct and iterative solves, Butterworth filters and rollback',async t=>{
    const s=new (bundle('RustSession').RustSession)()
    t.after(()=>s.dispose())
    const run=code=>s.call('run',code)
    await run(readFileSync('../test/parity/arrays.m','utf8'))
    assert.equal((await run('disp(cgFlag)')).text.trim(),'0')
    assert.equal((await run('disp(cgIterations)')).text.trim(),'3')
    assert.equal((await run('disp(length(butterOutput))')).text.trim(),'32')
    await assert.rejects(run('cgFlag=2; x=mldivide(sparse(2,2),[1;2]);'))
    assert.equal((await run('disp(cgFlag)')).text.trim(),'0')
    assert.equal((await s.runtime()).engine,process.env.MFV_EXPECT||'wasm')
})

test('batch separates workspaces and reports errors in input order',async()=>{
    const api=bundle('Addons',{}).extensionApi()
    const rows=await api.evaluateBatch(['secretVar=7;disp(secretVar)','disp(secretVar)','disp(2+3)'])
    assert.equal(rows[0].text.trim(),'7')
    assert.match(rows[1].error,/secretVar/i)
    assert.equal(rows[2].text.trim(),'5')
    await assert.rejects(api.evaluateBatch([]),/32/)
    await assert.rejects(api.evaluateBatch(Array(33).fill('x=1;')),/32/)
    await assert.rejects(api.evaluateBatch(['x'.repeat(1048576)]),/Mio/)
})

test('typed matrix snapshots, column order, complex planes, isolation and bounds',async t=>{
    const s=bundle('Addons',{}).extensionApi().createSession()
    t.after(()=>s.dispose())
    const real=new Float64Array([0,1,2,3,4,0]).subarray(1,5)
    const imag=new Float64Array([0,-1,0,2])
    const queued=s.setMatrix('A',2,2,real,imag)
    real[0]=42
    await queued
    assert.equal((await s.evaluate('disp(real(A(1,2)))')).text,'3\n')
    const a=await s.getMatrix('A')
    assert.deepEqual(a,{rows:2,cols:2,real:new Float64Array([1,2,3,4]),imag})
    a.real.fill(99)
    assert.equal((await s.getMatrix('A')).real[0],1)
    await assert.rejects(s.setMatrix('A',1,5,real))
    await assert.rejects(s.setMatrix('bad name',2,2,real))
    await assert.rejects(s.setMatrix('A',2,2,real,new Float64Array(1)))
    assert.equal((await s.getMatrix('A')).real[0],1)
    const large=Float64Array.from({length:65536},(_,i)=>i/17)
    large.set([-0,NaN,Infinity,-Infinity])
    await s.setMatrix('largeArray',256,256,large)
    assert.deepEqual((await s.getMatrix('largeArray')).real,large)
    await s.clear()
    await assert.rejects(s.getMatrix('A'))
})

test('binary simulation preserves legacy arrays and owned typed views',async t=>{
    const api=bundle('Addons',{}).extensionApi(), s=api.createSession()
    t.after(()=>s.dispose())
    const bytes=readFileSync('../examples/routage.mdl')
    const system=(await api.readDiagram(bytes)).systems[0]
    const old=await api.simulate(bytes,2,.0001)
    const typed=await s.simulateTraces(system,2,.0001)
    assert.ok(Array.isArray(old.time) && Array.isArray(old.traces[0].values))
    assert.ok(typed.time instanceof Float64Array && typed.traces[0].values instanceof Float64Array)
    assert.equal(typed.time.buffer,typed.traces[0].values.buffer)
    assert.equal(typed.time.length,20001)
    assert.deepEqual(Array.from(typed.time),old.time)
    assert.deepEqual(Array.from(typed.traces[0].values),old.traces[0].values)
    assert.ok(typed.traces[0].values.every(x=>x===21))
    await s.simulateTraces(system,1,.1)
    assert.equal(typed.time.at(-1),2)
    const {decodeTraces,decodeMatrix,matrixFrame}=bundle('Binary')
    for (const bad of [Buffer.alloc(1),Buffer.alloc(24),Buffer.from(typed.time.buffer).subarray(0,200)])
        assert.throws(()=>decodeTraces(bad))
    assert.throws(()=>decodeMatrix(matrixFrame('x',1,1,new Float64Array([3])),'y'))
})

test('trig cache checks unsampled elements, shape and mutable aliases', async t=>{
    const s=bundle('Addons',{}).extensionApi().createSession()
    t.after(()=>s.dispose())
    await s.evaluate('x=1:512; y=sin(x); z=sin(x); u=sin(x); u(6)=0; x(7)=0; w=sin(x); q=sin(transpose(x));')
    assert.equal((await s.getMatrix('w')).real[6],0)
    assert.equal((await s.getMatrix('q')).rows,512)
    assert.ok(Math.abs((await s.getMatrix('w')).real[5]-Math.sin(6))<1e-14)
})

test('ordered binary sequence, final workspace, UTF-8, rollback and limits',async t=>{
    const api=bundle('Addons',{}).extensionApi()
    const s=api.createSession()
    t.after(()=>s.dispose())
    const [report,after]=await Promise.all([
        s.evaluateSequence(['x=12; % début','x=x+2; disp(x)','plot([1 x])']),
        s.evaluate('disp(x*3)')
    ])
    assert.equal(after.text,'42\n')
    assert.equal(report.steps.length,3)
    assert.equal(report.steps[1].text,'14\n')
    assert.equal(report.steps[1].vars,undefined)
    assert.deepEqual(report.steps[2].plots[0].y,[1,14])
    assert.ok(report.vars.some(x=>x.name==='x'))
    await assert.rejects(s.evaluateSequence(['x=123;', 'x(0)']),/Script 2/)
    for (const invalid of [[],['a'.repeat(1024*1024)],Array(33).fill('x=0;'),[false]])
        await assert.rejects(s.evaluateSequence(invalid))
    assert.equal((await s.evaluate('disp(x)')).text,'14\n')
    await s.clear()
    await assert.rejects(s.evaluate('disp(x)'))
})

test('persistent API transactions, isolation, files, MAT restore and host shutdown',async t=>{
    const lifetime=[]
    const api=bundle('Addons',{}).extensionApi(lifetime)
    const a=api.createSession(),b=api.createSession()
    t.after(()=>lifetime[0].dispose())
    const [,reply]=await Promise.all([a.evaluate('x=21;'),a.evaluate('disp(2*x)')])
    assert.equal(reply.text.trim(),'42')
    await assert.rejects(b.evaluate('disp(x)'))
    await assert.rejects(a.evaluate('x=9;missingFunction(3);'))
    const mat=await a.saveMat()
    await b.loadMat(mat)
    assert.equal((await b.evaluate('disp(twice(x))',{twice:'function y=twice(x)\ny=2*x;\nend'})).text.trim(),'42')
    await a.clear()
    await assert.rejects(a.evaluate('disp(x)'))
    assert.equal((await b.runtime()).engine,process.env.MFV_EXPECT||'wasm')
    a.dispose()
    a.dispose()
    await assert.rejects(a.evaluate('x=1;'),/fermée/)
    for(let i=0;i<7;i++)api.createSession()
    assert.throws(()=>api.createSession(),/8 sessions/)
    lifetime[0].dispose()
    await assert.rejects(b.runtime(),/fermée/)
    assert.throws(()=>api.createSession(),/arrêtée/)
})

test('0.29 packaged API handles scoped routing, drain charge and nonlinear fit',async()=>{
    const api=bundle('Addons',{}).extensionApi()
    const routed=await api.simulate(readFileSync('../examples/routage.mdl'),.1,.01)
    assert.equal(routed.traces[0].values[1],21)
    const rc=await api.simulate(readFileSync('../examples/mosfet_rc.mdl'),.05,.0001)
    const expected=12/1.0001*(1-Math.pow(1.010001,-100))
    assert.ok(Math.abs(rc.traces[0].values[100]-expected)<1e-8)
    const fit=await api.evaluate(readFileSync('../examples/ajustement.m','utf8'))
    assert.ok(Math.abs(parseFloat(fit.text)-3)<1e-7)
    assert.equal(fit.plots.length,1)
})

test('0.30 packaged API runs conditional delays, a DC drive and zero-phase filtering',async()=>{
    const api=bundle('Addons',{}).extensionApi()
    const gated=await api.simulate(readFileSync('../examples/activation.mdl'),8,1)
    assert.deepEqual(Array.from(gated.traces[0].values),[-1,9,1,1,1,2,5,5,5])
    const drive=await api.simulate(readFileSync('../examples/moteur.mdl'),2,.01)
    assert.ok(Math.abs(drive.traces[0].values[200]-6*(1-Math.exp(-2)*(Math.cos(2)+Math.sin(2))))<1e-7)
    const filtered=await api.evaluate(readFileSync('../examples/filtrage_zero_phase.m','utf8'))
    assert.equal(filtered.plots.length,2)
})

test('0.31 packaged API runs PWM, a three-phase motor, nested gates and image processing',async()=>{
    const api=bundle('Addons',{}).extensionApi()
    const trace=async(file,duration,step)=>(await api.simulate(readFileSync('../examples/'+file+'.mdl'),duration,step)).traces[0].values
    const enabled=await trace('cascade_active',12,1)
    assert.deepEqual(Array.from(enabled),[-1,9,9,9,9,9,9,1,1,1,1,1,1])
    const motor=await trace('triphase',.5,.0005)
    assert.ok(Math.abs(motor[1000]-6.57289884278)<1e-7)
    const voltage=await trace('decoupage',.02,.0005)
    assert.equal(voltage.slice(0,20).reduce((a,b)=>a+b)/20,6)
    const filtered=await api.evaluate(readFileSync('../examples/segmentation.m','utf8'))
    assert.deepEqual(Array.from(filtered.plots,p=>p.kind),Array(4).fill('imagesc'))
    assert.equal(filtered.plots[3].z.length,576)
    await assert.rejects(api.evaluate('imresize(ones(2),[4000 4000],\'bilinear\')'))
})

test('0.35 scalar lookup tables retain axes and extrapolation in editable MDL and SLX',async t=>{
    const s=new (bundle('RustSession').RustSession)()
    t.after(()=>s.dispose())
    const {decode,encode,ports}=bundle('BlockModel')
    const {editableCopy}=bundle('ImportModel')
    const source=readFileSync('../examples/etalonnage.mdl','utf8').replace(/\r\n/g,'\n')
    const model=await decode(source,data=>s.call('diagram',data))
    assert.equal(encode(model),source)
    assert.deepEqual(model.blocks.slice(2,4).map(b=>[b.kind,ports(b)]),[['Lookup1D',1],['Lookup2D',2]])
    const slx=await s.call('saveSlx',source)
    const system=(await s.call('diagram',slx)).systems[0]
    const copy=editableCopy(system)
    const api=bundle('Addons',{}).extensionApi()
    for(const input of [slx,Buffer.from(encode(copy))]){
        const {traces}=await api.simulate(input,5,.125)
        assert.equal(traces.length,2)
        for(let i=0;i<=40;i++){
            const x=i/8-1
            assert.equal(traces[0].values[i],Math.min(4,Math.max(0,Math.min(2*x,x+1))))
            assert.equal(traces[1].values[i],1.5*x+.5)
        }
    }
    const p=system.blocks.find(b=>b.params.NumberOfTableDimensions==='1').params
    delete p.ExtrapMethod
    assert.equal(editableCopy(system,[system]).blocks.find(b=>b.kind==='Lookup1D').params.ExtrapMethod,'Linear')
    delete p.Table
    assert.throws(()=>editableCopy(system,[system]),/Table incomplète/)
})

test('0.36 stepped lookup tables keep regular axes and midpoint ties across formats',async t=>{
    const s=new (bundle('RustSession').RustSession)()
    t.after(()=>s.dispose())
    const {decode,encode}=bundle('BlockModel')
    const {editableCopy}=bundle('ImportModel')
    const source=readFileSync('../examples/paliers.mdl','utf8').replace(/\r\n/g,'\n')
    const model=await decode(source,data=>s.call('diagram',data))
    assert.equal(encode(model),source)
    const slx=await s.call('saveSlx',source)
    const system=(await s.call('diagram',slx)).systems[0]
    const copy=editableCopy(system)
    assert.equal(copy.blocks.find(b=>b.kind==='Lookup2D').params.BreakpointsForDimension1Spacing,'1.5')
    const api=bundle('Addons',{}).extensionApi()
    for(const input of [Buffer.from(source),slx,Buffer.from(encode(copy))]){
        const {traces}=await api.simulate(input,5,.25)
        assert.equal(traces.length,2)
        for(let i=0;i<=20;i++){
            assert.equal(traces[0].values[i],i<8?0:i<16?2:4)
            assert.equal(traces[1].values[i],i<7?1:i<13?3:5)
        }
    }
    const p=system.blocks.find(b=>b.params.InterpMethod==='Nearest').params
    delete p.ExtrapMethod
    const edited=editableCopy(system,[system])
    const data=edited.blocks.find(b=>b.kind==='Lookup2D').params
    assert.equal(data.ExtrapMethod,'Clip')
    data.BreakpointsForDimension2Spacing='0'
    assert.throws(()=>encode(edited),/strictement positif/)
    data.BreakpointsForDimension2Spacing='1'
    data.ExtrapMethod='Linear'
    assert.throws(()=>encode(edited),/Clip/)
})

test('0.38 ZeroPole and coupled feedback agree through the editor, SLX and editable copies',async t=>{
    const s=new (bundle('RustSession').RustSession)()
    t.after(()=>s.dispose())
    const {decode,encode}=bundle('BlockModel')
    const {editableCopy}=bundle('ImportModel')
    const api=bundle('Addons',{}).extensionApi()
    for(const file of ['zero_pole','asservissement']){
        const source=readFileSync('../examples/'+file+'.mdl','utf8').replace(/\r\n/g,'\n')
        const model=await decode(source,data=>s.call('diagram',data))
        assert.equal(encode(model),source)
        const slx=await s.call('saveSlx',source)
        const system=(await s.call('diagram',slx)).systems[0]
        const copy=editableCopy(system)
        for(const input of [slx,Buffer.from(encode(copy))]){
            const {traces}=await api.simulate(input,2,.01)
            assert.equal(traces[0].values.length,201)
            for(let i=0;i<=200;i++){
                const time=i*.01
                assert.ok(Math.abs(traces[0].values[i]-1+(1+time)*Math.exp(-time))<1e-9)
            }
        }
        if(file==='zero_pole'){
            const p=model.blocks[1].params
            p.Gain='[2]'
            assert.equal(encode(await decode(encode(model),data=>s.call('diagram',data))),encode(model))
            p.Poles='[1; 2]'
            assert.throws(()=>encode(model),/pôles/)
            p.Poles='[-1]'
            p.Zeros='[-2 -3]'
            assert.throws(()=>encode(model),/pôles/)
        }
    }
})

test('0.37 loaded DC drive keeps both inputs and its speed response through MDL and SLX',async t=>{
    const s=new (bundle('RustSession').RustSession)()
    t.after(()=>s.dispose())
    const {decode,encode,ports}=bundle('BlockModel')
    const source=readFileSync('../examples/moteur_charge.mdl','utf8').replace(/\r\n/g,'\n')
    const model=await decode(source,data=>s.call('diagram',data))
    assert.equal(encode(model),source)
    assert.equal(ports(model.blocks[2]),2)
    const api=bundle('Addons',{}).extensionApi()
    const slx=await s.call('saveSlx',source)
    for(const input of [Buffer.from(source),slx]){
        const {traces}=await api.simulate(input,2,.01)
        assert.equal(traces[0].values.length,201)
        for(let i=0;i<=200;i++){
            const time=i*.01,d=Math.max(0,time-.5)
            const exact=6*(1-Math.exp(-time)*(Math.cos(time)+Math.sin(time)))
                -(1+Math.exp(-d)*(Math.sin(d)-Math.cos(d)))
            assert.ok(Math.abs(traces[0].values[i]-exact)<1e-8)
        }
    }
})

test('0.56 • unexpected worker exit restores committed mixed values, never an incomplete journal',async t=>{
    const {RustSession}=bundle('RustSession')
    const s=new RustSession(true)
    t.after(()=>s.dispose())
    await s.call('run','z=[1+4i 2]; name="Hz";')
    await s.worker.terminate()
    assert.equal((await s.call('run','disp(imag(z(1))+strlength(name))')).text.trim(),'6')
    s.journal.replayable=false
    await s.worker.terminate()
    await assert.rejects(s.call('run','x=4;'),/journal incomplet/)
})

test('0.56 • consecutive silent assignments never hide a free input or a mutation',async t=>{
    const s=new (bundle('RustSession').RustSession)(true)
    t.after(()=>s.dispose())
    await s.call('run','x=[1 2];')
    for(let i=0;i<5;i++)await s.call('run','x=x+1;')
    assert.deepEqual(Array.from((await s.getMatrix('x')).real),[6,7])
    const code='B=reshape(1:4,2,2); x=B*B;'
    for(let i=0;i<3;i++)await s.call('run',code)
    await s.call('run','x=[0 0];')
    await s.call('run',code)
    assert.deepEqual(Array.from((await s.getMatrix('x')).real),[7,10,15,22])
})

test('0.57 • worker frames preserve UTF-8, atomic errors and changing data behind identical metadata',async()=>{
    const {session}=require('../../test/perf/worker.cjs')
    const file=path.resolve(process.env.MFV_TEST_OUT||'out','worker.js')
    await session(file,async call=>{
        const code='unit="Ω·µm"; x=1;'
        const report=await call('run',code+'%'.padEnd(4096-code.length,'é'))
        assert.ok(report.vars.some(x=>x.name==='x'))
        report.vars.length=0
        const next=await call('run','x=x+1;')
        assert.ok(next.vars.some(x=>x.name==='x'))
        await assert.rejects(call('run','x=8; nonexistent_057;'))
        assert.equal((await call('run','disp(x)')).text.trim(),'2')
        assert.equal((await call('run','disp(unit)')).text.trim(),'Ω·µm')
        await call('run','x=3; %'+'µ'.repeat(4096))
        assert.equal((await call('run','disp(x)')).text.trim(),'3')
        if(process.env.MFV_EXPECT)assert.equal((await call('runtime')).engine,process.env.MFV_EXPECT)
    })
})

test('0.56 • delayed, missing and silent native handshake',async t=>{
    const {PassThrough}=require('node:stream')
    const {EventEmitter}=require('node:events')
    const child=require('node:child_process')
    const {outputFiles}=buildSync({entryPoints:['src/Native.ts'],bundle:true,platform:'node',write:false,
        define:{MFV_TARGET:JSON.stringify(process.platform+'-'+process.arch)}})
    const mod={exports:{}}
    let pipe,delay=2700
    const spawn=()=>{
        pipe=Object.assign(new EventEmitter(),{stdin:new PassThrough(),stdout:new PassThrough(),kill(){this.killed=true}})
        if(delay<0)process.nextTick(()=>pipe.emit('error',Error('ENOENT')))
        else if(delay)setTimeout(()=>pipe.stdout.write('MFV1'),delay)
        return pipe
    }
    new Function('module','require','__dirname',outputFiles[0].text)(mod,id=>id==='node:child_process'?{...child,spawn}:require(id),__dirname)
    const {Native}=mod.exports
    for(delay of [-1,2700,0]){
        const start=performance.now()
        if(delay===2700)(await Native.open()).close()
        else await assert.rejects(Native.open(),delay===0?/MFV_HANDSHAKE_TIMEOUT/:/indisponible/)
        const dt=performance.now()-start
        t.diagnostic('handshake '+delay+' ms -> '+dt.toFixed(2)+' ms')
        assert.ok(pipe.killed)
        if(delay>=0)assert.ok(dt>=(delay||5000)-10)
    }
})

test('0.56 • mixed history compacts with the typed opcode and restores on exit',async t=>{
    const s=new (bundle('RustSession').RustSession)(true)
    t.after(()=>s.dispose())
    await s.call('run','v=[1 2]; name="HZ";')
    for(let i=0;i<130;i++)await s.call('run','v=v+1;')
    assert.equal(s.journal.entries[0].operation,'restoreCheckpoint')
    await s.worker.terminate()
    assert.equal((await s.call('run','disp(v(1)+strlength(name))')).text.trim(),'133')
})

test('plot3 packed projection preserves segment bounds and original extrema',()=>{
    const {packedEnd,chordEnd}=bundle('Projection')
    let seed=62
    const random=()=>((seed=Math.imul(seed,1664525)+1013904223>>>0)/4294967296)
    for(const scale of [0,.001,.1,1,20]){
        const points=Array.from({length:1031},(_,i)=>({x:i/3+random()*scale,y:Math.sin(i/23)+random()*scale}))
        points[57]={...points[54]}
        points[884].y+=10
        const xy=new Float64Array(points.flatMap(p=>[p.x,p.y]))
        for(let i=0;i<points.length-1;i++)
            assert.equal(packedEnd(xy,i,.18),chordEnd(points,i,.18))
    }
})
test('scope keys follow visible samples, stable ties and explicit interval bounds',()=>{
    const {sampleKey}=bundle('ScopeKeys')
    const values=[0,5,3,5,1,99]
    assert.equal(sampleKey('h',2,1,4,values),1)
    assert.equal(sampleKey('b',2,1,4,values),4)
    assert.equal(sampleKey('arrowleft',1,1,4,values),1)
    assert.equal(sampleKey('end',1,1,4,values),4)
    assert.equal(sampleKey('pagedown',2,2,2,values),2)
    const peaks=[0,5,5,4,0,2,1,6]
    assert.equal(sampleKey('n',0,0,7,peaks),1)
    assert.equal(sampleKey('n',1,0,7,peaks),5)
    assert.equal(sampleKey('p',5,0,7,peaks),1)
    assert.equal(sampleKey('n',5,0,7,peaks),5)
    assert.equal(sampleKey('p',5,1,7,peaks),5)
    assert.equal(sampleKey('x',2,1,4,values),undefined)
})

test('0.63 • offline reference metadata stays tied to the reviewed parity scripts',()=>{
    const {referenceFor,exampleNames}=bundle('ReferenceExamples')
    const names=new Set()
    for(const file of ['index062_cases.m','calcul062_cases.m','library063_cases.m','library064_cases.m','library065_cases.m','diagonals065_cases.m','toolbox065_cases.m']){
        const code=require('node:fs').readFileSync(require('node:path').resolve(__dirname,'../../test/parity',file),'utf8')
        for(const m of code.matchAll(/^(?:\w+|\[[\w,]+\])\s*=\s*(\w+)\(/gm))names.add(m[1])
    }
    assert.equal(exampleNames.length,336)
    for(const key of exampleNames){
        assert.ok(names.has(key),key)
        const {url,example}=referenceFor(key)
        assert.match(url,/^https:\/\/www\.mathworks\.com\/help\/[a-z0-9_-]+\/[a-z0-9_./-]+\.html$/i)
        assert.ok(!url.includes('..'))
        assert.ok(example.startsWith(key+'('))
    }
    for(const key of ['constructor','__proto__','unresolved062','SIN'])assert.equal(referenceFor(key),undefined)
})

test('0.65 • recovery policy isolates transfers, refuses unknown frames and bounds replay',async()=>{
    const {RecoveryJournal}=bundle('SessionPolicy')
    const j=new RecoveryJournal()
    const input=Uint8Array.of(1,2,3)
    const saved=j.capture(input)
    input.fill(0)
    j.commit('putMatrix',saved)
    assert.deepEqual([...j.entries[0].data],[1,2,3])
    for(let i=1;i<128;i++)j.commit('run','x='+i+';')
    assert.ok(j.due())
    await j.compact(async()=>{throw Error('offline')})
    await j.compact(async()=>Buffer.from('MFVS0009????'))
    assert.equal(j.entries.length,128)
    for(const v of ['2','3','4']){
        await j.compact(async()=>Buffer.from('MFVS000'+v+'data'))
        assert.equal(j.entries.length,1)
        assert.equal(j.entries[0].operation,'restoreCheckpoint')
    }
    for(let i=0;i<512;i++)j.commit('run','v='+i+';')
    assert.equal(j.replayable,false)
    j.commit('run','clear;')
    assert.equal(j.replayable,true)
    assert.equal(j.entries.length,0)
})
