// Latencies in microseconds, not clock timestamps. MFV3 reports the previous
// flush on the next answer so probes never cause an extra pipe wakeup.
'use strict'
const {spawn}=require('node:child_process')
const path=require('node:path')
const assert=require('node:assert/strict')
const {createHash}=require('node:crypto')
const candidate=process.argv[4]
const file=root=>path.resolve(root,'extension/out',process.platform==='win32'?'mfv-worker.exe':'mfv-worker')
const n=Number(process.argv[3]||600)
assert.ok(Number.isInteger(n)&&n>0&&n<=5000)
function open(size,root=process.argv[2]){
    const proc=spawn(file(root),['--transport-'+size],{stdio:['pipe','pipe','inherit'],windowsHide:true})
    const parts=proc.stdout[Symbol.asyncIterator]()
    let previous
    return {
        close(){proc.stdin.end();proc.kill()},
        async init(){
            const {value}=await parts.next()
            assert.equal(value?.toString(),'MFV3')
        },
        async run(op,text,series){
            const frame=Buffer.alloc(8+Buffer.byteLength(text))
            frame.writeUInt32LE(op)
            frame.writeUInt32LE(frame.length-8,4)
            frame.write(text,8)
            const a=performance.now()
            proc.stdin.write(frame)
            const b=performance.now()
            let len=0,total=36,first
            const chunks=[]
            while(len<total){
                const {done,value}=await parts.next()
                first??=performance.now()
                assert.ok(!done)
                chunks.push(value)
                if(len<36&&len+value.length>=36){
                    const header=len?Buffer.concat(chunks):value
                    total=36+Math.abs(header.readInt32LE(32))
                }
                len+=value.length
            }
            const c=performance.now()
            assert.equal(len,total)
            const out=chunks.length===1?chunks[0]:Buffer.concat(chunks)
            if(out.readInt32LE(32)<0)throw Error(out.subarray(36).toString())
            const us=offset=>Number(out.readBigUInt64LE(offset))/1000
            if(previous)previous[7]=us(8)
            previous=undefined
            if(series){
                previous=[(c-a)*1000,(b-a)*1000,(first-a)*1000,chunks.length,us(16),us(24),us(0),null,len-36]
                series.push(previous)
            }
            return out.subarray(36)
        }
    }
}
async function test(){
    const result={version:3,platform:process.platform+'-'+process.arch,node:process.version,n,
        columns:['roundTrip','submit','firstRead','chunks','clientAndWait','readInput','compute','writeFlush','bytes'],series:{}}
    const engines=candidate?[open(66),open(66,candidate)]:[open(8),open(66)]
    if(candidate)result.engines=[process.argv[2],candidate].map(root=>
        createHash('sha256').update(require('node:fs').readFileSync(file(root))).digest('hex'))
    try{
        for(const e of engines)await e.init()
        if(candidate){
            const rows=[{run:[],read:[]},{run:[],read:[]}]
            const hash=createHash('sha256')
            for(const e of engines)await e.run(0,'A=reshape(sin(1:24576),384,64); B=reshape(cos(1:2048),64,32); tiny=eye(16);')
            for(let i=0;i<n+500;i++){
                const data=[]
                for(const j of ((i%2)^Math.floor(i/12)%2?[1,0]:[0,1])){
                    const keep=i>=500?rows[j]:undefined
                    await engines[j].run(0,`pass=${i+1};\nA(1,1)=pass; answer=A*B;`,keep?.run)
                    data[j]=await engines[j].run(30,'answer',keep?.read)
                }
                assert.equal(data[0].length,80+384*32*8)
                assert.ok(data[0].equals(data[1]))
                hash.update(data[0])
            }
            for(const e of engines)await e.run(0,'completed=1;')
            for(const r of rows)for(const samples of [r.run,r.read])
                assert.ok(samples.length===n&&samples.every(row=>row.every(Number.isFinite)))
            result.series.rectangle={warmup:500,rows,sha256:hash.digest('hex')}
        }else for(const complex of [false,true]){
            const rows=[{run:[],read:[]},{run:[],read:[]}]
            for(const e of engines)await e.run(0,'t=0:4095; x=sin(t/31)'+(complex?'+1i*cos(t/17)':'')+';')
            const hash=createHash('sha256')
            for(let i=0;i<n+30;i++){
                const data=[]
                for(const j of (i%2?[1,0]:[0,1])){
                    const keep=i>=30?rows[j]:undefined
                    await engines[j].run(0,'x(1)='+i+'; answer=fft(x);',keep?.run)
                    data[j]=await engines[j].run(30,'answer',keep?.read)
                }
                assert.ok(data[0].length>=32768&&data[0].equals(data[1]))
                hash.update(data[0])
            }
            for(const e of engines)await e.run(0,'completed=1;')
            for(const r of rows)for(const samples of [r.run,r.read])
                assert.ok(samples.length===n&&samples.every(row=>row.every(Number.isFinite)))
            result.series[complex?'complex':'real']={small8:rows[0],normal66:rows[1],sha256:hash.digest('hex')}
        }
        console.log(JSON.stringify(result))
    }finally{engines.forEach(e=>e.close())}
}
test().catch(error=>{console.error(error);process.exitCode=1})
