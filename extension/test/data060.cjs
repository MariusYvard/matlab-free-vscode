const test=require('node:test')
const assert=require('node:assert/strict')
const path=require('node:path')
const fs=require('node:fs/promises')
const os=require('node:os')
function load(name){
    const mod={exports:{}}
    const code=require('esbuild').buildSync({entryPoints:[path.resolve(__dirname,'../src',name+'.ts')],
        platform:'node',bundle:true,write:false}).outputFiles[0].text
    new Function('module','require',code)(mod,require)
    return mod.exports
}
const {parseVector,sparseProduct,denseProduct,productPreview}=load('MatSparseProduct')
const {handleMatImport,matImportControls}=load('MatImport')
const {inspectLargeMat,readSparse}=load('LargeMat')
const {writeSparse}=load('MatSparseWriter')
const fixtures=path.resolve(__dirname,'../../test/fixtures')
const skip=()=>assert.fail('unexpected import or file picker')
async function temporary(t){
    const dir=await fs.mkdtemp(path.join(os.tmpdir(),'mfv-product-'))
    t.after(()=>fs.rm(dir,{recursive:true,force:true}))
    return dir
}

test('MAT 7.3 • finite vector literals, bounds, no expressions',()=>{
    const x=parseVector('[ 2e+2; -1-.3j, 1.e-2+2E-3i i -j 0 ]',6)
    assert.deepEqual([...x.real],[200,-1,0.01,0,0,0])
    assert.deepEqual([...x.imag],[0,-0.3,0.002,1,-1,0])
    assert.deepEqual([...parseVector('ones',3).real],[1,1,1])
    assert.equal(parseVector('ones',65535).real.length,65535)
    assert.throws(()=>parseVector('ones',65536),/MAT_VECTOR/)
    for(const text of ['','[1;2','[1;2;]','1; ;2','[;1,2]','NaN 1','+Inf 2','1e309 2','1 2e400i',
        '1 2 3','1','[1,2] + [1,2]','1:2','foo()','1+2 3','1;2'+' '.repeat(1048576),null,{},[1,2]]){
        assert.throws(()=>parseVector(text,2),/MAT_VECTOR/)
    }
})

test('MAT 7.3 • complex products, unsorted active rows, compensation and exact cancellations',()=>{
    const item={shape:[6,3],csc:{columns:Uint32Array.of(0,2,5,7),indices:Float64Array.of(3,5,0,3,5,3,5),
        real:Float64Array.of(1e16,4,0,1,-2,-1e16,-2),imag:Float64Array.of(0,-1,2,0,1,0,0)}}
    const product=sparseProduct(item,parseVector('i i i',3),'y')
    assert.deepEqual([...product.csc.indices],[0,3])
    assert.deepEqual([...product.csc.real],[-2,0])
    assert.deepEqual([...product.csc.imag],[0,1])
    assert.deepEqual([...denseProduct(product).imag],[0,0,0,1,0,0])
    const zero=sparseProduct(item,parseVector('0 0 0',3),'z')
    assert.equal(zero.complex,false)
    assert.deepEqual([...zero.csc.columns],[0,0])
    assert.throws(()=>sparseProduct(item,parseVector('ones',2),'bad'),/MAT_VECTOR/)
    for(const value of [Infinity,NaN,Number.MAX_VALUE]){
        item.csc.real[0]=value
        assert.throws(()=>sparseProduct(item,parseVector('2 1 1',3),'bad'),/MAT_NONFINITE/)
    }
})

test('MAT 7.3 • CSC products match direct row-wise complex arithmetic over 48 small systems',()=>{
    for(let n=1;n<=48;n++){
        const m=1+n%13
        const ir=[],re=[],im=[],jc=[0],x={real:new Float64Array(n),imag:new Float64Array(n)}
        const cells=Array.from({length:m},()=>[])
        for(let j=0;j<n;j++){
            x.real[j]=(j*7)%11-5
            x.imag[j]=n%2?j%3:0
            for(let i=0;i<m;i++){
                const a=(i*j+n)%9<3?(i+j)%7-3:0
                const b=n%3&&(i+j)%5===0?i%5-2:0
                cells[i].push([a,b])
                if(a||b){ir.push(i);re.push(a);im.push(b)}
            }
            jc.push(ir.length)
        }
        const product=sparseProduct({shape:[m,n],csc:{indices:ir,columns:jc,real:re,imag:im}},x,'out')
        const y=denseProduct(product)
        cells.forEach((row,i)=>{
            let real=0,imag=0
            row.forEach(([a,b],j)=>{
                real+=a*x.real[j]-b*x.imag[j]
                imag+=a*x.imag[j]+b*x.real[j]
            })
            assert.equal(y.real[i],real)
            assert.equal(y.imag?.[i]??0,imag)
        })
    }
})

