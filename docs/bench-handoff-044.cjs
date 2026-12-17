const fs=require('node:fs'),path=require('node:path'),assert=require('node:assert/strict')
const {buildSync}=require(path.resolve('extension/node_modules/esbuild'))
const [before,after,oldRoot,file]=process.argv.slice(2)
const sessions=[before,after].map((dir,k)=>{
 const mod={}, entry=path.resolve(k?'.':oldRoot,'extension/src/Addons.ts')
 new Function('module','require','__dirname',buildSync({entryPoints:[entry],platform:'node',bundle:true,external:['vscode'],write:false}).outputFiles[0].text)(mod,key=>key==='vscode'?{}:require(key),path.resolve(dir))
 return mod.exports.extensionApi().createSession()
})

function stats(raw){
 const a=raw.slice().sort((x,y)=>x-y)
 return {p50:a[50],p95:a[95],raw}
}
;(async()=>{
 const output={node:process.version,platform:process.platform,unit:'ms',samples:101,warmups:12,cases:{}}
 try{
 for(const n of [1,3,8,16]){
   const rows=[[],[]],crossing=[[],[]],control=[[],[]]
   for(let i=0;i<113;i++){
      const results=[]
      for(const k of (i%2?[1,0]:[0,1])){
        const s=sessions[k]
        await s.clear()
        const start=performance.now()
        for(let j=0;j<n;j++)await s.evaluate(j?'x=x+1;':'x='+i+';')
        const second=performance.now()
        const result=await s.evaluate('v=x+(1:16); disp(sum(v))')
        const end=performance.now()
        const next=await s.evaluate('disp(sum(v))')
        const last=performance.now()
        assert.equal(Number(result.text),16*(i+n-1)+136)
        assert.equal(result.text,next.text)
        if(i>=12){
            rows[k].push(end-start)
            crossing[k].push(end-second)
            control[k].push(last-end)
        }
        results.push(await s.saveMat())
      }
      assert.deepEqual(results[0],results[1])
   }
   const record=output.cases[n]={total:rows.map(stats),matrix:crossing.map(stats),next:control.map(stats)}
   console.log(n,Object.fromEntries(Object.entries(record).map(([k,v])=>[k,v.map(x=>[+x.p50.toFixed(5),+x.p95.toFixed(5)])])))
 }
 fs.writeFileSync(file,JSON.stringify(output))
 }finally{sessions.forEach(s=>s.dispose())}
})().catch(err=>{console.error(err);process.exitCode=1})
