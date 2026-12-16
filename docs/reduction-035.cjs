// Supply two folders containing portable/ and native/ extracted VSIX.
// Check an exact integer sum and compare single requests with interpreter loops.
const {session}=require('../test/perf/worker.cjs')
const assert=require('node:assert/strict')
const path=require('node:path')
const [oldRoot,newRoot]=process.argv.slice(2)
const median=arr=>[...arr].sort((a,b)=>a-b)[(arr.length-1)/2]

async function main(){
    const stats={}
    for(const engine of ['native','portable']){
        const file=dir=>path.join(dir,engine,'extension','out','worker.js')
        await session(file(oldRoot),a=>session(file(newRoot),async b=>{
            for(const count of [1,64]){
                const times=[[],[]]
                const code='x=1:4096; answer=sum(x.*x);'
                const src=count===1?code:'for k=1:'+count+'\n'+code+'\nend'
                for(let i=0;i<122;i++){
                    for(const j of i%2?[1,0]:[0,1]){
                        const start=performance.now()
                        await [a,b][j]('run',src)
                        if(i>=21)times[j].push((performance.now()-start)/count)
                    }
                }
                for(const s of [a,b]){
                    assert.equal((await s('run','disp(answer==22914881536)')).text,'1\n')
                    assert.equal((await s('runtime')).engine,engine==='native'?'native':'wasm')
                }
                const [old,now]=times.map(median)
                console.error(engine,count,old,now,old/now)
                stats[engine+count]={unit:'ms', callsPerRequest:count, old,now,times}
            }
        }))
    }
    console.log(JSON.stringify(stats))
}
main().catch(e=>{console.error(e);process.exitCode=1})
