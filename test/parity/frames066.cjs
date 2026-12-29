// Compare MFM1 payloads from packaged workers to independent MATLAB data.
// Other types and N-D results are tested separately via MAT and Rust.
const {Worker}=require('node:worker_threads')
const {resolve}=require('node:path')
const {readFileSync}=require('node:fs')
const {gunzipSync}=require('node:zlib')
const assert=require('node:assert/strict')
const [engine,root]=process.argv.slice(2)
assert.ok(engine==='native'||engine==='wasm')
const worker=new Worker(resolve(root,'extension/out/worker.js'),{workerData:{profile:false,detail:2}})
let pending
worker.on('message',({error,result})=>error?pending.reject(Error(error)):pending.resolve(result))
worker.on('error',e=>{throw e})
const call=(operation,data='')=>new Promise((resolve,reject)=>{
    pending={resolve,reject}
    worker.postMessage({operation,data})
})
async function verify(){
    const cases=JSON.parse(gunzipSync(readFileSync(resolve(__dirname,'contracts066.json.gz'))))
    let frames=0,coefficients=0
    assert.equal(cases.length,6441)
    for(const [expr,dims,kind,re,im] of cases){
        if(kind!=='double'||dims.length!==2||!re.length)continue
        const result=await call('run',Buffer.from('clear; result066='+expr+';'))
        assert.ok(result.vars.some(v=>v.name==='result066'),expr)
        const bytes=Buffer.from(await call('getMatrix','result066'))
        assert.equal(bytes.toString('ascii',0,4),'MFM1')
        assert.deepEqual([bytes.readUInt32LE(4),bytes.readUInt32LE(8)],dims,expr)
        assert.equal(bytes.readUInt32LE(12),im.length?2:1,expr)
        const expected=re.concat(im)
        assert.equal(bytes.length,80+expected.length*8,expr)
        for(let i=0;i<expected.length;i++){
            const item=expected[i]
            const x=bytes.readDoubleLE(80+i*8),y=item==='inf'?Infinity:item==='-inf'?-Infinity:Number(item)
            assert.ok(x===y||(Number.isNaN(x)&&Number.isNaN(y))||
                (Number.isFinite(x)&&Number.isFinite(y)&&Math.abs(x-y)<=2e-11*(.1+Math.abs(y))),expr+' #'+i)
        }
        frames++
        coefficients+=re.length
    }
    assert.equal((await call('runtime')).engine,engine)
    assert.ok(frames>1000)
    console.log(JSON.stringify({engine,frames,coefficients,node:process.version}))
}
verify().catch(e=>{console.error(e);process.exitCode=1}).finally(()=>worker.terminate())
