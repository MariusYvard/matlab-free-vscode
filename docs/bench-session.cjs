// Compare the two public API lifetimes with identical short scripts.
// Run from a checkout with the extension's development dependencies installed.
const {buildSync}=require('../extension/node_modules/esbuild')
const assert=require('node:assert/strict')
const path=require('node:path')
const [dir,engine]=process.argv.slice(2)
const {outputFiles}=buildSync({
    entryPoints:[path.join(__dirname,'../extension/src/Addons.ts')],
    platform:'node',bundle:true,external:['vscode'],write:false
})
const mod={}
new Function('module','require','__dirname',outputFiles[0].text)(mod,k=>k==='vscode'?{}:require(k),path.resolve(dir))
const api=mod.exports.extensionApi()
async function measure(persistent){
    const start=performance.now()
    const s=persistent?api.createSession():api
    try{
        const replies=[]
        for(let i=1;i<=4;i++) replies.push(await s.evaluate('disp('+i+'*7)'))
        const elapsed=performance.now()-start
        assert.deepEqual(replies.map(r=>r.text.trim()),['7','14','21','28'])
        if(persistent)assert.equal((await s.runtime()).engine,engine)
        return elapsed
    }finally{if(persistent)s.dispose()}
}
async function main(){
    const raw=[[],[]]
    for(let i=0;i<12;i++){
        for(const k of i%2?[1,0]:[0,1]){
            const time=await measure(k===1)
            if(i)raw[k].push(time)
        }
    }
    const [isolated,persistent]=raw.map(a=>[...a].sort((a,b)=>a-b)[5])
    console.log(JSON.stringify({engine,unit:'ms',calls:4,isolated,persistent,raw}))
}
main().catch(e=>{console.error(e);process.exitCode=1})
