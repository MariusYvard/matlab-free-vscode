const test=require('node:test')
const assert=require('node:assert/strict')
const {EventEmitter}=require('node:events')
const {buildSync}=require('esbuild')
const runtime={exports:{}}
new Function('module','require','__dirname',buildSync({
    entryPoints:[require.resolve('../src/Native.ts')],platform:'node',bundle:true,write:false
}).outputFiles[0].text)(runtime,require,__dirname)

for(const profile of [false,true])test('Native framing and metadata ownership, profile='+profile,async()=>{
    const pipe=Object.assign(new EventEmitter(),{stdin:new EventEmitter(),stdout:new EventEmitter(),kill(){}})
    const client=new runtime.exports.Native(pipe,profile)
    const greeting=client.wait(500)
    const receive=b=>pipe.stdout.emit('data',b)
    receive(Buffer.from('MF'))
    receive(Buffer.from(profile?'V2':'V1'))
    await greeting
    const frames=[]
    pipe.stdin.write=b=>frames.push(b)
    async function run(source,vars,cut){
        const trace=[]
        const reply=client.request('run',source,false,false,trace)
        const bytes=frames.at(-1)
        assert.equal(bytes.readUInt32LE(4),Buffer.byteLength(source))
        assert.equal(bytes.toString('utf8',8),source)
        const body=Buffer.from(JSON.stringify({text:'',plots:[],vars}))
        const prefix=Buffer.alloc(profile?12:4)
        prefix.writeInt32LE(body.length,prefix.length-4)
        const data=Buffer.concat([prefix,body])
        receive(data.subarray(0,cut))
        if(cut)receive(data.subarray(cut))
        const {result}=await reply
        data.fill(0)
        assert.deepEqual(result.vars,vars)
        assert.equal(trace.length,profile?3:1)
        return result
    }
    const a=await run('x=1;',['x'])
    assert.equal(await run('x=22;',['x'],2),a)
    assert.notEqual(await run('y=3;',['y'],14),a)
    assert.equal(frames[0],frames[2])
    await run("s='é';",['s'],4)
    await run('x=12345678901234567;',['x'],8)
    assert.notEqual(frames[0],frames.at(-1))
    client.close()
})

test('queued cache hits cannot bypass earlier writes',async()=>{
    const {Worker}=require('node:worker_threads')
    const worker=new Worker(require.resolve('../out/worker.js'),{workerData:{shortSource:true}})
    try{
        const inputs=['rx=2;','rx=2;','rx=2;','ry=9;','rx=2;','rassert(y==9);assert(x==2);']
        const replies=[]
        await new Promise((resolve,reject)=>{
            worker.on('error',reject)
            worker.on('message',m=>{
                replies.push(m)
                if(replies.length===inputs.length)resolve()
            })
            for(const m of inputs)worker.postMessage(m)
        })
        for(const m of replies)assert.equal(m.error,undefined)
        assert.deepEqual(replies[1],replies[2])
        assert.equal(replies[4].result.vars.length,2)
    }finally{await worker.terminate()}
})
