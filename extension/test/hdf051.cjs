const test=require('node:test')
const assert=require('node:assert/strict')
const path=require('node:path')
const fs=require('node:fs/promises')
const {deflateSync}=require('node:zlib')
const load=name=>{
    const mod={exports:{}}
    const code=require('esbuild').buildSync({entryPoints:[path.resolve(__dirname,'../src',name+'.ts')],platform:'node',bundle:true,write:false}).outputFiles[0].text
    new Function('module','require',code)(mod,require)
    return mod.exports
}
const {inspectLargeMat}=load('LargeMat')
const {inspectHdf}=load('LargeHdf')
const fixture=name=>path.resolve(__dirname,'../../test/fixtures',name+'.mat')
test('MAT pages • bottom right in MATLAB R2025b files and gzip, int64 and BE HDF5',async()=>{
    for(const [file,name,base] of [['compact049','A',1n],['compressed049','A',1n],
        ['preview049','A',0n],['preview049','B',0n],['preview049','C',0n],['preview049','I',2n**54n]]){
        const report=await inspectLargeMat(fixture(file),undefined,{name,row:8,col:6})
        assert.deepEqual(report.entries.map(e=>e.name),[name])
        assert.equal(report.entries[0].preview,[68n,69n].map(n=>[n+base,n+10n+base].join('\t')).join('\n'))
        assert.ok(report.readBytes<8192)
    }
})
test('MAT pages • invalid coordinates, unknown name, cancellation',async()=>{
    for(const file of ['compact049','compressed049']){
        const page=(row,col=0,name='A',stop)=>inspectLargeMat(fixture(file),stop,{name,row,col})
        for(const row of [-1,0.5,NaN,10])await assert.rejects(page(row),/invalid page|out of bounds/)
        await assert.rejects(page(0,8),/out of bounds/)
        await assert.rejects(page(0,1,'A',()=>true),/Cancelled/)
        assert.deepEqual((await page(1,1,'Missing')).entries,[])
    }
})
test('MAT pages • cross four DEFLATE tiles and refuse a missing leaf',async()=>{
    const source=await fs.readFile(fixture('preview049'))
    const data=Buffer.concat([source,Buffer.alloc(4096)])
    const tree=data.indexOf(Buffer.from('TREE\x01\x00','latin1'))
    const layout=Buffer.from([3,2,3,0,0,0,0,0,0,0,0,8,0,0,0,10,0,0,0,8,0,0,0])
    layout.writeBigUInt64LE(BigInt(tree-512),3)
    const at=data.indexOf(layout)
    assert.ok(at>512)
    data.writeUInt32LE(4,at+11)
    data.writeUInt32LE(5,at+15)
    data.writeBigUInt64LE(BigInt(data.length),512+(data[520]===0?40:44))
    data.writeUInt16LE(4,tree+6)
    for(let i=0;i<4;i++){
        const pos=tree+24+i*40,addr=source.length+i*1024,x=(i>>1)*4,y=i%2*5
        const tile=Buffer.alloc(160)
        for(let j=0;j<20;j++)tile.writeDoubleLE((x+Math.floor(j/5))*10+y+j%5,j*8)
        const compressed=deflateSync(tile)
        compressed.copy(data,addr)
        data.fill(0,pos,pos+40)
        data.writeUInt32LE(compressed.length,pos)
        data.writeBigUInt64LE(BigInt(x),pos+8)
        data.writeBigUInt64LE(BigInt(y),pos+16)
        data.writeBigUInt64LE(BigInt(addr-512),pos+32)
    }
    const read=()=>inspectHdf(async(at,n)=>data.subarray(at,at+n),data.length,{name:'C',row:4,col:3})
    const result=await read()
    assert.equal(result.entries[0].preview,Array.from({length:6},(_,i)=>[34,44,54,64,74].map(n=>n+i).join('\t')).join('\n'))
    data.writeUInt16LE(3,tree+6)
    assert.equal((await read()).entries[0].preview,undefined)
})
