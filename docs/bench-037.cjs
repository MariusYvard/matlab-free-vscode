// Compare the actual workers from two trusted VSIX archives. Use the
// same checkout as the corresponding VSIX for the TypeScript session adapter.
const {buildSync} = require('../extension/node_modules/esbuild')
const assert = require('node:assert/strict')
const path = require('node:path')
const fs = require('node:fs')
const crypto = require('node:crypto')
const [before,after,engine] = process.argv.slice(2)
const previousHost=process.argv[6]
assert.ok(previousHost,'Pass the previous checkout as the fifth argument')
const hosts = [path.join(previousHost,'extension/src/Addons.ts'),path.join(__dirname,'../extension/src/Addons.ts')].map(entry=>buildSync({
    entryPoints:[entry],
    platform:'node',bundle:true,external:['vscode'],write:false
}).outputFiles[0].text)
const source = name => fs.readFileSync(path.join(__dirname,'../test/perf',name+'.m'),'utf8')
const {session}=require('../test/perf/worker.cjs')
const binary={}
new Function('module',buildSync({entryPoints:[path.join(__dirname,'../extension/src/Binary.ts')],platform:'node',bundle:true,write:false}).outputFiles[0].text)(binary)
async function traces(report) {
    const file=d=>path.join(d,'worker.js')
    await session(file(before),a=>session(file(after),async b=>{
        const bytes=fs.readFileSync(path.join(__dirname,'../examples/moteur.mdl'))
        const system=(await a('diagram',bytes)).systems[0]
        for (const [key,steps] of [['shortTrace',200],['longTrace',20000]]) {
            const times=[[],[]]
            const data=JSON.stringify([system,2,2/steps,1])
            let wire
            for(let i=0;i<36;i++) {
                const replies=[]
                for(const k of i%2?[1,0]:[0,1]){
                    const start=performance.now()
                    wire=await (k?b:a)('simulateBinary',data)
                    if(i>=5) times[k].push(performance.now()-start)
                    replies[k]=binary.exports.decodeTraces(wire,true)
                }
                assert.equal(replies[0].time.length,steps+1)
                assert.deepEqual(replies[0],replies[1])
                assert.ok(Math.abs(replies[1].traces[0].values.at(-1)-6*(1-Math.exp(-2)*(Math.cos(2)+Math.sin(2))))<1e-7)
            }
            const [old,current]=times.map(stats)
            report.cases[key]={old,current,speedup:old.p50/current.p50,bytes:wire.byteLength,steps}
            console.error(key,old.p50.toFixed(3),current.p50.toFixed(3))
        }
        const sys=(await a('diagram',fs.readFileSync(path.join(__dirname,'../examples/atelier.mdl')))).systems[0]
        const data=JSON.stringify([{...sys,bindings:{K:4,a:1,b:1,'Signal:drive':'0:0 1:1 2:0'}},2,.0001,1])
        const frame=await a('simulateBinary',data)
        const times=[[],[]]
        for(let i=0;i<36;i++) {
            for(const k of i%2?[1,0]:[0,1]){
                const call=k?b:a
                await call('run','clear')
                const start=performance.now()
                await call('importBinary',frame)
                if(i>=5) times[k].push(performance.now()-start)
                assert.equal((await call('run','disp(mesures(10001,3))')).text,'4\n')
            }
        }
        const [left,right]=await Promise.all([a,b].map(async call=>
            binary.exports.decodeMatrix(await call('getMatrix','mesures'),'mesures')))
        assert.equal(left.real.length,60003)
        assert.equal(right.real.length,left.real.length)
        for(let i=0;i<left.real.length;i++) assert.ok(Math.abs(left.real[i]-right.real[i])<1e-12)
        const [old,current]=times.map(stats)
        report.cases.workspace={old,current,speedup:old.p50/current.p50,bytes:frame.byteLength}
        // The import path can accumulate enough bytes to trigger journal replay.
        // Clearing between measurements bounds it.
        for(const call of [a,b]) assert.equal((await call('runtime')).engine,engine)
    }))
}
function open(dir) {
    const mod={}
    new Function('module','require','__dirname',hosts[dir===before?0:1])(mod,k=>k==='vscode'?{}:require(k),path.resolve(dir))
    return mod.exports.extensionApi().createSession()
}
function stats(raw) {
    const sorted = [...raw].sort((a,b)=>a-b)
    return {p50:sorted[15],p95:(sorted[28]+sorted[29])/2,raw}
}
const hash = data => crypto.createHash('sha256').update(data).digest('hex')
async function sequence(s,scripts,batched) {
    if(batched) return s.evaluateSequence(scripts)
    const steps=[]
    let vars
    for (const code of scripts) {
        const reply=await s.evaluate(code)
        vars=reply.vars
        steps.push({text:reply.text,plots:reply.plots})
    }
    return {steps,vars}
}
const plotCodec={}
new Function('module',buildSync({entryPoints:[path.join(__dirname,'../extension/src/PlotFrame.ts')],platform:'node',bundle:true,write:false}).outputFiles[0].text)(plotCodec)
async function figures(report){
    const file=d=>path.join(d,'worker.js')
    await session(file(before),a=>session(file(after),async b=>{
        for(const [name,src] of Object.entries({
            curve:'x=1:8192; plot(x,sin(x/100));',
            space:'x=1:8192; plot3(x,sin(x/10),cos(x/10));',
            // Independent, mixed plot gallery.
            gallery:fs.readFileSync(path.join(__dirname,'../examples/figures.m'),'utf8')
        })){
            const times=[[],[]]
            for(const call of [a,b])await call('run','clear')
            let bytes
            for(let i=0;i<36;i++){
                let old,decoded
                for(const k of i%2?[1,0]:[0,1]){
                    const start=performance.now()
                    const frame=await (k?b:a)('chartSource',src)
                    const report=plotCodec.exports.readFigures(frame).report
                    if(i>=5)times[k].push(performance.now()-start)
                    if(k){decoded=report;bytes=frame.byteLength}
                    else old=report
                }
                assert.deepEqual(decoded,old)
                assert.ok(old.plots.length)
            }
            const [old,current]=times.map(stats)
            report.cases[name]={old,current,speedup:old.p50/current.p50,bytes}
        }
        for(const call of [a,b]) assert.equal((await call('runtime')).engine,engine)
    }))
}
async function checkSpectrum(sessions,name){
    const vars=['k','M','answer']
    if(name!=='singular')vars.push('pass')
    if(name==='rankpair')vars.push('s')
    for(const key of vars){
        const [left,right]=await Promise.all(sessions.map(s=>s.getMatrix(key)))
        assert.equal(left.rows,right.rows)
        assert.equal(left.cols,right.cols)
        assert.ok(!left.imag&&!right.imag)
        if(key==='s'||key==='answer'){
            for(let i=0;i<left.real.length;i++){
                const v=left.real[i], w=right.real[i]
                if(name==='rankpair'&&key==='answer'&&i===left.real.length-1)assert.equal(v,w)
                else assert.ok(Math.abs(v-w)<=1e-11*(1+Math.abs(v)),name+' '+key+' '+i)
            }
        }else assert.deepEqual(left.real,right.real)
    }
}
async function startup(report) {
    // Match the request sequence observed at the worker boundary. Each
    // sample starts a new worker. Exclude its teardown from elapsed time.
    const times=[[],[]]
    for(let i=0;i<36;i++)for(const k of i%2?[1,0]:[0,1]){
        const file=path.join(k?after:before,'worker.js')
        const start=performance.now()
        await session(file,async call=>{
            const result=await call('projectSource','disp(6*7)')
            if(i>=5)times[k].push(performance.now()-start)
            assert.equal(result.text,'42\n')
            assert.equal((await call('runtime')).engine,engine)
        })
    }
    const [old,current]=times.map(stats)
    report.cases.startup={old,current,speedup:old.p50/current.p50}
}
async function main() {
    const report={engine,unit:'ms',node:process.version,platform:process.platform,
        workers:[before,after].map(d=>hash(fs.readFileSync(path.join(d,'worker.js')))),cases:{}}
    const sessions=[open(before),open(after)]
    try {
        for(const [name,code] of Object.entries({
            scalar:'x=7;',varyScalar:'x=pass;',tiny:'a=pass/2; b=a^2+2*a; disp(b)',summary:'x=pass;',matrix:source('matrix'),large:source('large'),power:source('power'),
            fourier:source('fourier'),filtering:source('filtering'),singular:source('singular'),
            response:source('response'),drift:source('drift'),sweep:source('sweep'),solve:source('solve'),
            changing:source('changing'),primefft:source('primefft'),varysvd:source('varysvd'),rankpair:source('rankpair'),
            repeatedSolve:'pass=36;\n'+source('solve'),
            reduction:'x=1:4096; answer=sum(x.*x);',
            // Both versions support a single sequence transaction.
            sequence:Array.from({length:16},(_,i)=>i?'x=x+'+i+'; disp(x)':'x=0;')
        })) {
            const times=[[],[]]
            for(const s of sessions) await s.clear()
            if(name==='summary')for(const s of sessions)await s.evaluate(Array.from({length:64},(_,i)=>'v'+i+'='+i+';').join(''))
            const changing=['tiny','summary','drift','sweep','solve','changing','primefft','varysvd','rankpair'].includes(name)
            for(let i=0;i<36;i++) {
                const input=name==='varyScalar'?'x='+(i+1)+';':changing?'pass='+(i+1)+';\n'+code:code
                const replies=[]
                for(const k of i%2?[1,0]:[0,1]) {
                    const start=performance.now()
                    replies[k]=name==='sequence' ? await sequence(sessions[k],code,true) : await sessions[k].evaluate(input)
                    if(i>=5) times[k].push(performance.now()-start)
                }
                assert.deepEqual(replies[1],replies[0],name)
                if(name==='varyScalar')for(const s of sessions)assert.equal((await s.getMatrix('x')).real[0],i+1)
                if(name==='tiny')assert.equal(Number(replies[1].text),((i+1)/2)**2+i+1)
                if(name==='summary')assert.equal(replies[1].vars.length,66)
                if(name==='sequence') assert.equal(replies[1].steps.at(-1).text,'120\n')
                if(['singular','varysvd','rankpair'].includes(name)){
                    await checkSpectrum(sessions,name)
                }else if(changing || i===35) {
                    const [a,b]=await Promise.all(sessions.map(s=>s.saveMat()))
                    assert.equal(hash(a),hash(b),name+' MAT '+i)
                }
            }
            for(const s of sessions) assert.equal((await s.runtime()).engine,engine)
            const [old,current]=times.map(stats)
            report.cases[name]={old,current,speedup:old.p50/current.p50,rssNode:process.memoryUsage.rss()}
            console.error(name,old.p50.toFixed(3),current.p50.toFixed(3))
        }
        await traces(report)
        await figures(report)
        await startup(report)
        report.previous=process.argv[5]||'0.36.0'
        console.log(JSON.stringify(report))
    } finally {for(const s of sessions)s.dispose()}
}
main().catch(e=>{console.error(e);process.exitCode=1})
