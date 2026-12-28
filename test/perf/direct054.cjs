// Run at repository root with two extracted portable VSIX directories.
// Time Core.call without Node worker scheduling. Check every returned byte
// outside the clock. Varying horizons must miss any exact-request cache.
const fs=require('node:fs'),path=require('node:path'),assert=require('node:assert/strict')
const {createHash}=require('node:crypto')
const {buildSync}=require(path.resolve('extension/node_modules/esbuild'))
const code=buildSync({entryPoints:['extension/src/Core.ts'],bundle:true,platform:'node',write:false}).outputFiles[0].text
const results={}
const keys=['simulation','varysim','drift','matrix','bands','primefft','solve','varysvd','diffusion']
if(['055','056','057','058','059','060','061','062','063', '064', '065'].includes(process.env.MFV_COMPARE))keys.push(...Object.keys(require('./extra055.json')))
const focus=process.env.MFV_COLUMN_TRIAL==='1'&&!process.env.CI
for(const key of focus?['bands','columns055']:keys){
 const simulation=key==='simulation'||key==='varysim'
 const src=simulation?'':fs.readFileSync('test/perf/'+key+'.m','utf8')
 const engines=process.argv.slice(2).map(p=>{
    const mod={}
    new Function('module','require','__dirname',code)(mod,require,path.resolve(p,'extension/out'))
    return new mod.exports.Core()
 })
 assert.equal(engines.length,2)
 const models=engines.map(e=>JSON.stringify([e.call('diagram',fs.readFileSync('examples/feedback.mdl')).systems[0],2,0.01,1]))
 assert.equal(models[0],models[1])
 const times=[[],[]],digests=[createHash('sha256'),createHash('sha256')]
 for(let i=0;i<(focus?1030:330);i++){
    const input='pass='+(i+1)+';\n'+src
    const requests=key==='varysim'?models.map(model=>{
        const args=JSON.parse(model)
        args[1]=2+i*0.01
        return JSON.stringify(args)
    }):models
    const outputs=[]
    for(const j of (i%2?[1,0]:[0,1])){
        const t=performance.now()
        const res=simulation?engines[j].call('simulateBinary',requests[j]):engines[j].call('run',input)
        const ms=performance.now()-t
        if(i>=30)times[j].push(ms)
        outputs[j]=Buffer.from(simulation?res:engines[j].call('getMatrix','answer'))
        assert.ok(outputs[j].length>100)
        digests[j].update(outputs[j])
    }
    assert.ok(outputs[0].equals(outputs[1]))
 }
 results[key]={digest:digests.map(h=>h.digest('hex')),ms:times.map(raw=>{
    const sorted=raw.slice().sort((a,b)=>a-b)
    const pct=q=>{const x=(sorted.length-1)*q,k=Math.floor(x);return sorted[k]+(sorted[k+1]-sorted[k])*(x-k)}
    return {p50:pct(.50),p95:pct(.95),raw}
 })}
}
console.log(JSON.stringify(results))
