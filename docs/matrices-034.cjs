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

async function main() {
    // One dense real variable. Baseline starts with a pre-built level-5 MAT
    // file. Save includes MAT packaging but no downstream parser.
    const sessions=[open(before),open(after)]
    const report={engine,platform:process.platform,node:process.version,unit:'ms',cases:{}}
    try {
        for(const n of [16,256]) {
            for(const s of sessions) await s.clear()
            const data=Float64Array.from({length:n*n},(_,i)=>i+1)
            await sessions[0].evaluate('A=reshape(1:'+data.length+','+n+','+n+');')
            const mat=await sessions[0].saveMat()
            await sessions[1].setMatrix('A',n,n,data)
            assert.equal(hash(await sessions[1].saveMat()),hash(mat))
            const input=[()=>sessions[0].loadMat(mat),()=>sessions[1].setMatrix('A',n,n,data)]
            const output=[()=>sessions[0].saveMat(),()=>sessions[1].getMatrix('A')]
            for(const [index,op] of [input,output].entries()) {
                const times=[[],[]]
                const key=(index?'read':'write')+n
                for(let i=0;i<36;i++) {
                    const result=[]
                    for(const k of i%2?[1,0]:[0,1]) {
                        const t=performance.now()
                        result[k]=await op[k]()
                        if(i>=5) times[k].push(performance.now()-t)
                    }
                    if(index) {
                        assert.deepEqual(result[1].real,data)
                        assert.equal(hash(result[0]),hash(mat))
                    } else {
                        for(const s of sessions) assert.equal(hash(await s.saveMat()),hash(mat))
                    }
                }
                const [old,current]=times.map(stats)
                report.cases[key]={old,current,speedup:old.p50/current.p50,rssNode:process.memoryUsage.rss()}
                console.error(key,old.p50,current.p50)
            }
            for(const s of sessions) assert.equal((await s.runtime()).engine,engine)
        }
        console.log(JSON.stringify(report))
    } finally {for(const s of sessions)s.dispose()}
}
main().catch(e=>{console.error(e);process.exitCode=1})
