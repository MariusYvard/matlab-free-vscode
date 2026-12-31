'use strict'
const test=require('node:test')
const assert=require('node:assert/strict')
const {buildSync}=require('esbuild')
const path=require('node:path')
const out=path.resolve(process.env.MFV_TEST_OUT||path.join(__dirname,'../out'))
function load(name,vscode){
    const code=buildSync({entryPoints:[require.resolve('../src/'+name+'.ts')],external:['vscode'],
        platform:'node',bundle:true,write:false}).outputFiles[0].text
    const mod={exports:{}}
    new Function('module','require','__dirname',code)(mod,id=>id==='vscode'?vscode:require(id),out)
    return mod.exports
}

test('A numeric matrix may have row separators but cannot read free or shadowed names',()=>{
    const {closedAssignments,closedDisplay}=load('Repeat')
    const vars=['a','b'].map(name=>({name}))
    for(const src of ['a=sin([1 2;3 4]);','a=[1,2;3,4];b=mtimes(a,a);','a=single([1 2;3 4]);'])
        assert.equal(closedAssignments(src,vars),true,src)
    for(const src of ['a=sin([a 1;2 3]);','a=[1 2; other(3) 4];','a=sin([1 2;3 4]);b=b+1;',
        'a=rand(2);','a=[1 2; 3 4]; clear a;','a=sin([1;2);','a=[1,2],b=1;','a=foo(1);',
        'a=sin([1 2;3 4]);b=other(a);','a=sin([1;2]);sin=2;'])
        assert.equal(closedAssignments(src,vars),false,src)
    assert.equal(closedAssignments('a=sin([1 2;3 4]);',[...vars,{name:'sin'}]),false)
    assert.equal(closedDisplay("a=[1;2];disp('résultat')",vars),true)
    for(const src of ["a=a+1;disp('done')","a=1;disp('abc'+other)","a=1;disp('a');clear;"])
        assert.equal(closedDisplay(src,vars),false,src)
})

test('Matrix repeats return independent reports and cannot survive an edit or a function shadow',async t=>{
    const {RustSession}=load('RustSession')
    const s=new RustSession(true)
    t.after(()=>s.dispose())
    const run=source=>s.project(source,async()=>undefined,true)
    const src='x=sin([1 2; 3 4]);'
    assert.equal((await run(src)).vars.length,1)
    const x=await run(src)
    assert.equal(s.literals?.eligible,true)
    x.vars[0].name='changed';x.plots.push({});x.text='invented'
    const copy=await run(src)
    assert.deepEqual([copy.vars[0].name,copy.text,copy.plots.length],['x','',0])
    await run('x=123;')
    await run(src)
    assert.ok(Math.abs((await s.getMatrix('x')).real[1]-Math.sin(3))<1e-14)
    await run('sin=[6 7 8 9];')
    await run(src)
    await run(src)
    assert.deepEqual(Array.from((await s.getMatrix('x')).real),[6,8,7,9])
    assert.notEqual(s.literals?.eligible,true)
    await run('clear; n=0;')
    for(let i=1;i<=5;i++){
        const reply=await run("n=n+1;disp('same');")
        assert.equal(reply.text.trim(),'same')
        assert.equal((await s.getMatrix('n')).real[0],i)
    }
})

test('Repeated delta reports keep the workspace live across queued writes and rollback',async t=>{
    const {RustSession}=load('RustSession')
    const s=new RustSession(true)
    t.after(()=>s.dispose())
    const run=source=>s.call('run',source)
    await run('a=ones(2);')
    const replies=await Promise.all(Array.from({length:8},()=>run('a=a+1;')))
    for(const report of replies){
        assert.equal(report.vars[0].name,'a')
        report.vars[0].name='changed'
        report.vars.length=0
    }
    await assert.rejects(run('a=0; assert(0);'))
    assert.equal((await run('a=a+1;')).vars[0].name,'a')
    assert.deepEqual(Array.from((await s.getMatrix('a')).real),[10,10,10,10])
})

