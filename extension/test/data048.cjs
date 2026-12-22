const test=require('node:test')
const assert=require('node:assert/strict')
const path=require('node:path')
const fs=require('node:fs/promises')
const os=require('node:os')
function load(name){
    const code=require('esbuild').buildSync({entryPoints:[path.resolve(__dirname,'../src',name+'.ts')],platform:'node',bundle:true,write:false}).outputFiles[0].text
    const mod={exports:{}}
    new Function('module','require',code)(mod,require)
    return mod.exports
}
const {inspectLargeMat}=load('LargeMat')
const {matrixWindow}=load('MatrixWindow')
const {analyzeCompatibility}=load('CompatibilityScan')
const {Dependencies}=load('Dependencies')
require('./variables053.cjs')
require('./data060.cjs')
test('dependencies • file edges, optional products, aliases, fields, comments, variables and shadowing',()=>{
    const report=new Dependencies(false)
    const source="A=fft(x); tf(1,[1 1]); fmincon(x); dsp.FIRFilter(); helper(x); % fsolve(x)\n'lsim(x)'; obj.pca(x); fit=1; fit(1);\nfunction y=butter(x)\ny=x;\nend"
    const names=new Set(['fft','tf','helper'])
    analyzeCompatibility(source,{names,binaries:new Map(),onCall:n=>report.observe('demo.m',n,names.has(n),n==='helper'?'lib/helper.m':undefined)},false)
    const text=report.summary().join('\n')
    assert.match(text,/Control System Toolbox · tf · partial catalog/)
    assert.match(text,/Optimization Toolbox · fmincon · review/)
    assert.match(text,/DSP System Toolbox/)
    assert.match(text,/helper → lib\/helper.m/)
    assert.doesNotMatch(text,/Curve Fitting|Statistics|Signal Processing|lsim|fsolve/)
})
test('matrix • pages use MATLAB column order and preserve imaginary signs',()=>{
    const m={rows:15,cols:8,real:Float64Array.from({length:120},(_,i)=>i),imag:new Float64Array(120)}
    m.imag[103]=-4
    const page=matrixWindow(m,12,6)
    assert.equal(page.cells.length,3)
    assert.deepEqual(page.cells[1],['103-4i','118+0i'])
    for(const n of [-1,15,2.1,NaN])assert.throws(()=>matrixWindow(m,n,0))
})
// A 40 MiB sparse fixture, only the header and two rows need physical writes.
async function fixture(t,le){
    const dir=await fs.mkdtemp(path.join(os.tmpdir(),'mfv-mat-'))
    t.after(()=>fs.rm(dir,{recursive:true,force:true}))
    const target=path.join(dir,'sample.mat')
    const b=Buffer.alloc(192),rows=2621440,size=rows*2*8
    b.write('MATLAB 5.0 MAT-file')
    b.write(le?'IM':'MI',126)
    b[le?125:124]=1
    const put=(offset,...ns)=>ns.forEach((v,i)=>le?b.writeUInt32LE(v,offset+4*i):b.writeUInt32BE(v,offset+4*i))
    put(128,14,48+size,6,8,6,0,5,8,rows,2,65537)
    b[172]=65
    put(176,9,size)
    if(le)b.writeDoubleLE(42,184)
    else b.writeDoubleBE(42,184)
    const file=await fs.open(target,'w')
    try{
        await file.write(b)
        const tail=Buffer.alloc(8)
        if(le)tail.writeDoubleLE(-12.5)
        else tail.writeDoubleBE(-12.5)
        await file.write(tail,0,8,184+rows*8)
        await file.truncate(184+size)
    }finally{await file.close()}
    return target
}
for(const le of [true,false])test('MAT • streaming preview of 40 MiB, bounded read, no import, '+(le?'LE':'BE'),async t=>{
    const target=await fixture(t,le)
    const report=await inspectLargeMat(target)
    assert.ok(report.readBytes<512)
    assert.deepEqual(report.entries[0].shape,[2621440,2])
    assert.equal(report.entries[0].name,'A')
    assert.equal(report.entries[0].preview.split('\n')[0],'42\t-12.5')
    await assert.rejects(inspectLargeMat(target,()=>true),/Cancelled/)
    await fs.truncate(target,192)
    await assert.rejects(inspectLargeMat(target),/invalid/)
})
test('MAT • missing v7.3 signature and corrupt compressed stream',async t=>{
    const target=await fixture(t,true)
    const head=Buffer.alloc(140)
    head.write('IM',126);head[125]=2
    await fs.writeFile(target,head)
    await assert.rejects(inspectLargeMat(target),/7.3/)
    head[125]=1;head.writeUInt32LE(15,128);head.writeUInt32LE(4,132)
    await fs.writeFile(target,head)
    const summary=await inspectLargeMat(target)
    assert.equal(summary.compressed,1)
    assert.equal(summary.entries.length,0)
})

