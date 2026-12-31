// Secondary measurement of the actual short-source RustSession wire format.
// Legacy worker trials still run separately, without any protocol changes.
'use strict'
const os=require('node:os')
const {Worker}=require('node:worker_threads')
const {resolve}=require('node:path')
const {readFileSync}=require('node:fs')
const {createHash}=require('node:crypto')
const assert=require('node:assert/strict')
const [mode,old,current]=process.argv.slice(2)
const hash=v=>createHash('sha256').update(v).digest('hex')
const reverse=process.env.MFV_REVERSE==='1'
function open(root){
    const path=resolve(root,'extension/out/worker.js')
    const worker=new Worker(path,{workerData:{shortSource:true,scriptText:true,splitFigures:true,compactSequence:true,deltaText:true}})
    const meta={worker:hash(readFileSync(path)),version:require(resolve(root,'extension/package.json')).version}
    let pending,dictionary
    worker.on('error',e=>{throw e})
    worker.on('message',m=>{
        const stop=performance.now()
        if(m.error)throw Error(m.error)
        const token=m===''
        if(token)assert.ok(dictionary)
        else if(typeof m==='string'&&m.length<=8192)dictionary=m
        pending({stop,reply:token?dictionary:m,token,bytes:typeof m==='string'?Buffer.byteLength(m):0})
    })
    return {worker,meta,send:m=>new Promise(done=>{pending=done;worker.postMessage(m)})}
}
async function trial(variable){
    const pair=[open(old),open(current)]
    const raw=[[],[]],bytes=[0,0],tokens=[0,0],digest=createHash('sha256')
    const large='r'+readFileSync(resolve(__dirname,'large.m'),'utf8')
    let verified=0
    try{
        assert.deepEqual(pair.map(p=>p.meta.version),process.env.MFV_COMPARE_073==='1'?['0.72.0','0.73.0']:process.env.MFV_COMPARE_072==='1'?['0.71.0','0.72.0']:['0.70.0','0.71.0'])
        for(const s of pair)assert.equal((await s.send({operation:'runtime',data:''})).reply.result.engine,mode)
        for(let i=-500;i<5000;i++){
            const command=variable?'ranswer=sin((1:64)+'+(i+501)+');':large
            let reference
            for(const h of (i+Number(reverse))&1?[1,0]:[0,1]){
                const begin=performance.now()
                const r=await pair[h].send(command)
                assert.equal(typeof r.reply,'string')
                if(reference===undefined)reference=r.reply
                else assert.equal(r.reply,reference)
                if(i>=0){
                    raw[h].push((r.stop-begin)*1000)
                    bytes[h]+=r.bytes
                    if(r.token)tokens[h]++
                }
            }
            if(variable||i===-1||i===4999){
                const frames=[]
                for(const s of pair)frames.push((await s.send({operation:'getMatrix',data:'answer'})).reply.result)
                assert.equal(frames[0].length,80+8*(variable?64:65536))
                assert.deepEqual(frames[0],frames[1])
                digest.update(frames[0]);verified++
            }
        }
        assert.deepEqual(tokens,[5000,5000])
        return {raw,bytes,tokens,verified,digest:digest.digest('hex'),meta:pair.map(s=>s.meta)}
    }finally{await Promise.all(pair.map(s=>s.worker.terminate()))}
}
// Independent of the historical suites. Alternate assignment targets so
// closed-script reply replay cannot stand in for repeated execution.
async function short(source){
    const pair=[open(old),open(current)]
    const raw=[[],[]],digest=createHash('sha256')
    let verified=0
    try{
        for(const s of pair)assert.equal((await s.send({operation:'runtime',data:''})).reply.result.engine,mode)
        for(let i=0;i<5500;i++){
            const name=i%2?'answer':'second'
            const code='r'+name+'='+source(i)+';'
            let previous
            for(const h of (i+Number(reverse))&1?[1,0]:[0,1]){
                const begin=performance.now()
                const r=await pair[h].send(code)
                if(i>=500)raw[h].push((r.stop-begin)*1000)
                assert.equal(typeof r.reply,'string')
                if(previous!==undefined)assert.equal(r.reply,previous)
                previous=r.reply
            }
            if(i%100===0||i===5499){
                const frames=[]
                for(const s of pair)frames.push((await s.send({operation:'getMatrix',data:name})).reply.result)
                assert.ok(frames[0].length>=88)
                assert.deepEqual(frames[0],frames[1])
                digest.update(frames[0]);verified++
            }
        }
        return {raw,verified,digest:digest.digest('hex')}
    }finally{await Promise.all(pair.map(s=>s.worker.terminate()))}
}
async function run(){
    const report={mode,reverse,node:process.version,platform:process.platform,arch:process.arch,unit:'us'}
    for(const k of reverse?['changing','repeat']:['repeat','changing'])report[k]=await trial(k==='changing')
    report.v8=process.versions.v8
    report.cpu=os.cpus()[0].model
    report.free=os.freemem()
    report.load=os.loadavg()
    const sources={matrix:()=> 'sin([1 2;3 4])',nd:()=> 'sum(reshape(1:12,2,3,2),3)',unique:i=>'sin([1 2;3 '+(i+4)+'])'}
    for(const key of (reverse?Object.keys(sources).reverse():Object.keys(sources)))report[key]=await short(sources[key])
    console.log(JSON.stringify(report))
}
run().catch(e=>{console.error(e);process.exitCode=1})