test('MAT 7.3 • preview, sparse file and opt-in dense workspace result, cancellation and conflicts',async t=>{
    const input=path.join(fixtures,'data057.mat'),index=await inspectLargeMat(input)
    const source=index.entries.find(e=>e.name==='Z057')
    const controls=matImportControls(source,true)
    for(const key of ['multiply','multiplySave','multiplyInsert','vector','productDest'])assert.ok(controls.includes('"'+key+'"'))
    const msg={vector:'[1+i;2;3;4;5;6;7]',productDest:'out'}
    const run=(mode,patch={},insert=skip,picker=skip,stamp=index.source,stopped=()=>false)=>
        handleMatImport(input,stamp,source,{...msg,mode,...patch},false,stopped,insert,picker)
    const preview='10 × 1 · nnz = 4 · (1) = 8+0i · (2) = 15-15i · (3) = -4+0i · (10) = 49-49i'
    assert.equal(await run('multiply'),preview)
    const dest=path.join(await temporary(t),'out.mat')
    assert.match(await run('multiplySave',{},skip,()=>dest),/Sparse product exported/)
    assert.match(await run('multiplySave',{},skip,()=>dest),/Choose a new file/)
    const exported=await inspectLargeMat(dest)
    assert.equal(exported.entries[0].name,'out')
    const copy=await readSparse(dest,exported.source,exported.entries[0],()=>false)
    assert.equal(productPreview(copy),preview)
    let inserted
    assert.match(await run('multiplyInsert',{},async(...args)=>{inserted=args}),/Dense result imported/)
    assert.deepEqual(inserted.slice(0,3),['out',10,1])
    assert.deepEqual([...inserted[3]],[8,15,-4,0,0,0,0,0,0,49])
    assert.deepEqual([...inserted[4]],[0,-15,0,0,0,0,0,0,0,-49])
    assert.match(await run('multiplySave',{vector:'3 4'}),/Invalid vector/)
    assert.match(await run('multiplySave',{productDest:'../bad'}),/valid MATLAB/)
    assert.match(await run('multiplyInsert',{productDest:'end'}),/valid MATLAB/)
    assert.match(await run('multiplyInsert',{},async()=>{throw Error('MFV_NAME_EXISTS')}),/already in use/)
    assert.match(await run('multiplySave',{},skip,()=>undefined),/cancelled/)
    assert.match(await run('multiply',{},skip,skip,'old'),/changed/)
    assert.match(await run('multiply',{},skip,skip,index.source,()=>true),/trusted/)
})

test('MAT 7.3 • no allocation by height, last row beyond 32 bits survives two file transfers',async t=>{
    const dir=await temporary(t)
    const input=path.join(dir,'tall.mat'),target=path.join(dir,'product.mat'),height=2**32+7
    await writeSparse({kind:'sparse double',name:'A',shape:[height,2],complex:false,
        csc:{columns:Uint32Array.of(0,1,2),indices:Float64Array.of(height-1,height-1),real:Float64Array.of(7,3)}},
        input,()=>false)
    const index=await inspectLargeMat(input),item=index.entries[0]
    assert.doesNotMatch(matImportControls(item,false),/multiplyInsert/)
    const run=mode=>handleMatImport(input,index.source,item,{mode,vector:'1 -2',productDest:'tall'},
        false,()=>false,skip,()=>target)
    assert.match(await run('multiplyInsert'),/Dense import requires/)
    assert.equal(await run('multiply'),height+' × 1 · nnz = 1 · ('+height+') = 1')
    assert.match(await run('multiplySave'),/exported/)
    const copy=await inspectLargeMat(target)
    const y=await readSparse(target,copy.source,copy.entries[0],()=>false)
    assert.deepEqual([...y.csc.indices],[height-1])
    assert.deepEqual([...y.csc.real],[1])
    assert.ok((await fs.stat(target)).size<10000)
    assert.throws(()=>denseProduct(y),/MAT_LIMIT/)
})

test('MAT 7.3 • logical, compressed, all-zero, zero-row and zero-column products',async()=>{
    for(const name of ['L057','gzip057','zero','noRows','noCols','empty059']){
        const file=path.join(fixtures,'sparse059',name+'.mat'),index=await inspectLargeMat(file),item=index.entries[0]
        const result=await handleMatImport(file,index.source,item,{mode:'multiply',vector:item.shape[1]?'ones':'[]'},
            false,()=>false,skip,skip)
        if(name==='L057')assert.equal(result,'10 × 1 · nnz = 4 · (1) = 1 · (2) = 1 · (3) = 1 · (10) = 1')
        else if(name==='gzip057')assert.match(result,/nnz = 4 .* \(10\) = 7/)
        else assert.equal(result,item.shape[0]+' × 1 · nnz = 0')
    }
})
