// Compare the actual sparse exports with the checked-in MATLAB inputs.
// CLI: node extension/test/data059.cjs test/parity
const assert=require('node:assert/strict')
const path=require('node:path')
const os=require('node:os')
const fs=require('node:fs/promises')
function load(name){
    const mod={}
    const code=require('esbuild').buildSync({entryPoints:[path.resolve(__dirname,'../src',name+'.ts')],
        platform:'node',bundle:true,write:false}).outputFiles[0].text
    new Function('module','require',code)(mod,require)
    return mod.exports
}
const {inspectLargeMat,readSparse}=load('LargeMat')
const {exportSparse}=load('MatSparseWriter')
const {sparseStats}=load('MatSparseStats')
const folder=path.resolve(__dirname,'../../test/fixtures')
const golden=path.join(folder,'sparse059')
async function check(referenceDir,generate=false){
    const ref=referenceDir?JSON.parse(await fs.readFile(path.join(referenceDir,'sparse059.json'),'utf8')):undefined
    const dir=generate?golden:await fs.mkdtemp(path.join(os.tmpdir(),'mfv-059-'))
    if(generate)await fs.mkdir(golden)
    let count=0
    try{
        for(const file of ['data057','arrays057','empty059']){
            const input=path.join(folder,file+'.mat')
            const index=await inspectLargeMat(input)
            for(const item of index.entries.filter(e=>e.kind.startsWith('sparse '))){
                const output=path.join(dir,item.name+'.mat')
                await exportSparse(input,index.source,item,output,()=>false)
                if(!generate)assert.deepEqual(await fs.readFile(output),await fs.readFile(path.join(golden,item.name+'.mat')))
                const original=await readSparse(input,index.source,item,()=>false)
                const copy=await inspectLargeMat(output,undefined,{name:item.name,row:0,col:0,sparse:true})
                assert.deepEqual(copy.entries,[original])
                const stats=sparseStats(original.csc)
                if(ref){
                    const expected=ref[item.name]
                    assert.deepEqual(expected.shape,item.shape)
                    for(const [key,value] of Object.entries(stats)){
                        assert.ok(Math.abs(value-expected[key])<=1e-13*Math.max(1,Math.abs(value)),item.name+' '+key)
                    }
                }
                count++
            }
        }
        assert.equal(count,8)
        console.log(count,'sparse CSC exports checked',ref?'against MATLAB':'locally')
    }finally{
        if(!generate)await fs.rm(dir,{recursive:true,force:true})
    }
}
module.exports=check
if(require.main===module){
    const generate=process.argv[2]==='--generate'
    check(generate?undefined:process.argv[2],generate).catch(error=>{console.error(error);process.exitCode=1})
}