test('The compact summary owns its bytes across buffer reuse and UTF-8 changes',()=>{
    const {SummaryText}=load('Core')
    const saved=new SummaryText()
    const a=JSON.stringify({text:'',plots:[],vars:[{name:'a',size:'2 × 1'}]})
    const b=a.replace('"a"','"b"')
    const buf=Buffer.from(a)
    assert.equal(saved.decode(buf),a)
    buf.write(b)
    assert.equal(saved.decode(buf),b)
    assert.equal(saved.decode(Buffer.from(a)),a)
    assert.equal(saved.decode(Buffer.from('é'.repeat(5000))),'é'.repeat(5000))
    assert.equal(saved.decode(Buffer.from(a)),a)
})

test('Selection text follows the current range and document version, including empty lines',()=>{
    const {selectedSource}=load('Selection')
    let reads=0,text='a=10; b=20;'
    const doc={version:1,lineAt(){reads++;return {text}},getText(sel){reads++;return text.slice(sel.start.character,sel.end.character)}}
    const pos=character=>({line:0,character})
    const range=(i,j)=>({start:pos(i),end:pos(j),isEmpty:i===j,active:pos(j)})
    assert.equal(selectedSource(doc,range(0,5)),'a=10;')
    assert.equal(selectedSource(doc,range(0,5)),'a=10;')
    assert.equal(reads,1)
    assert.equal(selectedSource(doc,range(6,11)),'b=20;')
    assert.equal(selectedSource(doc,range(1,1)),text)
    assert.equal(selectedSource(doc,range(5,5)),text)
    assert.equal(reads,3)
    doc.version++
    text='a=52; b=33;'
    assert.equal(selectedSource(doc,range(0,5)),'a=52;')
    text=''
    doc.version++
    assert.equal(selectedSource(doc,range(0,0)),'')
})

test('A changed line after repeated output drains in order, at most once per 16 ms',t=>{
    const writes=[]
    const {RustTools}=load('RustTools',{window:{createOutputChannel:()=>({append:x=>writes.push(x),dispose(){}})}})
    t.mock.timers.enable({apis:['setTimeout']})
    t.mock.method(performance,'now',()=>0)
    const tools=new RustTools()
    try{
        for(const x of ['a','a','a','b'])tools.write(x)
        assert.deepEqual(writes,['a','aab'])
        for(const x of ['b','b','c'])tools.write(x)
        assert.equal(writes.length,2)
        t.mock.timers.tick(8)
        assert.equal(writes.join(''),'aaabbbc')
    }finally{tools.dispose()}
})

test('Region statistics preserve column order, ignore nonfinite entries and scale the RMS',()=>{
    const {regionStats}=load('ScientificInspection')
    const a=regionStats(Float64Array.of(0,0,0,0,3,NaN,0,4,Infinity),3,1,2,1,2)
    assert.deepEqual([a.n,a.lo,a.mean,a.hi],[2,3,3.5,4])
    assert.ok(Math.abs(a.rms-Math.sqrt(12.5))<1e-14)
    for(const v of [0,1e-250,1e250,Number.MAX_VALUE]){
        assert.equal(regionStats([v,-v],2,0,1,0,0).rms,v)
    }
    assert.ok(Number.isNaN(regionStats([NaN],1,0,0,0,0).rms))
})

test('Scatter painting preserves the original probes and exact depth ties after panning',()=>{
    const {CloudOrder}=load('Projection')
    const cloud=new CloudOrder()
    const points=Array.from({length:2400},(_,i)=>({depth:Math.sin(i%71),index:i}))
    const mask=Uint8Array.from(points,p=>+(p.index%3!==0))
    for(const codes of [undefined,mask,undefined,new Uint8Array(2400).fill(1),undefined]){
        const expected=points.filter((_,i)=>!codes?.[i]).sort((a,b)=>b.depth-a.depth)
        assert.deepEqual(cloud.paint(points,codes).map(p=>p.k),expected.map(p=>p.index))
        points.forEach((p,i)=>{assert.equal(p.index,i);p.depth=-p.depth})
    }
})
