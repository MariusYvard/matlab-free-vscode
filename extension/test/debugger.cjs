const test=require('node:test')
const assert=require('node:assert/strict')
const {buildSync}=require('esbuild')
const path=require('node:path')
const {EventEmitter}=require('node:events')
const file=path.resolve('script.m')
function setup(source){
    const doc={fileName:file,version:1,getText:()=>source,uri:{scheme:'file',fsPath:file}}
    const host={
        env:{language:'en'},Uri:{file:()=>doc.uri,joinPath:()=>({})},
        workspace:{isTrusted:true,openTextDocument:async()=>doc,fs:{stat:async()=>{throw Error()}}},
        EventEmitter:class extends EventEmitter{
            fire(x){this.emit('message',x)}
            event=listener=>this.on('message',listener)
            dispose(){this.removeAllListeners()}
        }
    }
    const mod={exports:{}}
    const code=buildSync({entryPoints:['src/Debugger.ts'],platform:'node',bundle:true,external:['vscode'],write:false}).outputFiles[0].text
    new Function('module','require','__dirname',code)(mod,k=>k==='vscode'?host:require(k),path.resolve(process.env.MFV_TEST_OUT||'out'))
    const {plan,ScriptDebugger}=mod.exports
    const dap=new ScriptDebugger(),events=[]
    dap.onDidSendMessage(e=>events.push(e))
    let seq=0
    const request=async(command,args={})=>{
        const id=++seq
        await dap.handleMessage({command,seq:id,arguments:args})
        const r=events.find(e=>e.request_seq===id)
        assert.ok(r,command)
        return r
    }
    const send=async(...args)=>{
        const r=await request(...args)
        assert.equal(r.success,true,r.message)
        return r.body
    }
    return {plan,dap,events,doc,send,request}
}
test('Debug boundaries respect continuations, comments, indexed end and nested blocks',t=>{
    const {plan,dap}=setup('')
    t.after(()=>dap.dispose())
    assert.deepEqual(plan('\ufeff%% A\n%{\nz=1;\n%}\nA=[1 2; 3 4];\nx=A(end) + ...\n 2;\nif x>1\nfor j=1:2\nx=x+j;\nend\nend\ns="end; %";').steps.map(s=>s.line).filter(Boolean),[5,6,8,9,10,13])
    assert.deepEqual(plan('for i=1:4\nif i==2, break, end\ndisp(i)\nend').steps.map(s=>s.line),[1])
    for(const text of ['if 1\nx=1','x=(1;','function out=f()\nout=2;\nend','z=1;\nreturn','% comment','%{\nx=1'])assert.throws(()=>plan(text))
})
test('Inline adapter stops before execution, inspects real Rust variables and continues exactly once',async t=>{
    const {dap,events,send,request}=setup('% init\nx=1;\nfor j=1:3\nx=x+1;\nend\nA=[x 2;3 4];\ndisp(x)')
    t.after(()=>dap.dispose())
    await send('initialize')
    await send('launch',{program:file})
    const lines=[3,4,7]
    const b=await send('setBreakpoints',{source:{path:file},breakpoints:lines.map(line=>({line}))})
    assert.deepEqual(b.breakpoints.map(b=>b.verified),[true,true,true])
    await send('configurationDone')
    const line=async()=>(await send('stackTrace')).stackFrames[0].line
    assert.equal(await line(),2)
    await send('continue')
    assert.equal(await line(),3)
    assert.equal((await send('evaluate',{expression:'x'})).result,'1')
    assert.equal((await request('evaluate',{expression:'x=7'})).success,false)
    await send('next')
    for(let i=1;i<=3;i++){
        assert.equal(await line(),4)
        assert.equal((await send('evaluate',{expression:'j'})).result,String(i))
        assert.equal((await send('evaluate',{expression:'x'})).result,String(i))
        await send('next')
        if(i!==3){
            assert.equal(await line(),3)
            await send('next')
        }
    }
    assert.equal(await line(),6)
    assert.equal((await send('evaluate',{expression:'x'})).result,'4')
    await send('continue')
    assert.equal(await line(),7)
    const vars=(await send('variables',{variablesReference:1})).variables
    assert.match(vars.find(v=>v.name==='A').value,/^\[4 2; 3 4\]/)
    await send('continue')
    assert.deepEqual(events.filter(e=>e.event==='output').map(e=>e.body.output),['4\n'])
    assert.equal(events.at(-1).event,'terminated')
})
test('Debug aborts on source edits, rejects unsupported code and reports runtime errors',async t=>{
    for(const edited of [true,false]){
        const {doc,send,dap,events}=setup('x=1;\ny=missing046;')
        t.after(()=>dap.dispose())
        await send('launch',{program:file})
        await send('configurationDone')
        if(edited)doc.version++
        await send('continue')
        assert.equal(events.at(-1).body.reason,'exception')
        assert.equal((await send('stackTrace')).stackFrames[0].line,edited?1:2)
        await send('disconnect')
    }
    const {request,dap}=setup('return')
    t.after(()=>dap.dispose())
    assert.equal((await request('launch',{program:file})).success,false)
})

