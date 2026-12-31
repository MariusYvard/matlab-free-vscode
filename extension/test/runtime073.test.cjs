'use strict'
const test=require('node:test')
const assert=require('node:assert/strict')
const {buildSync}=require('esbuild')
const path=require('node:path')
const {Worker}=require('node:worker_threads')
const {EventEmitter,once}=require('node:events')
const out=path.resolve(process.env.MFV_TEST_OUT||path.join(__dirname,'../out'))
function load(name){
    const code=buildSync({entryPoints:[require.resolve('../src/'+name+'.ts')],external:['vscode'],
        platform:'node',bundle:true,write:false}).outputFiles[0].text
    const mod={exports:{}}
    new Function('module','require','__dirname',code)(mod,require,out)
    return mod.exports
}

test('MFV4 references the last script only and accepts fragmented metadata acknowledgements',async t=>{
    const {Native}=load('Native')
    const pipe=Object.assign(new EventEmitter(),{stdin:new EventEmitter(),stdout:new EventEmitter(),kill(){}})
    const seen=[]
    pipe.stdin.write=b=>{seen.push(Buffer.from(b));return true}
    const native=new Native(pipe,false)
    t.after(()=>native.close())
    const start=native.wait(5000)
    pipe.stdout.emit('data',Buffer.from('MFV4'))
    await start
    function send(body){
        const bytes=Buffer.from(body)
        const prefix=Buffer.alloc(4)
        prefix.writeInt32LE(bytes.length)
        for(const v of prefix)pipe.stdout.emit('data',Buffer.from([v]))
        if(bytes.length)pipe.stdout.emit('data',bytes)
    }
    const json='{"text":"","plots":[],"vars":[{"name":"x"}]}'
    const code='x=x+1;%β'
    for(const [op,index,reply] of [['run',0,json],['run',0x80000000,''],['chartSource',32,''],['chartSource',0x80000020,'']]){
        const answer=native.request(op,code)
        const frame=seen.at(-1)
        assert.equal(frame.readUInt32LE(),index)
        assert.equal(frame.readUInt32LE(4),index>32?0:Buffer.byteLength(code))
        assert.equal(frame.subarray(8).toString(),index>32?'':code)
        send(reply)
        const result=(await answer).result
        assert.equal(result.vars[0].name,'x')
        result.vars[0].name='changed'
    }
})

test('An isolated port requires a first source and transports only changing output text',async t=>{
    const worker=new Worker(path.join(out,'worker.js'),{workerData:{
        wasm:process.env.MFV_EXPECT==='wasm',shortSource:true,scriptText:true,deltaText:true,sourceRefs:true
    }})
    t.after(()=>worker.terminate())
    async function send(message){
        const reply=once(worker,'message')
        worker.postMessage(message)
        return (await reply)[0]
    }
    if(process.env.MFV_EXPECT)assert.equal((await send({operation:'runtime',data:''})).result.engine,process.env.MFV_EXPECT)
    assert.match((await send('!')).error,/inconnue/)
    const first=await send('rx=0;')
    assert.equal(JSON.parse(first).vars[0].name,'x')
    assert.equal(await send('rx=x+1;'),'')
    assert.equal(await send('!'),'')
    assert.equal(JSON.parse(await send('rx=x+1;disp(x)')).trim(),'3')
    assert.equal(JSON.parse(await send('!')).trim(),'4')
    const quoted='é ","plots":[],"vars":['
    assert.equal(JSON.parse(await send("rdisp('"+quoted+"')")).trim(),quoted)
    assert.equal(await send('!'),'')
    const changed=JSON.parse(await send('rx=[1 2];disp(42)'))
    assert.equal(changed.text.trim(),'42')
    assert.equal(changed.vars[0].name,'x')
})

test('Dependent edits and text patches commit in FIFO order including rollback and worker recovery',async t=>{
    const {RustSession}=load('RustSession')
    const s=new RustSession(true)
    t.after(()=>s.dispose())
    const run=source=>s.project(source,async()=>undefined,true)
    await run('x=[1 2];')
    const src='x=x+1;disp(x(1))'
    const reports=await Promise.all(Array.from({length:12},()=>run(src)))
    assert.deepEqual(s.journal.entries.map(entry=>entry.copies??1),[1,8,4])
    for(const [i,r] of reports.entries()){
        assert.equal(Number(r.text),i+2)
        assert.equal(r.vars[0].name,'x')
        r.vars[0].name='changed'
        r.plots.push({})
    }
    await assert.rejects(run('x=x+1;assert(0);'))
    await s.worker.terminate()
    const recovered=await run(src)
    assert.equal(recovered.text.trim(),'14')
    assert.deepEqual(Array.from((await s.getMatrix('x')).real),[14,15])
    assert.equal((await run(src)).text.trim(),'15')
    assert.equal((await run('disp(15)')).text.trim(),'15')
    const literal="a=7;disp('fixed')"
    for(let i=0;i<4;i++)assert.equal((await run(literal)).text.trim(),'fixed')
})

test('Region statistics expose a sample deviation for finite values at extreme scales',()=>{
    const {regionStats,extreme}=load('ScientificInspection')
    for(const scale of [1e-250,1,1e250]){
        const values=[NaN,scale,3*scale,Infinity,2*scale]
        const result=regionStats(values,5,0,4,0,0)
        assert.equal(result.n,3)
        assert.ok(Math.abs(result.std/scale-1)<1e-14)
        assert.equal(extreme(values,true),2)
        assert.equal(extreme(values,false),1)
    }
    assert.equal(regionStats([5],1,0,0,0,0).std,0)
    assert.ok(Number.isNaN(regionStats([NaN],1,0,0,0,0).std))
})

test('Clipped point clouds retain exact ordering across varying visible counts',()=>{
    const {CloudOrder}=load('Projection')
    const cloud=new CloudOrder()
    const points=Array.from({length:4096},(_,k)=>({depth:Math.sin(k%93),k}))
    const codes=new Uint8Array(points.length)
    for(const period of [1,2,11,3,101,2]){
        for(let i=0;i<codes.length;i++)codes[i]=i%period===0?2:0
        const reference=points.filter(p=>!codes[p.k]).sort((a,b)=>b.depth-a.depth||a.k-b.k)
        assert.deepEqual(cloud.paint(points,codes).map(p=>p.k),reference.map(p=>p.k))
    }
})
