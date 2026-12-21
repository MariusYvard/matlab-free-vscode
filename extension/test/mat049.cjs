const test=require('node:test')
const assert=require('node:assert/strict')
const path=require('node:path')
const fs=require('node:fs/promises')
const os=require('node:os')
const {deflateSync}=require('node:zlib')
const code=require('esbuild').buildSync({entryPoints:[path.resolve(__dirname,'../src/LargeMat.ts')],platform:'node',bundle:true,write:false}).outputFiles[0].text
const mod={}
new Function('module','require',code)(mod,require)
const {inspectLargeMat}=mod.exports

function compressed(rows,cols,name){
    const len=rows*cols*8
    const raw=Buffer.alloc(56+len)
    ;[14,48+len,6,8,6,0,5,8,rows,cols,65537,name.charCodeAt(0),9,len].forEach((v,i)=>raw.writeUInt32LE(v,4*i))
    raw.writeDoubleLE(42,56)
    raw.writeDoubleLE(-12.5,56+rows*8)
    const data=deflateSync(raw)
    const tag=Buffer.alloc(8)
    tag.writeUInt32LE(15);tag.writeUInt32LE(data.length,4)
    return Buffer.concat([tag,data])
}
async function fixture(t,...elements){
    const dir=await fs.mkdtemp(path.join(os.tmpdir(),'mfv049-'))
    t.after(()=>fs.rm(dir,{recursive:true,force:true}))
    const target=path.join(dir,'sample.mat')
    const header=Buffer.alloc(128)
    header.write('MATLAB 5.0 MAT-file')
    header.write('IM',126);header[125]=1
    await fs.writeFile(target,Buffer.concat([header,...elements]))
    return target
}
test('Compressed Level 5 • unpadded adjacent elements and prefix of a large matrix',async t=>{
    const file=await fixture(t,compressed(3,2,'A'),compressed(200000,2,'B'),compressed(2,2,'C'))
    const report=await inspectLargeMat(file)
    assert.equal(report.partial,true)
    assert.equal(report.inflated,3)
    assert.equal(report.compressed,0)
    assert.deepEqual(report.entries.map(e=>e.name),['A','B','C'])
    assert.equal(report.entries[0].preview.split('\n')[0],'42\t-12.5')
    assert.deepEqual(report.entries[1].shape,[200000,2])
    assert.equal(report.entries[1].preview,undefined)
    assert.equal(report.entries[2].preview.split('\n')[0],'42\t-12.5')
    assert.ok(report.readBytes<8192)
})
test('Compressed Level 5 • corrupt checksum, cancellation and decompression budget',async t=>{
    const item=compressed(2,2,'A')
    const bad=Buffer.from(item)
    bad[bad.length-1]^=1
    const file=await fixture(t,bad,...Array(18).fill(item))
    const report=await inspectLargeMat(file)
    assert.equal(report.partial,true)
    assert.equal(report.entries.length,15)
    assert.equal(report.compressed,4)
    let n=0
    await assert.rejects(inspectLargeMat(file,()=>++n>3),/Cancelled/)
})
test('MAT import • an incomplete compressed prefix may be previewed but not imported',async t=>{
    const file=await fixture(t,compressed(2000,12,'A'))
    const report=await inspectLargeMat(file)
    assert.ok(report.entries[0].preview)
    await assert.rejects(inspectLargeMat(file,()=>false,{name:'A',row:0,col:0,
        selection:{rows:1,cols:1,put(){assert.fail('Do not decode incomplete prefixes')}}}),/MAT_PREFIX/)
})
require('./mat052.cjs')