test('Trailing local functions execute only on demand',async t=>{
    const {dap,events,send}=setup('x=4;\ny=plusone(x);\ndisp(y)\nfunction y=plusone(x)\ny=x+1;\nend')
    t.after(()=>dap.dispose())
    await send('launch',{program:file})
    await send('configurationDone')
    await send('continue')
    assert.deepEqual(events.filter(e=>e.event==='output').map(e=>e.body.output),['5\n'])
    assert.equal(events.at(-1).event,'terminated')
})

async function stopInside(t,source,lines){
    const {dap,events,send}=setup(source)
    t.after(()=>dap.dispose())
    await send('launch',{program:file})
    const {breakpoints}=await send('setBreakpoints',{source:{path:file},breakpoints:lines.map(line=>({line}))})
    assert.deepEqual(breakpoints.map(b=>b.verified),lines.map(()=>true))
    await send('configurationDone')
    return {
        events,send,
        output:()=>events.filter(e=>e.event==='output').map(e=>e.body.output),
        async next(line,command='continue'){
            await send(command)
            assert.notEqual(events.at(-1).body?.reason,'exception',events.at(-1).body?.description)
            if(line===undefined)assert.equal(events.at(-1).event,'terminated')
            else assert.equal((await send('stackTrace')).stackFrames[0]?.line,line)
        },
        value:async expression=>(await send('evaluate',{expression})).result
    }
}

test('Breakpoints follow actual branches, skip continue and retain the original range',async t=>{
    const d=await stopInside(t,`total=0;
limit=4;
for k=1:limit % evaluate once
    limit=0;
    if k==2
        continue
    elseif k==5
        disp(999)
    else
        total=total+k;
    end
end
disp(total)`,[8,10])
    for(const [k,total] of [[1,0],[3,1],[4,4]]){
        await d.next(10)
        assert.equal(await d.value('k'),String(k))
        assert.equal(await d.value('total'),String(total))
        const vars=(await d.send('variables',{variablesReference:1})).variables
        assert.deepEqual(vars.map(v=>v.name).sort(),['k','limit','total'])
    }
    await d.next()
    assert.deepEqual(d.output(),['8\n'])
})

test('Nested loops handle break, elseif and re-entry without replay or hidden output',async t=>{
    const d=await stopInside(t,`n=0;
while n<2
    n=n+1;
    for k=4:-1:1
        if k==3
            break
        elseif k==4
            disp(k)
        else
            disp(999)
        end
    end
    disp(n)
end
disp(99)`,[8,10,13])
    for(const n of [1,2]){
        await d.next(8)
        assert.equal(await d.value('n'),String(n))
        await d.next(13)
        assert.equal(await d.value('k'),'3')
    }
    await d.next()
    assert.deepEqual(d.output(),['4\n','1\n','4\n','2\n','99\n'])
})

test('Step into while then resume without restarting an active loop',async t=>{
    const d=await stopInside(t,`n=0;
while n<4
    n=n+1;
    if n==2
        break;
    end
end
disp(n)`,[])
    await d.next(2,'next')
    await d.next(3,'next')
    await d.next(4,'next')
    await d.next(2,'next')
    await d.next()
    assert.deepEqual(d.output(),['2\n'])
})

test('Complex row iterators survive clearvars and keep binary precision',async t=>{
    const d=await stopInside(t,`for z=[1+2i 2.123456789012345]
    clearvars
end
disp(1)`,[2])
    await d.next(2)
    assert.equal(await d.value('z'),'1+2i')
    await d.next(2)
    assert.equal(await d.value('z'),'2.123456789012345')
    await d.next()
    assert.deepEqual(d.output(),['1\n'])
})

test('Invalid row iterator fails on its header with no private variable visible',async t=>{
    const {events,send}=await stopInside(t,'x=1;\nfor j=[1;2]\ndisp(j)\nend',[3])
    await send('continue')
    assert.equal(events.at(-1).body.reason,'exception')
    assert.equal((await send('stackTrace')).stackFrames[0].line,2)
    assert.deepEqual((await send('variables',{variablesReference:1})).variables.map(v=>v.name),['x'])
})