const cells055=path.resolve(__dirname,'../../test/fixtures/cells055.mat')
test('MAT 7.3 • sparse CSC statistics and eight byte-identical exports, including zero extents',async()=>{
    await require('./data059.cjs')()
    const {handleMatImport,matImportControls}=load('MatImport')
    for(const [file,name,pattern] of [
        ['data057','S057',/^nnz = 4 · Sum = 14 · Frobenius = 9\.69535.+ · 1-norm = 7$/],
        ['data057','Z057',/^nnz = 4 · Sum = 14-14i · Frobenius = 13\.7113/],
        ['arrays057','zero',/^nnz = 0 · Sum = 0 · Frobenius = 0 · 1-norm = 0$/],
        ['empty059','noRows',/^nnz = 0 · Sum = 0 · Frobenius = 0 · 1-norm = 0$/]
    ]){
        const source=path.join(path.dirname(cells055),file+'.mat')
        const report=await inspectLargeMat(source),entry=report.entries.find(e=>e.name===name)
        const controls=matImportControls(entry,true)
        assert.match(controls,/data-import="stats"/)
        if(entry.shape.includes(0))assert.doesNotMatch(controls,/data-import="range"/)
        const run=stamp=>handleMatImport(source,stamp,entry,{mode:'stats'},false,()=>false,()=>assert.fail(),()=>assert.fail())
        assert.match(await run(report.source),pattern)
        assert.match(await run('outdated'),/changed/)
    }
})
test('MAT 7.3 • sparse zero extents reject nonzero pointers and norms scale without overflow',async()=>{
    const {inspectSparse}=load('HdfSparse')
    const {sparseStats}=load('MatSparseStats')
    const empty={size:0,complex:false,read:()=>assert.fail()}
    const jc={size:3,complex:false,read:async()=>null,real:(_,i)=>i===1?1:0}
    await assert.rejects(inspectSparse('A',0,'double',jc,empty,empty),/sparse indices/)
    const stats=values=>sparseStats({real:values,columns:[0,values.length]})
    assert.equal(stats([1e16,1,-1e16]).real,1)
    // Decimal 3e200 and 4e200 round independently in binary64.
    assert.equal(stats([3e200,4e200]).fro,Math.hypot(3e200,4e200))
    assert.equal(stats([3e-200,4e-200]).fro,Math.hypot(3e-200,4e-200))
    assert.equal(stats([3*2**666,4*2**666]).fro,5*2**666)
    assert.equal(stats([0,-0,1]).nnz,1)
    assert.ok(Number.isNaN(stats([Infinity,NaN]).fro))
    assert.equal(stats([Infinity]).fro,Infinity)
})
test('MAT 7.3 • sparse CSC export preserves indices, logical and complex values, never overwrites',async t=>{
    const {handleMatImport,matImportControls}=load('MatImport')
    const dir=await fs.mkdtemp(path.join(os.tmpdir(),'mfv-csc-'))
    t.after(()=>fs.rm(dir,{recursive:true,force:true}))
    const folder=path.dirname(cells055)
    for(const source of ['arrays057.mat','data057.mat']){
        const file=path.join(folder,source),before=await fs.readFile(file)
        const index=await inspectLargeMat(file)
        for(const entry of index.entries.filter(e=>e.kind.startsWith('sparse '))){
            assert.match(matImportControls(entry,false),/data-import="sparse"/)
            const target=path.join(dir,entry.name+'.mat')
            const write=(picker,stamp=index.source)=>handleMatImport(file,stamp,entry,{mode:'sparse',dest:'ignored'},
                false,()=>false,()=>assert.fail('dense insertion attempted'),async()=>picker)
            assert.match(await write(undefined),/cancelled/)
            assert.match(await write(target,'outdated'),/changed/)
            assert.match(await write(file),/new file/)
            assert.match(await write(target),/exported/)
            assert.match(await write(target),/new file/)
            const read=async pathname=>{
                const result=await inspectLargeMat(pathname,undefined,{name:entry.name,row:0,col:0,sparse:true})
                assert.equal(result.entries.length,1)
                assert.ok(result.entries[0].csc)
                assert.equal(result.entries[0].preview,undefined)
                return result.entries[0]
            }
            assert.deepEqual(await read(target),await read(file))
            if(entry.name==='Z057')assert.deepEqual(await fs.readFile(target),await fs.readFile(path.join(folder,'sparse058.mat')))
            if(entry.name==='zero')assert.ok((await fs.stat(target)).size<4096)
        }
        assert.deepEqual(await fs.readFile(file),before)
    }
})
test('MAT 7.3 • sparse export enforces column and coefficient budgets before payload access',async()=>{
    const {inspectSparse}=load('HdfSparse')
    const page={name:'A',row:0,col:0,sparse:true}
    const noPayload={size:65537,complex:false,read:()=>assert.fail('payload read')}
    await assert.rejects(inspectSparse('A',1e9,'double',noPayload,noPayload,noPayload,page),/MAT_LIMIT/)
    const jc={size:2,complex:false,read:async start=>start,real:(start,i)=>65537*(start+i)}
    await assert.rejects(inspectSparse('A',1e9,'double',jc,noPayload,noPayload,page),/MAT_LIMIT/)
})
test('MAT 7.3 • paged structure array and billion-row zero sparse without dense expansion',async()=>{
    const file=path.join(path.dirname(cells055),'arrays057.mat')
    const index=await inspectLargeMat(file)
    const [records,zero]=index.entries
    assert.deepEqual(records.shape,[1,2])
    assert.equal(records.preview,'{gain single [1×1], signal double [2×3]}\t{gain double [2×3], signal single [1×1]}')
    const page=await inspectLargeMat(file,undefined,{name:'records',row:0,col:1})
    assert.equal(page.entries[0].preview,records.preview.split('\t')[1])
    assert.deepEqual(zero.shape,[1000000000,3])
    const end=await inspectLargeMat(file,undefined,{name:'zero',row:999999999,col:2})
    assert.equal(end.entries[0].preview,'0')
    assert.ok(end.readBytes<8192)
})
test('MAT 7.3 • nested structures, sparse real and complex windows, import and source integrity',async()=>{
    const folder=path.dirname(cells055)
    await require('./data057.cjs')(folder)
    const file=path.join(folder,'data057.mat')
    const index=await inspectLargeMat(file)
    const entry=name=>index.entries.find(e=>e.name===name)
    assert.equal(entry('gzip057').preview,entry('S057').preview)
    assert.equal(entry('L057').kind,'sparse logical')
    assert.equal(entry('L057').preview.split('\n')[2].split('\t')[0],'1')
    assert.equal((await inspectLargeMat(file,undefined,{name:'gzip057',row:9,col:6})).entries[0].preview,'7')
    await assert.rejects(inspectLargeMat(file,undefined,{name:'S057',row:10,col:0}),/bounds/)
    await assert.rejects(inspectLargeMat(file,undefined,{name:'record057',row:0,col:0,selection:{}}),/preview only/)
})
test('MAT 7.3 • invalid CSC and non-monotone row indices fail before import',async()=>{
    const {inspectHdf}=load('LargeHdf')
    const raw=await fs.readFile(path.join(path.dirname(cells055),'data057.mat'))
    for(const [array,index,bad] of [
        [[0,2,2,3,3,3,3,4],2,1],[[0,2,2,3,3,3,3,4],7,5],[[0,2,1,9],1,0],[[0,2,1,9],1,10]
    ]){
        const bytes=Buffer.from(raw)
        const match=Buffer.alloc(array.length*8)
        array.forEach((v,i)=>match.writeBigUInt64LE(BigInt(v),8*i))
        for(let pos=bytes.indexOf(match);pos>=0;pos=bytes.indexOf(match,pos+match.length))
            bytes.writeBigUInt64LE(BigInt(bad),pos+8*index)
        let writes=0
        const selection={rows:3,cols:3,put(){writes++}}
        await assert.rejects(inspectHdf(async(at,len)=>bytes.subarray(at,at+len),bytes.length,
            {name:'S057',row:0,col:0,selection}),/sparse indices/)
        assert.equal(writes,0)
    }
})
test('MAT 7.3 • nested gzip cells, shared targets, cycle, UTF-16 pagination and no implicit import',async()=>{
    const file=path.resolve(__dirname,'../../test/fixtures/nested056.mat')
    const {matImportControls,handleMatImport}=load('MatImport')
    const before=await fs.readFile(file)
    const index=await inspectLargeMat(file)
    assert.ok(index.readBytes<=2*1024*1024)
    assert.equal(index.partial,true)
    const [cells,text]=index.entries
    const inner='cell [2×2] {double [2×3], cell [1×3]; char [1×6], ∅}'
    assert.equal(cells.preview,[inner,inner,'char [1×6]'].join('\t'))
    const select=(name,col,selection)=>inspectLargeMat(file,()=>false,{name,row:0,col,selection})
    assert.equal((await select('N',1)).entries[0].preview,inner+'\tchar [1×6]')
    assert.equal(text.preview,'r\tp\tm\tU+0009\té\tU+D800')
    assert.equal((await select('T',4)).entries[0].preview,'é\tU+D800')
    await assert.rejects(select('T',0,{rows:1,cols:1}),/preview only/)
    assert.match(matImportControls(text,true),/UTF-16/)
    assert.equal(await handleMatImport(file,index.source,text,{dest:'B',mode:'all'},false,()=>false,()=>assert.fail()),'Read-only characters.')
    assert.deepEqual(await fs.readFile(file),before)
})
test('MAT 7.3 • bounded one-level cell metadata, gzip pages, no reference imports',async()=>{
    const {matImportControls,handleMatImport}=load('MatImport')
    const index=await inspectLargeMat(cells055)
    assert.deepEqual(index.entries.map(x=>x.name),['C','D'])
    for(const entry of index.entries){
        assert.equal(entry.kind,'cell')
        assert.deepEqual(entry.shape,[10,2])
        assert.equal(entry.preview.split('\n')[0],'double [2×3]'+(entry.name==='C'?'\tdouble complex [1×1]':''))
        assert.match(matImportControls(entry,true),/Aperçu uniquement/)
        assert.doesNotMatch(matImportControls(entry,false),/data-import/)
        const response=await handleMatImport(cells055,index.source,entry,{dest:'B',mode:'all'},false,()=>false,()=>assert.fail())
        assert.equal(response,'Read-only cells.')
        const page={name:entry.name,row:1,col:0}
        const view=await inspectLargeMat(cells055,()=>false,page)
        assert.ok(view.readBytes<8192)
        assert.equal(view.entries[0].preview.split('\n')[0],'single [1×1]\tdouble [2×3]')
        const tail=await inspectLargeMat(cells055,()=>false,{...page,row:8,col:1})
        assert.equal(tail.entries[0].preview,'cell [10×2]\n∅')
        await assert.rejects(inspectLargeMat(cells055,()=>false,{...page,selection:{rows:1,cols:1}}),/preview only/)
    }
})
test('MAT 7.3 • out-of-file cell references never reach the reader',async()=>{
    const {inspectHdf}=load('LargeHdf')
    const raw=await fs.readFile(cells055)
    // Distinguish the repeated HDF object offsets from 64-byte metadata reads.
    let replaced=false
    await assert.rejects(inspectHdf(async(at,len)=>{
        assert.ok(at>=512&&at+len<=raw.length)
        if(len===64&&raw.readBigUInt64LE(at)>0n&&raw.readBigUInt64LE(at)!==raw.readBigUInt64LE(at+8)&&
            [2,3,4,5,6,7].every(i=>raw.readBigUInt64LE(at+i*8)===raw.readBigUInt64LE(at))){
            replaced=true
            return Buffer.alloc(64,255)
        }
        return raw.subarray(at,at+len)
    },raw.length,{name:'C',row:0,col:0}),/HDF5/)
    assert.equal(replaced,true)
})
