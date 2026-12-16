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
            repeatedSolve:'pass=36;\n'+source('solve'),
            reduction:'x=1:4096; answer=sum(x.*x);',
            // Last: separate calls warm the old adapter 16 times more often.
            sequence:Array.from({length:16},(_,i)=>i?'x=x+'+i+'; disp(x)':'x=0;')
        })) {
            const times=[[],[]]
            for(const s of sessions) await s.clear()
            const changing=['drift','sweep','solve'].includes(name)
            for(let i=0;i<36;i++) {
                const input=changing?'pass='+(i+1)+';\n'+code:code
                const replies=[]
                for(const k of i%2?[1,0]:[0,1]) {
                    const start=performance.now()
                    replies[k]=name==='sequence' ? await sequence(sessions[k],code,k===1) : await sessions[k].evaluate(input)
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
        console.log(JSON.stringify(report))
    } finally {for(const s of sessions)s.dispose()}
}
main().catch(e=>{console.error(e);process.exitCode=1})
