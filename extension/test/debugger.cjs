const test=require('node:test')
const assert=require('node:assert/strict')
const {buildSync}=require('esbuild')
const path=require('node:path')
const {EventEmitter}=require('node:events')
const file=path.resolve('script.m')
test('0.58 • disconnect, repeated disposal and late messages never emit twice',async()=>{
    for(let i=0;i<3;i++){
        const {dap,events,send}=setup('a=42;')
        await send('initialize')
        await send('launch',{program:file,stopOnEntry:true})
        await send('configurationDone')
        await send('disconnect')
        assert.equal(events.filter(x=>x.event==='terminated').length,1)
        const n=events.length
        dap.dispose()
        dap.dispose()
        await dap.handleMessage({command:'threads',seq:50})
        assert.equal(events.length,n)
    }
})
function setup(source,neighbor){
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
    if(neighbor){
        host.FileType={File:1}
        const uri=fsPath=>({scheme:'file',fsPath,toString:()=>fsPath})
        doc.uri=uri(file)
        const sibling={fileName:path.resolve('helper048.m'),uri:uri(path.resolve('helper048.m')),version:1,getText:()=>neighbor}
        host.Uri.joinPath=(u,...parts)=>uri(path.resolve(u.fsPath,...parts))
        host.workspace.openTextDocument=async u=>u.fsPath===file?doc:sibling
        host.workspace.textDocuments=[doc,sibling]
        host.workspace.fs.stat=async u=>{
            if(u.fsPath!==sibling.fileName)throw Error('missing')
            return {type:1,size:neighbor.length}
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
    return {plan,dap,events,doc,send,request,host}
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
test('F11, frame-local values and step out follow the documented demo',async t=>{
    const d=await stopInside(t,require('fs').readFileSync('../examples/debug048.m','utf8'),[])
    await d.next(2,'next')
    await d.next(6,'stepIn')
    const {stackFrames}=await d.send('stackTrace')
    assert.deepEqual(stackFrames.map(f=>[f.name,f.line]),[['scale048',6],['script.m',2]])
    const id=stackFrames[0].id
    assert.notEqual(id,1)
    assert.equal((await d.send('stackTrace',{startFrame:1,levels:1})).stackFrames[0].line,2)
    assert.equal((await d.send('scopes',{frameId:id})).scopes[0].variablesReference,id)
    assert.equal((await d.send('variables',{variablesReference:id})).variables.length,2)
    assert.equal(await d.value('gain'),'7')
    assert.equal((await d.send('evaluate',{frameId:1,expression:'x'})).result,'6')
    await d.next(7,'next')
    assert.equal(await d.value('product'),'42')
    await d.next(3,'stepOut')
    assert.equal(await d.value('y'),'42')
    assert.deepEqual((await d.send('variables',{variablesReference:id})).variables,[])
    assert.equal((await d.send('stackTrace')).totalFrames,1)
    await d.next()
    assert.deepEqual(d.output(),['42\n'])
})

test('F5 enters a local function invoked in a loop and never repeats output',async t=>{
    const d=await stopInside(t,['x=2;','for k=1:2','    x=twice(x);','end','disp(x)',
        'function y=twice(x)','    disp(x)','    x=2*x;','    y=x;','end'].join('\n'),[9])
    for(const input of [2,4]){
        await d.next(9)
        assert.equal(await d.value('x'),String(input*2))
        assert.equal((await d.send('evaluate',{expression:'x',frameId:1})).result,String(input))
        assert.equal((await d.send('stackTrace')).stackFrames[1].line,3)
    }
    await d.next()
    assert.deepEqual(d.output(),['2\n','4\n','8\n'])
})

test('Nested local frames preserve matrix precision and resume past the outer call',async t=>{
    const d=await stopInside(t,['x=[1+2i 2.123456789012345];','a=outer(x);','disp(1)',
        'function y=outer(v)','y=inner(v);','end','function y=inner(x)','y=x;','end'].join('\n'),[8])
    await d.next(8)
    assert.deepEqual((await d.send('stackTrace')).stackFrames.map(x=>x.line),[8,5,2])
    await d.next(3,'stepOut')
    assert.match(await d.value('a'),/1\+2i 2.123456789012345/)
    await d.next()
    assert.deepEqual(d.output(),['1\n'])
})

test('Unsupported signatures and expression arguments retain ordinary Rust execution',async t=>{
    const d=await stopInside(t,['x=4;','y=increment(x+1);','z=optional(y);','disp(z)',
        'function y=increment(x)','y=x+1;','end','function y=optional(x)','y=x+nargin;','end'].join('\n'),[])
    await d.next(2,'next')
    await d.next(3,'stepIn')
    await d.next(4,'stepIn')
    await d.next()
    assert.deepEqual(d.output(),['7\n'])
})

test('A failure in a child frame leaves the caller untouched, with no replay',async t=>{
    const d=await stopInside(t,['x=4;','x=fail048(x);','disp(x)','function y=fail048(x)',
        'disp(999)','y=missing048;','end'].join('\n'),[5])
    await d.next(5)
    await d.send('continue')
    assert.equal(d.events.at(-1).body.reason,'exception')
    assert.deepEqual((await d.send('stackTrace')).stackFrames.map(x=>x.line),[6,2])
    const info=await d.send('exceptionInfo',{threadId:1})
    assert.equal(info.breakMode,'always')
    assert.ok(info.details.stackTrace.includes(file+':6)'))
    assert.ok(info.details.stackTrace.includes(file+':2)'))
    assert.equal((await d.send('evaluate',{expression:'x',frameId:1})).result,'4')
    await d.next()
    assert.equal(d.output().filter(s=>s==='999\n').length,1)
})
test('F11 and F5 use the sibling actually requested by Rust with the correct source location',async t=>{
    for(const mode of ['stepIn','continue']){
        const {send,events,dap}=setup('x=5;\ny=helper048(x);\ndisp(y)','function y=helper048(v)\ny=v+1;\nend')
        t.after(()=>dap.dispose())
        await send('launch',{program:file})
        const source={path:path.resolve('helper048.m')}
        if(mode==='continue'){
            const b=await send('setBreakpoints',{source,breakpoints:[{line:2}]})
            assert.equal(b.breakpoints[0].verified,true)
        }
        await send('configurationDone')
        await send('next')
        await send(mode)
        assert.notEqual(events.at(-1).body?.reason,'exception',events.at(-1).body?.description)
        const frames=(await send('stackTrace')).stackFrames
        assert.deepEqual(frames.map(f=>[f.source.path,f.line]),[[source.path,2],[file,2]])
        await send('stepOut')
        assert.equal((await send('evaluate',{expression:'y'})).result,'6')
        await send('continue')
        assert.deepEqual(events.filter(e=>e.event==='output').map(e=>e.body.output),['6\n'])
    }
})

test('Conditional stop, F11 and multiple return values follow debug049.m',async t=>{
    const {dap,events,send}=setup(require('fs').readFileSync('../examples/debug049.m','utf8'))
    t.after(()=>dap.dispose())
    assert.equal((await send('initialize')).supportsConditionalBreakpoints,true)
    await send('launch',{program:file})
    const set=await send('setBreakpoints',{source:{path:file},breakpoints:[{line:3,condition:'k == 2'}]})
    assert.equal(set.breakpoints[0].verified,true)
    await send('configurationDone')
    const line=async n=>assert.equal((await send('stackTrace')).stackFrames[0]?.line,n,events.at(-1).body?.description)
    await send('continue')
    await line(3)
    assert.equal((await send('evaluate',{expression:'k'})).result,'2')
    await send('stepIn')
    await line(9)
    assert.equal((await send('evaluate',{expression:'y'})).result,'2')
    await send('stepOut')
    await line(4)
    const {variables}=await send('variables',{variablesReference:1})
    assert.deepEqual(variables.map(v=>v.name).sort(),['base','gap','k','total'])
    assert.equal((await send('evaluate',{expression:'total'})).result,'12')
    assert.equal((await send('evaluate',{expression:'gap'})).result,'8')
    await send('continue')
    assert.equal(events.at(-1).event,'terminated')
    assert.deepEqual(events.filter(e=>e.event==='output').map(e=>e.body.output),['11\n','9\n','12\n','8\n','13\n','7\n'])
})

test('Conditional breakpoints are read-only and short-circuit unknown operands',async t=>{
    const {dap,events,send}=setup('x=0;\nfor k=1:4\nx=x+k;\nend\ndisp(x)')
    t.after(()=>dap.dispose())
    await send('launch',{program:file,stopOnEntry:false})
    const broken=['x=7','system(1)','x(1,)','x;disp(9)','x===2','x.y','x > 1 % ok','1e999','()','x ==','x'.repeat(257),'~'.repeat(65)+'x']
    const source={path:file}
    const {breakpoints}=await send('setBreakpoints',{source,breakpoints:[
        ...broken.map(condition=>({line:3,condition})),{line:3,logMessage:'msg {x=2}'},{line:3,hitCondition:'5.1'}
    ]})
    assert.ok(breakpoints.every(b=>!b.verified&&b.message))
    await send('setBreakpoints',{source,breakpoints:[
        {line:1,condition:'0 && absent'},
        {line:3,condition:'k == 3 && (x + 2 * k >= 9e0 || absent)'}
    ]})
    await send('configurationDone')
    assert.equal(events.at(-1).body.reason,'breakpoint')
    assert.equal((await send('evaluate',{expression:'x'})).result,'3')
    await send('setBreakpoints',{source,breakpoints:[]})
    await send('continue')
    assert.deepEqual(events.filter(e=>e.event==='output').map(e=>e.body.output),['10\n'])
})

test('Read-only indexing, watches, paged children, hit counts and logpoints',async t=>{
    const {dap,events,request,send}=setup('A=[1 2; 3 4];\nx=0;\nfor k=1:4\nx=x+k;\ndisp(x)\nend')
    t.after(()=>dap.dispose())
    const caps=await send('initialize')
    assert.ok(caps.supportsLogPoints&&caps.supportsHitConditionalBreakpoints)
    await send('launch',{program:file})
    const points=await send('setBreakpoints',{source:{path:file},breakpoints:[
        {line:4,logMessage:'k={k} A={A(k)}',hitCondition:'%2'},
        {line:5,hitCondition:'3',condition:'A(k)==A(1,2) && x(1)==6'}
    ]})
    assert.deepEqual(points.breakpoints.map(b=>b.verified),[true,true])
    await send('configurationDone')
    await send('continue')
    assert.equal(events.at(-1).body.reason,'breakpoint')
    assert.equal((await send('evaluate',{expression:'A(2, k-1) + A(2)'})).result,'7')
    for(const expression of ['A(0)','A(1.5)','A(3,1)','A(5)','A(1)=20','sin(1)','A(1:2)','A(1,1,1)'])
        assert.equal((await request('evaluate',{expression})).success,false,expression)
    const {variablesReference,indexedVariables}=await send('evaluate',{expression:'A'})
    assert.equal(indexedVariables,4)
    const page=await send('variables',{variablesReference,start:1,count:2})
    assert.deepEqual(page.variables.map(v=>[v.evaluateName,v.value]),[['A(2,1)','3'],['A(1,2)','2']])
    await send('continue')
    assert.equal(events.at(-1).event,'terminated')
    assert.deepEqual(events.filter(e=>e.body?.category==='console').map(e=>e.body.output),['k=2 A=3\n','k=4 A=4\n'])
    assert.deepEqual(events.filter(e=>e.body?.category==='stdout').map(e=>e.body.output),['1\n','3\n','6\n','10\n'])
})

test('Qualified and private calls stop only at the resolved file, even with a public homonym',async t=>{
    for(const [name,target] of [['pkg.tools.twice','+pkg/+tools/twice.m'],['twice','private/twice.m']]){
        const {doc,dap,host,events,send}=setup('x=4;\ny='+name+'(x);\ndisp(y)')
        t.after(()=>dap.dispose())
        const uri=fsPath=>({scheme:'file',fsPath,toString:()=>fsPath})
        doc.uri=uri(file)
        const helper=(f,s)=>({uri:uri(path.resolve(f)),fileName:path.resolve(f),version:1,
            getText:()=>'function y=twice(x)\ny=x*'+s+';\nend'})
        const actual=helper(target,2),shadow=helper('twice.m',5)
        const docs=[doc,actual,shadow]
        host.FileType={File:1,Directory:2}
        host.Uri.joinPath=(u,...parts)=>uri(path.resolve(u.fsPath,...parts))
        Object.assign(host.workspace,{textDocuments:docs,getWorkspaceFolder:()=>({uri:uri(path.resolve('.'))}),
            getConfiguration:()=>({get:()=>[]}),openTextDocument:async u=>docs.find(d=>d.fileName===u.fsPath)})
        host.workspace.fs.stat=async u=>{
            if(actual.fileName.startsWith(u.fsPath+path.sep))return {type:2}
            const d=docs.find(d=>d.fileName===u.fsPath)
            if(!d)throw Error('missing')
            return {type:1,size:d.getText().length}
        }
        await send('launch',{program:file})
        const set=f=>send('setBreakpoints',{source:{path:f.fileName},breakpoints:[{line:2}]})
        if(name==='twice')assert.equal((await set(shadow)).breakpoints[0].verified,false)
        assert.equal((await set(actual)).breakpoints[0].verified,true)
        await send('configurationDone')
        await send('continue')
        assert.equal(events.at(-1).body?.reason,'breakpoint',events.at(-1).body?.description)
        const {stackFrames}=await send('stackTrace')
        assert.deepEqual(stackFrames.map(f=>[f.source.path,f.line]),[[actual.fileName,2],[file,2]])
        assert.equal(stackFrames[0].name,name)
        await send('stepOut')
        assert.equal((await send('evaluate',{expression:'y'})).result,'8')
        await send('continue')
        assert.equal(events.at(-1).event,'terminated')
    }
})

test('0.51 locations preserve active conditions, end follows each axis and watches inspect rectangles',async t=>{
    const {dap,events,request,send}=setup('A=[1 2 3; 4 5 6];\n% comment\nfor k=1:4\n    x=k;\nend\ndisp(x)')
    t.after(()=>dap.dispose())
    assert.equal((await send('initialize')).supportsBreakpointLocationsRequest,true)
    await send('launch',{program:file})
    const source={path:file}
    const condition='mod(k,2)==0 && abs(A(end,end-1)-A(end)-1)==2'
    assert.ok((await send('setBreakpoints',{source,breakpoints:[{line:4,condition}]})).breakpoints[0].verified)
    const locations=await send('breakpointLocations',{source,line:2,endLine:5})
    assert.deepEqual(locations.breakpoints.map(p=>p.line),[3,4])
    await send('configurationDone')
    await send('continue')
    assert.equal(events.at(-1).body.reason,'breakpoint')
    const value=async expression=>(await send('evaluate',{expression})).result
    assert.equal(await value('k'),'2')
    assert.equal(await value('size(A,1)*size(A,2)==numel(A)'),'1')
    assert.equal(await value('length(A)'),'3')
    assert.equal(await value('A(end-1)'),'3')
    assert.equal(await value('A(A(1,1),end)'),'3')
    assert.equal(await value('A(:, 2:3)'),'[2 3; 5 6]')
    assert.equal(await value('A(2,:)'),'[4 5 6]')
    assert.equal(await value('mod(-5,3)'),'1')
    for(const expression of ['end','A(end+1)','A(1:3,:)','A(:,3:1)','A(1:2,0)','A(:,:) = 1','size(A,3)','mod(1.2,2)'])
        assert.equal((await request('evaluate',{expression})).success,false,expression)
    await send('continue')
    assert.equal(await value('k'),'4')
    await send('continue')
    assert.equal(events.at(-1).event,'terminated')
})

test('0.51 shadowed helpers are matrix indexing and oversized selections are refused',async t=>{
    const {dap,request,send}=setup('A=ones(12,12);\nabs=[11 12];\ndisp(A(1))')
    t.after(()=>dap.dispose())
    await send('launch',{program:file})
    await send('configurationDone')
    await send('next')
    await send('next')
    assert.equal((await send('evaluate',{expression:'abs(2)'})).result,'12')
    assert.equal((await request('evaluate',{expression:'A(:,:)'})).success,false)
    assert.equal((await send('evaluate',{expression:'numel(A)'})).result,'144')
})

test('Unsupported scalar conditions warn once and never halt or alter the script',async t=>{
    const {dap,events,send}=setup('A=[1 2];\nfor k=1:4\ndisp(k)\nend')
    t.after(()=>dap.dispose())
    await send('launch',{program:file})
    await send('setBreakpoints',{source:{path:file},breakpoints:[{line:3,condition:'A > 1'}]})
    await send('configurationDone')
    await send('continue')
    assert.equal(events.at(-1).event,'terminated')
    assert.equal(events.filter(e=>e.body?.category==='console').length,1)
    assert.deepEqual(events.filter(e=>e.body?.category==='stdout').map(e=>e.body.output),['1\n','2\n','3\n','4\n'])
})

test('Sibling conditional breakpoint uses local arguments and preserves ignored and complex outputs',async t=>{
    const {dap,events,send}=setup('x=2;\n[a,~,z]=helper048(x);\ndisp(a)',
        'function [p,q,r]=helper048(x)\np=x+1;\nq=x-1;\nr=[x+3i x];\nend')
    t.after(()=>dap.dispose())
    await send('launch',{program:file})
    const source={path:path.resolve('helper048.m')}
    const b=await send('setBreakpoints',{source,breakpoints:[{line:3,condition:'p == x+1 && ~(x ~= 2)'}]})
    assert.equal(b.breakpoints[0].verified,true)
    await send('configurationDone')
    await send('continue')
    assert.equal(events.at(-1).body?.reason,'breakpoint',events.at(-1).body?.description)
    assert.equal((await send('stackTrace')).stackFrames[0].source.path,source.path)
    await send('stepOut')
    assert.equal((await send('evaluate',{expression:'a'})).result,'3')
    assert.match((await send('evaluate',{expression:'z'})).result,/2\+3i 2/)
    assert.deepEqual((await send('variables',{variablesReference:1})).variables.map(v=>v.name).sort(),['a','x','z'])
})

test('0.57 • paused variable writes use numeric literals, invalidate previews and resume with the new data',async t=>{
    const {dap,events,send,request,host,doc}=setup('x=2;\nA=[1 2;3 4];\ny=x+A(2,1);\ndisp(y)')
    t.after(()=>dap.dispose())
    assert.ok((await send('initialize',{supportsInvalidatedEvent:true})).supportsSetVariable)
    await send('launch',{program:file})
    await send('setBreakpoints',{source:{path:file},breakpoints:[{line:3},{line:4}]})
    await send('configurationDone')
    await send('continue')
    const read=async expression=>(await send('evaluate',{expression})).result
    const r=(await send('evaluate',{expression:'A'})).variablesReference
    assert.ok(r)
    assert.equal(await read('x'),'2')
    const edit=(variablesReference,name,value)=>request('setVariable',{variablesReference,name,value})
    for(const args of [[1,'x','1;clear'],[1,'x','NaN'],[1,'x','1e3000'],[1,'A','0'],[r,'(1,3)','0'],[r,'(0,1)','0']])
        assert.equal((await edit(...args)).success,false)
    host.workspace.isTrusted=false
    assert.equal((await edit(1,'x','10')).success,false)
    host.workspace.isTrusted=true
    assert.equal((await edit(1,'x','1e1')).body.value,'10')
    assert.equal(await read('x'),'10')
    const write=edit(r,'(2,1)','-4.5')
    assert.equal((await request('continue')).success,false)
    assert.equal((await write).success,true)
    assert.equal(await read('A(2,1)'),'-4.5')
    assert.match(await read('A'),/-4\.5/)
    assert.equal(events.filter(x=>x.event==='invalidated').length,2)
    await send('continue')
    assert.equal(await read('y'),'5.5')
    assert.equal((await edit(r,'(2,1)','7')).success,false)
    doc.version++
    assert.equal((await edit(1,'x','1')).success,false)
})

test('Missing second output preserves both caller variables without replay',async t=>{
    const d=await stopInside(t,['a=4;b=5;','[a,b]=fail049(a);','disp(a)','function [x,y]=fail049(q)',
        'disp(999)','x=q+1;','end'].join('\n'),[5])
    await d.next(5)
    await d.send('continue')
    assert.equal(d.events.at(-1).body.reason,'exception')
    assert.equal((await d.send('evaluate',{frameId:1,expression:'a'})).result,'4')
    assert.equal((await d.send('evaluate',{frameId:1,expression:'b'})).result,'5')
    await d.next()
    assert.equal(d.output().filter(s=>s==='999\n').length,1)
})
