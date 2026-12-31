// Secondary measurement of the actual short-source RustSession wire format.
// Legacy worker trials still run separately, without any protocol changes.
'use strict'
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
        assert.deepEqual(pair.map(p=>p.meta.version),['0.70.0','0.71.0'])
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
async function run(){
    const report={mode,reverse,node:process.version,platform:process.platform,arch:process.arch,unit:'us'}
    for(const k of reverse?['changing','repeat']:['repeat','changing'])report[k]=await trial(k==='changing')
    console.log(JSON.stringify(report))
}
run().catch(e=>{console.error(e);process.exitCode=1})
