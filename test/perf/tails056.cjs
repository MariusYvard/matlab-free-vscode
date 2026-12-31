// Compare trusted, extracted packages. One fresh pair per case. Every warm
// series stays below 1024 committed writes, including the 20 warm-ups.
const {Worker}=require('node:worker_threads')
const {readFileSync}=require('node:fs')
const {resolve}=require('node:path')
const os=require('node:os')
const assert=require('node:assert/strict')
const [engine,...roots]=process.argv.slice(2)
assert.ok(['native','wasm'].includes(engine)&&roots.length===2)
const versions=roots.map(r=>require(resolve(r,'extension/package.json')).version)
const patch=process.env.MFV_COMPARE_0661==='1'
const next=process.env.MFV_COMPARE_067==='1'
const sim=process.env.MFV_COMPARE_068==='1'
const sim69=process.env.MFV_COMPARE_069==='1'
const sim70=process.env.MFV_COMPARE_070==='1'
const sim71=process.env.MFV_COMPARE_071==='1'
const sim72=process.env.MFV_COMPARE_072==='1'
const sim73=process.env.MFV_COMPARE_073==='1'
const revisions=sim73||sim72||sim71||sim70||sim69||sim||next||patch||process.env.MFV_COMPARE_R2_R3==='1'
assert.deepEqual(versions,sim73?['0.72.0','0.73.0']:sim72?['0.71.0','0.72.0']:sim71?['0.70.0','0.71.0']:sim70?['0.69.0','0.70.0']:sim69?['0.68.0','0.69.0']:sim?['0.67.0','0.68.0']:next?['0.66.1','0.67.0']:patch?['0.66.0','0.66.1']:revisions?['0.66.0','0.66.0']:versions[0]==='0.55.0'?['0.55.0','0.56.0']:versions[0]==='0.56.0'?['0.56.0','0.57.0']:versions[0]==='0.57.0'?['0.57.0','0.58.0']:versions[0]==='0.58.0'?['0.58.0','0.59.0']:versions[0]==='0.59.0'?['0.59.0','0.60.0']:versions[0]==='0.60.0'?['0.60.0','0.61.0']:versions[0]==='0.61.0'?['0.61.0','0.62.0']:versions[0]==='0.62.0'?['0.62.0','0.63.0']:versions[0]==='0.63.0'?['0.63.0','0.64.0']:versions[0]==='0.64.0'?['0.64.0','0.65.0']:['0.65.0','0.66.0'])
const report={engine,versions,cpu:os.cpus()[0].model,os:os.platform(),arch:os.arch(),
    node:process.version,memory:os.totalmem(),cases:{}}
if(revisions){
    const sha=(root,file)=>require('node:crypto').createHash('sha256')
        .update(readFileSync(resolve(root,'extension/out',file))).digest('hex')
    const binary=engine==='wasm'?'mfv_core.wasm':process.platform==='win32'?'mfv-worker.exe':'mfv-worker'
    report.sha256=roots.map(r=>sha(r,binary))
    report.workers=roots.map(r=>sha(r,'worker.js'))
    assert.notEqual(report.sha256[0],report.sha256[1])
}
const script=key=>readFileSync(resolve(__dirname,key+'.m'),'utf8')
function start(root,profile){
    const worker=new Worker(resolve(root,'extension/out/worker.js'),{workerData:{profile,detail:2}})
    let pending
    worker.on('error',e=>{throw e})
    worker.on('message',msg=>{
        const stop=performance.now()
        if(msg.error)throw Error(msg.error)
        pending({...msg,stop})
    })
    const call=(operation,data='')=>new Promise(done=>{
        pending=done
        worker.postMessage({operation,data})
    })
    return {worker,call}
}
const us=ms=>Math.round(ms*1e3)
function stages(trace,begin,stop,version){
    const t=trace, end=t.at(-1), wasm=engine==='wasm'
    const row={total:us(stop-begin),outbound:us(t[0]-begin),inbound:us(stop-end)}
    if(!wasm)row.queue=us(t[1]-t[0])
    if(t.length===(wasm?2:3))row.worker=us(end-t[wasm?0:1])
    else if(wasm){
        const [enter,exit]=versions[version]==='0.55.0'?t.slice(1,3):t.slice(2,4)
        Object.assign(row,{encode:us(enter-t[0]),rust:us(exit-enter),decode:us(end-exit)})
        if(versions[version]!=='0.55.0')row.growthBytes=t[4]-t[1]
    }else{
        assert.equal(t.length,6)
        Object.assign(row,{encode:us(t[2]-t[1]),rust:us(t[4]),ipc:us(t[3]-t[2]-t[4]),decode:us(end-t[3])})
    }
    return row
}
async function measure(key,source,n,profile){
    const sessions=roots.map(r=>start(r,profile))
    const singular=sim72 && (key==='repeat-singular'||key==='profile-singular')
    let original
    const sample={raw:[[],[]],profile:[{},{}],rss:[],verified:0}
    try {
        for(const s of sessions)assert.equal((await s.call('runtime')).result.engine,engine)
        sample.rss.push(process.memoryUsage.rss())
        for(let i=0;i<20+n;i++){
            const data=source(i)
            for(const h of i%2?[1,0]:[0,1]){
                const begin=performance.now()
                const {trace,stop}=await sessions[h].call('run',data)
                if(i<20)continue
                sample.raw[h].push(us(stop-begin))
                if(profile)for(const [stage,v] of Object.entries(stages(trace,begin,stop,h))){
                    if(stage!=='total')(sample.profile[h][stage]??=[]).push(v)
                }
            }
            if(i===19||i===19+n||key.startsWith('variable')||key.startsWith('profile')){
                const results=[]
                for(const s of sessions)results.push((await s.call('getMatrix','answer')).result)
                assert.ok(results[0] instanceof Uint8Array && results[0].length>20)
                if(singular){
                    // Report cross-version identity separately. Every call must
                    // reproduce its own result exactly, even when profiled.
                    original??=results
                    assert.deepEqual(results,original,key+' #'+i)
                }else assert.deepEqual(results[0],results[1],key+' #'+i)
                sample.verified++
            }
        }
        for(const s of sessions)assert.equal((await s.call('runtime')).result.engine,engine)
        sample.rss.push(process.memoryUsage.rss())
        if(singular)sample.spectrum=await require('../qualification/singular072.cjs')(sessions,original)
        return sample
    }finally{await Promise.all(sessions.map(s=>s.worker.terminate()))}
}
async function main(){
    for(const key of ['large','power','singular','bands','primefft','columns055']){
        const code=script(key)
        const variable=/\bpass\b/.test(code)
        const name=(variable?'variable-':'repeat-')+key
        const src=i=>variable?'pass='+(i+1)+';\n'+code:code
        report.cases[name]=await measure(name,src,1000,false)
        // The extra assignment changes the source, not the numerical problem.
        const forced=i=>'iteration056='+(i+1)+';\n'+src(i)
        report.cases['profile-'+key]=await measure('profile-'+key,forced,300,true)
    }
    console.log(JSON.stringify(report))
}
main().catch(e=>{console.error(e);process.exitCode=1})
