// Compare hosted sessions in alternating order. No repeated-result shortcut:
// both the numeric input and the final state change on every request.
const {buildSync}=require('../extension/node_modules/esbuild')
const assert=require('node:assert/strict')
const path=require('node:path')
const [before,after,oldRoot]=process.argv.slice(2)
const sessions=[before,after].map((dir,k)=>{
    const mod={}, entry=path.resolve(k?'.':oldRoot,'extension/src/Addons.ts')
    const bundle=buildSync({entryPoints:[entry],platform:'node',bundle:true,external:['vscode'],write:false})
    new Function('module','require','__dirname',bundle.outputFiles[0].text)(mod,key=>key==='vscode'?{}:require(key),path.resolve(dir))
    return mod.exports.extensionApi().createSession()
})
const stat=raw=>{
    const sorted=raw.slice().sort((x,y)=>x-y)
    return {p50:sorted[150],p95:sorted[285],raw}
}
async function run(){
    const results={}
    for(const n of [1,3,16,32]){
        const raw=[[],[]]
        for(const s of sessions)await s.clear()
        for(let i=1;i<=341;i++){
            const src=Array.from({length:n},(_,j)=>j?'x=x+'+j+'; disp(x)':'x='+i+'/8; disp(x)')
            const replies=[]
            for(const k of i%2?[1,0]:[0,1]){
                const start=performance.now()
                replies[k]=n===1?await sessions[k].evaluate(src[0]):await sessions[k].evaluateSequence(src)
                if(i>40)raw[k].push(performance.now()-start)
            }
            assert.deepEqual(replies[0],replies[1])
            const steps=n===1?[replies[0]]:replies[0].steps
            assert.equal(steps.length,n)
            for(let j=0;j<n;j++)assert.equal(Number(steps[j].text),i/8+j*(j+1)/2)
        }
        assert.deepEqual(await sessions[0].saveMat(),await sessions[1].saveMat())
        results[n]=raw.map(stat)
    }
    console.log(JSON.stringify(results))
}
run().catch(e=>{console.error(e);process.exitCode=1}).finally(()=>sessions.forEach(s=>s.dispose()))
