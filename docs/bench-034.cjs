// Compare the actual workers from two trusted VSIX archives. Use the same
// TypeScript host adapter for both, so IPC includes packing and transfer.
const {buildSync} = require('../extension/node_modules/esbuild')
const assert = require('node:assert/strict')
const path = require('node:path')
const fs = require('node:fs')
const crypto = require('node:crypto')
const [before,after,engine] = process.argv.slice(2)
const {outputFiles} = buildSync({
    entryPoints:[path.join(__dirname,'../extension/src/Addons.ts')],
    platform:'node',bundle:true,external:['vscode'],write:false
})
const source = name => fs.readFileSync(path.join(__dirname,'../test/perf',name+'.m'),'utf8')
const {session}=require('../test/perf/worker.cjs')
const binary={}
new Function('module',buildSync({entryPoints:[path.join(__dirname,'../extension/src/Binary.ts')],platform:'node',bundle:true,write:false}).outputFiles[0].text)(binary)
async function traces(report) {
    const file=d=>path.join(d,'worker.js')
    await session(file(before),a=>session(file(after),async b=>{
        const bytes=fs.readFileSync(path.join(__dirname,'../examples/moteur.mdl'))
        const system=(await a('diagram',bytes)).systems[0]
        for (const [key,steps,typed] of [['shortTrace',200,false],['longTrace',20000,false],['views',20000,true]]) {
            const times=[[],[]]
            const data=JSON.stringify([system,2,2/steps,1])
            let wire
            for(let i=0;i<36;i++) {
                const replies=[]
                for(const k of i%2?[1,0]:[0,1]){
                    const start=performance.now()
                    if(k) {
                        wire=await b('simulateBinary',data)
                        replies[1]=binary.exports.decodeTraces(wire,typed)
                    } else replies[0]=await a('simulate',data)
                    if(i>=5) times[k].push(performance.now()-start)
                }
                if(typed) {
                    replies[1].time=Array.from(replies[1].time)
                    for(const tr of replies[1].traces) tr.values=Array.from(tr.values)
                }
                assert.equal(replies[0].time.length,steps+1)
                assert.deepEqual(replies[0],replies[1])
                assert.ok(Math.abs(replies[1].traces[0].values.at(-1)-6*(1-Math.exp(-2)*(Math.cos(2)+Math.sin(2))))<1e-7)
            }
            const [old,current]=times.map(stats)
            report.cases[key]={old,current,speedup:old.p50/current.p50,bytes:wire.byteLength,steps}
            console.error(key,old.p50.toFixed(3),current.p50.toFixed(3))
        }
        for(const call of [a,b]) assert.equal((await call('runtime')).engine,engine)
    }))
}
function open(dir) {
    const mod={}
    new Function('module','require','__dirname',outputFiles[0].text)(mod,k=>k==='vscode'?{}:require(k),path.resolve(dir))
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
async function main() {
    const report={engine,unit:'ms',node:process.version,platform:process.platform,
        workers:[before,after].map(d=>hash(fs.readFileSync(path.join(d,'worker.js')))),cases:{}}
    const sessions=[open(before),open(after)]
    try {
        for(const [name,code] of Object.entries({
            scalar:'x=7;',matrix:source('matrix'),large:source('large'),power:source('power'),
            fourier:source('fourier'),filtering:source('filtering'),singular:source('singular'),
            response:source('response'),drift:source('drift'),sweep:source('sweep'),solve:source('solve'),
            changing:source('sweep').replace('133*t','(133+pass/31)*t'),
            repeatedSolve:'pass=36;\n'+source('solve'),
            reduction:'x=1:4096; answer=sum(x.*x);',
            // Both 0.33 and 0.34 support a single sequence transaction.
            sequence:Array.from({length:16},(_,i)=>i?'x=x+'+i+'; disp(x)':'x=0;')
        })) {
            const times=[[],[]]
            for(const s of sessions) await s.clear()
            const changing=['drift','sweep','solve','changing'].includes(name)
            for(let i=0;i<36;i++) {
                const input=changing?'pass='+(i+1)+';\n'+code:code
                const replies=[]
                for(const k of i%2?[1,0]:[0,1]) {
                    const start=performance.now()
                    replies[k]=name==='sequence' ? await sequence(sessions[k],code,k===1 || process.argv[5]!=='0.32.0') : await sessions[k].evaluate(input)
                    if(i>=5) times[k].push(performance.now()-start)
                }
                assert.deepEqual(replies[1],replies[0],name)
                if(name==='sequence') assert.equal(replies[1].steps.at(-1).text,'120\n')
                if(changing || i===35) {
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
        report.previous=process.argv[5]||'0.33.0'
        console.log(JSON.stringify(report))
    } finally {for(const s of sessions)s.dispose()}
}
main().catch(e=>{console.error(e);process.exitCode=1})
