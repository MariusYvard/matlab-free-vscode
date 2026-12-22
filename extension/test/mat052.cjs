const test=require('node:test')
const assert=require('node:assert/strict')
const path=require('node:path')
const fs=require('node:fs/promises')
const os=require('node:os')
function load(name){
    const mod={exports:{}}
    const code=require('esbuild').buildSync({entryPoints:[path.resolve(__dirname,'../src',name+'.ts')],platform:'node',bundle:true,write:false}).outputFiles[0].text
    new Function('module','require','__dirname',code)(mod,require,path.resolve(process.env.MFV_TEST_OUT||'out'))
    return mod.exports
}
const {inspectLargeMat}=load('LargeMat')
const {matImportControls,handleMatImport}=load('MatImport')
const fixture=name=>path.resolve(__dirname,'../../test/fixtures',name+'.mat')
const request={mode:'range',row:7,col:5,rows:3,cols:2,dest:'sliceA'}
const read=async(file,name='A')=>{
    const report=await inspectLargeMat(file)
    const entry=report.entries.find(e=>e.name===name)
    assert.ok(entry?.preview)
    return {entry,run:(msg,insert,fr=false,stop=()=>false)=>
        handleMatImport(file,report.source,entry,msg,fr,stop,insert)}
}
test('MAT import • column order, entire variable, target control and unchanged source',async()=>{
    for(const [sample,name,base] of [['compact049','A',1],['compressed049','A',1],
        ['preview049','A',0],['preview049','B',0],['preview049','C',0]]){
        const file=fixture(sample)
        const before=await fs.readFile(file)
        const {entry,run}=await read(file,name)
        assert.match(matImportControls(entry,true),/Importer toute la variable/)
        assert.match(matImportControls(entry,false),/Import range/)
        const inserted=[]
        const add=async(...values)=>inserted.push(values)
        assert.match(await run(request,add),/Imported/)
        assert.match(await run({...request,mode:'all'},add,true),/Import réussi/)
        assert.deepEqual(inserted[0],['sliceA',3,2,Float64Array.from([57,58,59,67,68,69],n=>n+base),undefined])
        assert.deepEqual(inserted[1],['sliceA',10,8,Float64Array.from({length:80},(_,i)=>i+base),undefined])
        assert.deepEqual(await fs.readFile(file),before)
    }
})
test('MAT import • invalid requests, unsafe integers and cancellation cannot write',async()=>{
    const {run}=await read(fixture('preview049'))
    let writes=0
    const add=async()=>{writes++}
    for(const bad of [{rows:4},{rows:0},{cols:1.5},{row:NaN},{col:-1},{mode:'other'},{dest:'if'},
        {dest:'x; clear'},{dest:'x'.repeat(64)},{dest:1},{cols:2**40}]){
        assert.doesNotMatch(await run({...request,...bad},add),/Imported/)
    }
    assert.match(await run(request,add,true,()=>true),/annulé/)
    const integers=await read(fixture('preview049'),'I')
    assert.match(await integers.run(request,add),/safe double/)
    assert.equal(writes,0)
})
test('MAT import • 40 MiB complex level 5, bounded tail access, no clipping or stale reads',async t=>{
    const folder=await fs.mkdtemp(path.join(os.tmpdir(),'mfv052-'))
    t.after(()=>fs.rm(folder,{recursive:true,force:true}))
    const file=path.join(folder,'complex.mat')
    const rows=1310720,bytes=rows*2*8
    const header=Buffer.alloc(184)
    header.write('MATLAB 5.0 MAT-file')
    header.write('IM',126);header[125]=1
    ;[14,56+bytes*2,6,8,2054,0,5,8,rows,2,65537,65,9,bytes].forEach((v,i)=>header.writeUInt32LE(v,128+i*4))
    const handle=await fs.open(file,'wx')
    try{
        await handle.write(header)
        await handle.write(header,176,8,184+bytes)
        const value=Buffer.alloc(16)
        for(const [i,n] of [1,2,-1,-2].entries()){
            value.writeDoubleLE(n)
            value.writeDoubleLE(n*2,8)
            await handle.write(value,0,16,184+(i+1)*rows*8+(i>=2?8:0)-16)
        }
    }finally{await handle.close()}
    const {entry,run}=await read(file)
    assert.doesNotMatch(matImportControls(entry,false),/Import entire/)
    const writes=[]
    const add=async(...args)=>writes.push(args)
    const params={...request,row:rows-2,col:0,rows:2}
    assert.match(await run(params,add),/Imported.*[1-9]\d{2} bytes read/)
    assert.deepEqual(writes[0],['sliceA',2,2,new Float64Array([1,2,2,4]),new Float64Array([-1,-2,-2,-4])])
    assert.match(await run({...params,mode:'all'},add),/bounds/)
    assert.match(await run({...params,row:0,rows:8193},add),/bounds/)
    await fs.utimes(file,new Date(0),new Date(0))
    assert.match(await run(params,add),/File changed/)
    assert.equal(writes.length,1)
})
test('MAT import • binary transfer into a real Rust session does not overwrite existing variables',async t=>{
    const {RustSession}=load('RustSession')
    const session=new RustSession()
    t.after(()=>session.dispose())
    await session.call('run','original=42;')
    const {run}=await read(fixture('compact049'))
    const add=(...args)=>session.insertMatrix(...args)
    assert.match(await run({...request,dest:'original'},add),/Name already in use/)
    assert.deepEqual([...(await session.getMatrix('original')).real],[42])
    const results=await Promise.all([run(request,add),run(request,add)])
    assert.equal(results.filter(s=>s.includes('Imported')).length,1,JSON.stringify(results))
    assert.equal(results.filter(s=>s.includes('already in use')).length,1)
    assert.deepEqual([...(await session.getMatrix('sliceA')).real],[58,59,60,68,69,70])
    assert.deepEqual([...(await session.getMatrix('original')).real],[42])
})
test('MAT 7.3 • only the requested complex product enters the Rust session',async t=>{
    const {RustSession}=load('RustSession')
    const session=new RustSession()
    t.after(()=>session.dispose())
    const {run}=await read(fixture('data057'),'Z057')
    const msg={mode:'multiplyInsert',vector:'[1+i;2;3;4;5;6;7]',productDest:'out'}
    const add=(...args)=>session.insertMatrix(...args)
    assert.match(await run(msg,add),/Dense result imported/)
    assert.match(await run({...msg,vector:'ones'},add),/Name already in use/)
    const result=await session.getMatrix('out')
    assert.deepEqual([result.rows,result.cols],[10,1])
    assert.deepEqual([...result.real],[8,15,-4,0,0,0,0,0,0,49])
    assert.deepEqual([...result.imag],[0,-15,0,0,0,0,0,0,0,-49])
    assert.equal((await session.call('run','disp(exist(\'Z057\',\'var\'))')).text.trim(),'0')
})
