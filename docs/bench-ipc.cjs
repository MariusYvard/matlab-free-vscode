// Compare warm worker round trips. Model and script are already in memory.
const {session}=require('../test/perf/worker.cjs')
const assert=require('node:assert/strict')
const fs=require('node:fs')
const path=require('node:path')
const [before,after,backend]=process.argv.slice(2)
const model=fs.readFileSync(path.join(__dirname,'../examples/atelier.mdl'))
const code=fs.readFileSync(path.join(__dirname,'../examples/atelier.m'),'utf8')
const frame=Buffer.concat([Buffer.from(JSON.stringify([code,2,.01,1])+'\0'),model])
const scripts=Array.from({length:16},(_,i)=>'disp('+i+'+1)')
const tests={
    batch:[
        async call=>{
            const results=[]
            for(const src of scripts) results.push(await call('run',src))
            return results
        },
        call=>call('evaluateBatch',JSON.stringify(scripts))
    ],
    project:[
        async call=>{
            const sys=(await call('diagram',model)).systems[0]
            await call('run',code)
            const bindings=await call('modelBindings',JSON.stringify(sys.parameters))
            const result=await call('simulate',JSON.stringify([{...sys,bindings},2,.01,1]))
            const {vars:variables}=await call('importTraces',JSON.stringify(result))
            return {bindings,result,variables}
        },
        call=>call('simulateProject',frame)
    ]
}
async function measure(ops){
    const raw=[[],[]]
    for(let trial=0;trial<5;trial++){
        await session(before,a=>session(after,async b=>{
            const calls=[a,b], times=[[],[]]
            for(let i=0;i<36;i++){
                const results=[]
                for(const k of (trial+i)%2?[0,1]:[1,0]){
                    await calls[k]('run','clear')
                    const start=performance.now()
                    results[k]=await ops[k](calls[k])
                    if(i>=5)times[k].push(performance.now()-start)
                }
                assert.deepEqual(results[1],results[0])
            }
            for(const call of calls) assert.equal((await call('runtime')).engine,backend)
            times.forEach((v,k)=>raw[k].push(v))
        }))
    }
    const [old,current]=raw.map(series=>series.flat().sort((a,b)=>a-b)[77])
    return {old,current,raw}
}
async function main(){
    const report={unit:'ms',backend,node:process.version,cases:{}}
    for(const [key,ops] of Object.entries(tests)) report.cases[key]=await measure(ops)
    console.log(JSON.stringify(report))
}
main().catch(e=>{console.error(e);process.exitCode=1})
