const test=require('node:test')
const assert=require('node:assert/strict')
const path=require('node:path')
const fs=require('node:fs/promises')
function load(moduleName){
    const mod={exports:{}}
    const code=require('esbuild').buildSync({entryPoints:[path.resolve(__dirname,'../src',moduleName+'.ts')],platform:'node',bundle:true,write:false}).outputFiles[0].text
    new Function('module','require',code)(mod,require)
    return mod.exports
}
const {inspectHdf}=load('LargeHdf')
const {inspectLargeMat}=load('LargeMat')
const sample=path.resolve(__dirname,'../../test/fixtures/preview049.mat')
const decode=b=>inspectHdf(async(at,len)=>b.subarray(at,at+len),b.length)

test('MAT 7.3 • real HDF5, column order, BE floats, exact int64, gzip and skipped links',async t=>{
    const target=process.env.MFV_HDF_SAMPLE||sample
    const file=await fs.open(target,'r')
    t.after(()=>file.close())
    const {size}=await file.stat()
    let bytes=0
    const result=await inspectHdf(async(at,len)=>{
        assert.ok(at>=512&&len>0&&len<=65536&&at+len<=size)
        bytes+=len
        const data=Buffer.alloc(len)
        assert.equal((await file.read(data,0,len,at)).bytesRead,len)
        return data
    },size)
    assert.ok(bytes<8192)
    const rows=size>32*1024*1024?524289:10
    assert.equal(result.other,3)
    assert.equal(result.partial,true)
    assert.deepEqual(result.entries.map(x=>x.name),['A','B','C','I'])
    for(const entry of result.entries){
        const n=entry.name==='A'?rows:10
        assert.deepEqual(entry.shape,[n,8])
        assert.equal(entry.kind,{A:'double',B:'single',C:'double',I:'int64'}[entry.name])
        const base=entry.name==='I'?2n**54n:0n
        assert.equal(entry.preview,Array.from({length:8},(_,i)=>
            Array.from({length:6},(_,j)=>String(base+BigInt(i+n*j))).join('\t')).join('\n'))
    }
    const report=await inspectLargeMat(target)
    assert.equal(report.format,'HDF5')
    assert.deepEqual(report.entries,result.entries)
    assert.equal(report.readBytes,bytes+128)
    t.diagnostic(size+' bytes on disk, '+report.readBytes+' bytes read including the MAT header')
})

test('MAT 7.3 • invalid superblock, truncation, cycle, oversized offset and cancellation',async()=>{
    const b=await fs.readFile(sample)
    await assert.rejects(decode(b.subarray(0,-1)),/HDF5/)
    const changed=Buffer.from(b)
    changed[512]=0
    await assert.rejects(decode(changed),/HDF5/)
    const tree=Number(b.readBigUInt64LE(512+80))
    for(const addr of [BigInt(tree),2n**60n]){
        const bad=Buffer.from(b)
        bad.writeBigUInt64LE(addr,512+tree+32)
        await assert.rejects(decode(bad),/HDF5/)
    }
    // The compressed first chunk describes only 640 bytes. Reject a valid
    // DEFLATE stream which would expand past that size.
    const index=b.indexOf(Buffer.from('TREE\x01\x00','latin1'))
    assert.ok(index>512)
    const tooBig=require('node:zlib').deflateSync(Buffer.alloc(65536))
    const chunk=Buffer.from(b)
    chunk.writeUInt32LE(tooBig.length,index+24)
    tooBig.copy(chunk,512+Number(chunk.readBigUInt64LE(index+56)))
    await assert.rejects(decode(chunk),/HDF5/)
    await assert.rejects(inspectHdf(async()=>{throw Error('Cancelled')},b.length),/Cancelled/)
})

// Generated from reshape(1:80,10,8) by MATLAB R2025b, test/parity/reference.m.
// Exercise the same bounded reader as for a small dataset in a large file.
test('MATLAB R2025b • compact HDF5 and compressed level 5 preview, malformed size',async()=>{
    const expected=Array.from({length:8},(_,i)=>Array.from({length:6},(_,j)=>i+1+j*10).join('\t')).join('\n')
    for(const name of ['compact049','compressed049']){
        const file=path.join(path.dirname(sample),name+'.mat')
        const result=await inspectLargeMat(file)
        const entry=result.entries.find(e=>e.name==='A')
        assert.deepEqual(entry.shape,[10,8])
        assert.equal(entry.preview,expected)
        if(name==='compact049'){
            const data=await fs.readFile(file)
            const at=data.indexOf(Buffer.from([3,0,128,2,0,0,0,0,0,0,240,63]))
            assert.ok(at>=0)
            data.writeUInt16LE(639,at+2)
            await assert.rejects(decode(data),/HDF5/)
        }
    }
})
require('./hdf051.cjs')
require('./hdf054.cjs')
