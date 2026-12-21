// Run against the two MATLAB-generated files, never write to them.
const assert=require('node:assert/strict')
const path=require('node:path')
const mod={}
const code=require('esbuild').buildSync({entryPoints:[path.resolve(__dirname,'../src/LargeMat.ts')],platform:'node',bundle:true,write:false}).outputFiles[0].text
new Function('module','require',code)(mod,require)
;(async()=>{
    for(const name of ['large050','chunks050']){
        const file=path.resolve(process.argv[2],name+'.mat')
        const index=await mod.exports.inspectLargeMat(file)
        const entry=index.entries.find(x=>x.name==='A')
        console.log(name,index.readBytes,entry?.shape)
        assert.ok(index.readBytes<=2*1024*1024)
        assert.deepEqual(entry?.shape,[524289,8])
        const rows=entry.preview.split('\n')
        assert.ok(rows.length>0&&rows.length<=8)
        for(const [i,row] of rows.entries()){
            const values=row.split('\t')
            assert.ok(values.length>0&&values.length<=6)
            values.forEach((v,j)=>assert.equal(v,String(i+1+524289*j)))
        }
        console.log('verified',rows.length,rows[0].split('\t').length)
    }
})().catch(err=>{console.error(err);process.exitCode=1})
