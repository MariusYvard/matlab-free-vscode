const test=require('node:test')
const assert=require('node:assert/strict')
const path=require('node:path')
const fs=require('node:fs/promises')
const sample=path.resolve(__dirname,'../../test/fixtures/complex-h5py054.mat')
function load(name){
    const mod={exports:{}}
    const code=require('esbuild').buildSync({entryPoints:[path.resolve(__dirname,'../src',name+'.ts')],
        platform:'node',bundle:true,write:false}).outputFiles[0].text
    new Function('module','require',code)(mod,require)
    return mod.exports
}
const {inspectLargeMat}=load('LargeMat')
const {inspectHdf}=load('LargeHdf')
const {handleMatImport}=load('MatImport')
test('MAT 7.3 • complex doubles and big-endian compressed singles, pagination and binary planes',async()=>{
    const report=await inspectLargeMat(sample)
    assert.deepEqual(report.entries.map(e=>[e.name,e.kind,e.complex]),[['A','double',true],['Z','single',true]])
    assert.equal(report.other,1)
    for(const entry of report.entries){
        const page=await inspectLargeMat(sample,undefined,{name:entry.name,row:4,col:3})
        const cells=page.entries[0].preview.split('\n').map(s=>s.split('\t'))
        assert.deepEqual(cells[0],['34.25+6i','44.25-4i','54.25-14i','64.25-24i','74.25-34i'])
        assert.equal(cells[5][4],'79.25-39i')
        assert.ok(page.readBytes<=2*1024*1024)
        const writes=[]
        const commit=async(...args)=>writes.push(args)
        const msg={mode:'range',row:4,col:3,rows:2,cols:2,dest:'part'}
        assert.match(await handleMatImport(sample,report.source,entry,msg,false,()=>false,commit),/Imported/)
        assert.deepEqual(writes[0],['part',2,2,new Float64Array([34.25,35.25,44.25,45.25]),new Float64Array([6,5,-4,-5])])
        assert.match(await handleMatImport(sample,report.source,entry,{...msg,mode:'all'},false,()=>false,commit),/Imported/)
        assert.deepEqual([...writes[1][3]],Array.from({length:80},(_,i)=>i+.25))
        assert.deepEqual([...writes[1][4]],Array.from({length:80},(_,i)=>40-i))
    }
})
test('MAT 7.3 • reject overlaps, non-scalar fields and incorrect compound member names',async()=>{
    const source=await fs.readFile(sample)
    const start=source.indexOf(Buffer.from('real\x00\x00\x00\x00'))
    assert.ok(start>512)
    const cycle=Buffer.from(source)
    const continuation=cycle.indexOf(Buffer.from([16,0,16,0,0,0,0,0]),start+120)
    assert.ok(continuation>start)
    cycle.writeBigUInt64LE(BigInt(start-512),continuation+8)
    await assert.rejects(inspectHdf(async(at,len)=>cycle.subarray(at,at+len),cycle.length),/invalid/)
    for(const delta of [0,12,60,68,100]){
        const bytes=Buffer.from(source)
        bytes[start+delta]^=1
        const result=await inspectHdf(async(at,len)=>bytes.subarray(at,at+len),bytes.length)
        assert.deepEqual(result.entries.map(e=>e.name),['Z'])
    }
})
