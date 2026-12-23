// node test/perf/profile061.cjs old-root new-root [line], duration columns in microseconds. A and B use the supplied manifests, MFV2 for both.
'use strict'
const {spawn}=require('node:child_process')
const path=require('node:path')
const assert=require('node:assert/strict')
const {createHash}=require('node:crypto')
function file(version){return path.resolve(process.argv[version],'extension/out',process.platform==='win32'?'mfv-worker.exe':'mfv-worker')}
const line=process.argv[4]==='line'
const n=1000
assert.ok(Number.isInteger(n)&&n>0&&n<=5000)
function open(size){
    const proc=spawn(file(size),[line&&size===2?'--line-v2':'--profile-v2'],{stdio:['pipe','pipe','inherit'],windowsHide:true})
    const parts=proc.stdout[Symbol.asyncIterator]()

    return {
        close(){proc.stdin.end();proc.kill()},
        async init(){
            const {value}=await parts.next()
            assert.equal(value?.toString(),'MFV2')
        },
        async run(op,text,series){
            const frame=Buffer.alloc(8+Buffer.byteLength(text))
            frame.writeUInt32LE(op)
            frame.writeUInt32LE(frame.length-8,4)
            frame.write(text,8)
            const a=performance.now()
            proc.stdin.write(frame)
            const b=performance.now()
            let len=0,total=12,first
            const chunks=[]
            while(len<total){
                const {done,value}=await parts.next()
                first??=performance.now()
                assert.ok(!done)
                chunks.push(value)
                if(len<12&&len+value.length>=12){
                    const header=len?Buffer.concat(chunks):value
                    total=12+Math.abs(header.readInt32LE(8))
                }
                len+=value.length
            }
            const c=performance.now()
            assert.equal(len,total)
            const out=chunks.length===1?chunks[0]:Buffer.concat(chunks)
            if(out.readInt32LE(8)<0)throw Error(out.subarray(12).toString())
            const us=offset=>Number(out.readBigUInt64LE(offset))/1000


            if(series){
                const previous=[(c-a)*1000,(b-a)*1000,(first-a)*1000,chunks.length,us(0),(c-a)*1000-us(0),len-12]
                series.push(previous)
            }
            return out.subarray(12)
        }
    }
}
async function test(){
    const result={protocol:2,line,A:require(require('node:path').resolve(process.argv[2],'extension/package.json')).version,B:require(require('node:path').resolve(process.argv[3],'extension/package.json')).version,platform:process.platform+'-'+process.arch,node:process.version,n,
        columns:['roundTrip','submit','firstRead','chunks','compute','complement','bytes'],series:{}}
    const engines=[open(2),open(3)]
    try{
        for(const e of engines)await e.init()
        for(const complex of (Number(line)%2?[false,true]:[true,false])){
            const before=process.resourceUsage()
            const rows=[{run:[],read:[]},{run:[],read:[]}]
            for(const e of engines)await e.run(0,'t=0:4095; x=sin(t/31)'+(complex?'+1i*cos(t/17)':'')+';')
            const hash=createHash('sha256')
            for(let i=0;i<n+30;i++){
                const data=[]
                for(const j of ((i+Number(line))%2?[1,0]:[0,1])){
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
            result.series[complex?'complex':'real']={clientContextSwitches:{voluntary:process.resourceUsage().voluntaryContextSwitches-before.voluntaryContextSwitches,
                involuntary:process.resourceUsage().involuntaryContextSwitches-before.involuntaryContextSwitches},A:rows[0],B:rows[1],sha256:hash.digest('hex')}
        }
        result.node=process.version;console.log(JSON.stringify(result))
    }finally{engines.forEach(e=>e.close())}
}
test().catch(error=>{console.error(error);process.exitCode=1})
