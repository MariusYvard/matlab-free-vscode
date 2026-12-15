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

// Optional isolated workloads. Keep the historical suite unchanged by default.
const isolated = {
    fftOnly: ['t=0:8191; x=cos(2*pi*37*t/8192)+0.4*sin(2*pi*133*t/8192);', 'answer=fft(x);'],
    columns: ['x=reshape(sin(1:64000),1000,64);', 'answer=fft(x);'],
    welch: ['x=sin(1:32768); w=hamming(512);', '[answer,f]=pwelch(x,w,256,512,8192);'],
    source: ['', '% '.padEnd(64000,'a')+'\nanswer=42;']
}

const changing = {
    fftChanged: [isolated.fftOnly[0], i=>'x(1)='+i+';answer=fft(x);'],
    svdChanged: ['k=1:1600; M=reshape(sin(k.*k),40,40);',i=>'M(1,1)='+i+'/200;answer=svd(M);']
}
async function compare(calls,key) {
    const binary = key==='save' || key==='load'
    const script = changing[key]?.[1] ?? isolated[key]?.[1] ?? (binary ? 'x=1:131072;' : fs.readFileSync(path.join(root,key+'.m'),'utf8'))
    for (const call of calls) await call('run','clear')
    const setup = (isolated[key] ?? changing[key])?.[0]
    if(setup) for (const call of calls) await call('run',setup)
    let input = script
    if (binary) {
        for (const call of calls) await call('run',script)
        input = key==='load' ? await calls[0]('save','') : ''
    }
    const raw = [[],[]]
    for(let trial=0;trial<5;trial++) {
        const times = [[],[]]
        for(let i=0;i<36;i++) {
            if(changing[key]) input=script(trial*36+i+1)
            for(const k of (trial+i)%2 ? [0,1] : [1,0]) {
                const start = performance.now()
                if (key==='source') {
                    if (k===0 && process.argv[6]==='legacy-project') await calls[k]('project',JSON.stringify([input,{}]))
                    else await calls[k]('projectSource',input)
                } else await calls[k](binary?key:'run',input)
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
    for(const key of process.argv[5]==='changing'?Object.keys(changing):process.argv[5]==='isolated'?Object.keys(isolated):['matrix','large','power','fourier','filtering','singular','response','save','load']){
        report.cases[key]=await session(before,a=>session(after,b=>compare([a,b],key)))
    }
    console.log(JSON.stringify(report))
}
main().catch(e=>{console.error(e);process.exitCode=1}).finally(()=>fs.rmSync(work,{force:true,recursive:true}))
