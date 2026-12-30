const test=require('node:test')
const assert=require('node:assert/strict')
const {EventEmitter}=require('node:events')
const {Worker}=require('node:worker_threads')
const path=require('node:path')

module.exports=bundle=>{
    test('0.66.1 • a new result after an idle gap bypasses an empty throttle, never older text',t=>{
        const writes=[]
        const output={append:s=>writes.push(s),appendLine:s=>writes.push(s+'\n'),dispose(){}}
        const {RustTools}=bundle('RustTools',{window:{createOutputChannel:()=>output}})
        let now=0
        t.mock.timers.enable({apis:['setTimeout']})
        t.mock.method(performance,'now',()=>now)
        const tick=n=>{now+=n;t.mock.timers.tick(n)}
        const tools=new RustTools()
        try{
            tools.write('a');tools.write('b')
            tick(8);tools.write('c')
            tick(8)
            assert.deepEqual(writes,['a','b','c'])
            // The previous drain left a 24 ms timer but no pending text.
            tick(10);tools.write('d')
            assert.deepEqual(writes,['a','b','c','d'])
            tools.write('e');tick(8);tools.write('f');tick(8)
            tools.write('g');tick(12);tools.write('h')
            assert.equal(writes.join(''),'abcdef')
            tools.line('error')
            assert.deepEqual(writes,['a','b','c','d','e','f','gh','error\n'])
            tick(100)
            assert.equal(writes.length,8)
        }finally{tools.dispose()}
    })

    test('0.66.1 • native UTF-8 request reuse and whole/fragmented signed frames agree',async()=>{
        const {Native}=bundle('Native')
        for(const profile of [false,true]){
            const pipe=Object.assign(new EventEmitter(),{
                stdin:new EventEmitter(),stdout:new EventEmitter(),kill(){}
            })
            let sent
            pipe.stdin.write=b=>{sent=b;return true}
            const native=new Native(pipe,profile)
            try{
                const ready=native.wait(5000)
                pipe.stdout.emit('data',Buffer.from(profile?'MFV2':'MFV1'))
                await ready
                const prefix=profile?12:4
                function answer(payload,split,error=false){
                    const bytes=Buffer.from(payload)
                    const header=Buffer.alloc(prefix)
                    header.writeInt32LE(error?-bytes.length:bytes.length,prefix-4)
                    if(profile)header.writeBigUInt64LE(1234000n)
                    const frame=Buffer.concat([header,bytes])
                    for(const b of [frame.subarray(0,split),frame.subarray(split)])
                        if(b.length)pipe.stdout.emit('data',b)
                }
                let previous
                for(const split of [0,1,prefix-1,prefix,prefix+1,0]){
                    const trace=[]
                    const source=split%2?'x=2;%Σ':'x=1;%Ω'
                    const reply=native.request('run',source,false,false,trace)
                    assert.equal(sent.readUInt32LE(4),Buffer.byteLength(source))
                    assert.equal(sent.toString('utf8',8),source)
                    if(previous)assert.equal(sent,previous)
                    previous=sent
                    await assert.rejects(native.request('run','x=9;'),/en cours/)
                    answer('{"text":"Δ"}',split)
                    assert.deepEqual(await reply,{result:{text:'Δ'}})
                    if(profile)assert.equal(trace.at(-1),1.234)
                    const failure=native.request('run','abcdefg')
                    assert.equal(sent,previous)
                    answer('erreur',split,true)
                    assert.deepEqual(await failure,{error:'erreur'})
                    const load=native.request('getMatrix',Buffer.from('x'))
                    answer([0,255,42],split)
                    assert.deepEqual([...((await load).result)],[0,255,42])
                }
            }finally{native.close()}
        }
    })

    test('0.66.1 • overlapping worker messages preserve FIFO through replay, import and script errors',
        {timeout:30000},async t=>{
            const worker=new Worker(path.resolve('out/worker.js'),{workerData:{profile:true,detail:2}})
            t.after(()=>worker.terminate())
            const run=data=>({operation:'run',data})
            const runtime={operation:'runtime'}
            const requests=[runtime,run('x=1;'),run('x=1;'),run('x=9; missing_0661;'),
                {...run('x=0;'),snapshot:Uint8Array.of(1,2,3)},run('disp(x)'),
                ...Array.from({length:64},()=>run('x=x+1;disp(x)')),runtime]
            const replies=[]
            await new Promise((resolve,reject)=>{
                worker.on('error',reject)
                worker.on('message',m=>{if(replies.push(m)===requests.length)resolve()})
                for(const request of requests)worker.postMessage(request)
            })
            const engine=replies[0].result.engine
            assert.equal(replies.at(-1).result.engine,engine)
            if(process.env.MFV_EXPECT)assert.equal(engine,process.env.MFV_EXPECT)
            assert.deepEqual(replies[1].result,replies[2].result)
            assert.ok(replies[3].error)
            assert.equal(replies[4].importFailed,true)
            for(let i=0;i<=64;i++){
                assert.equal(replies[5+i].result.text.trim(),String(i+1))
                const trace=replies[5+i].trace
                assert.equal(trace.length,6)
                assert.ok(trace.at(-1)>=trace[0])
            }
        })
}
