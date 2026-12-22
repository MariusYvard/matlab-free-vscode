// Read the actual MATLAB v7.3 file created by test/parity/reference.m.
const assert=require('node:assert/strict')
const path=require('node:path')
const fs=require('node:fs/promises')
const {createHash}=require('node:crypto')
const mod={}
const code=require('esbuild').buildSync({entryPoints:[path.resolve(__dirname,'../src/LargeMat.ts')],
    platform:'node',bundle:true,write:false}).outputFiles[0].text
new Function('module','require',code)(mod,require)
;(async()=>{
    const file=path.resolve(process.argv[2],'nested056.mat')
    assert.ok((await fs.stat(file)).size<1024*1024)
    const digest=async()=>createHash('sha256').update(await fs.readFile(file)).digest('hex')
    const before=await digest()
    const preview=async(name,col)=>{
        const index=await mod.exports.inspectLargeMat(file,undefined,{name,row:0,col})
        const item=index.entries[0]
        console.log(name,col,index.readBytes,item)
        assert.ok(index.readBytes<=2*1024*1024)
        assert.equal(item?.name,name)
        return item.preview
    }
    const inner='cell [2×2] {double [2×3], single [1×1]; logical [1×1], double complex [10×8]}'
    assert.equal(await preview('N',0),inner+'\tchar [1×3]')
    assert.equal(await preview('N',1),'char [1×3]')
    assert.equal(await preview('T',0),'r\tp\tm')
    assert.equal(await preview('T',2),'m')
    assert.equal(await digest(),before)
    console.log('verified nested056.mat',before)
})().catch(err=>{console.error(err);process.exitCode=1})
