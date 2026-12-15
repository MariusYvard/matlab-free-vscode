// Compare trusted extracted workers. Timed sections exclude MAT comparisons and startup.
const {session} = require('../test/perf/worker.cjs')
const fs = require('node:fs')
const path = require('node:path')
const assert = require('node:assert/strict')
const {execFileSync} = require('node:child_process')
const {createHash} = require('node:crypto')
const [before, after, backend] = process.argv.slice(2)
assert.ok(['native','wasm'].includes(backend))
const root = path.join(__dirname,'../test/perf')
const work = fs.mkdtempSync(path.join(require('node:os').tmpdir(),'mfv-check-'))
const hash = data => createHash('sha256').update(data).digest('hex')
const median = data => [...data].sort((a,b)=>a-b)[Math.floor(data.length/2)]

async function compare(calls,key) {
    const binary = key==='save' || key==='load'
    const script = binary ? 'x=1:131072;' : fs.readFileSync(path.join(root,key+'.m'),'utf8')
    for (const call of calls) await call('run','clear')
    let input = script
    if (binary) {
        for (const call of calls) await call('run',script)
        input = key==='load' ? await calls[0]('save','') : ''
    }
    const raw = [[],[]]
    for(let trial=0;trial<5;trial++) {
        const times = [[],[]]
        for(let i=0;i<36;i++) {
            for(const k of (trial+i)%2 ? [0,1] : [1,0]) {
                const start = performance.now()
                await calls[k](binary?key:'run',input)
                if(i>=5) times[k].push(performance.now()-start)
            }
        }
        times.forEach((v,k)=>raw[k].push(v))
    }
    const mats = []
    for(const call of calls) {
        const bytes=await call('save','')
        mats.push(bytes)
        assert.equal((await call('runtime')).engine,backend)
    }
    let maxAbs = 0
    if(hash(mats[0])!==hash(mats[1])) {
        const files=mats.map((v,k)=>{
            const file=path.join(work,k+'.mat')
            fs.writeFileSync(file,v)
            return file
        })
        maxAbs=JSON.parse(execFileSync(process.env.MFV_COMPARE_PYTHON||'python',
            [path.join(root,'compare_mat.py'),...files],{encoding:'utf8'}))
    }
    const [old,current]=raw.map(series=>median(series.flat()))
    console.error(key,old.toFixed(4),current.toFixed(4),(old/current).toFixed(2)+'x')
    return {old,current,maxAbs,raw}
}

async function main(){
    const report={unit:'ms',backend,node:process.version,workers:[before,after].map(file=>hash(fs.readFileSync(file))),cases:{}}
    for(const key of ['matrix','large','power','fourier','filtering','singular','response','save','load']){
        report.cases[key]=await session(before,a=>session(after,b=>compare([a,b],key)))
    }
    console.log(JSON.stringify(report))
}
main().catch(e=>{console.error(e);process.exitCode=1}).finally(()=>fs.rmSync(work,{force:true,recursive:true}))
