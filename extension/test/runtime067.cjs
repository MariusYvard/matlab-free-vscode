const assert=require('node:assert/strict')
const test=require('node:test')
const {execFile}=require('node:child_process')
const {promisify}=require('node:util')
const {readFile}=require('node:fs/promises')
const {createHash}=require('node:crypto')
const path=require('node:path')

const shape=[256,8], repeatingShape=[32,4]
const classes=['single','single','double','double']
const cases=[
    ['input-size','trial=readout067([1 2])',/incompatible/],
    ['input-nan','trial=readout067(NaN)',/mustBeFinite/],
    ['input-infinite','trial=readout067(Inf)',/mustBeFinite/],
    ['input-complex','trial=readout067(1+2i)',/mustBeReal/],
    ['gain-zero','trial=readout067(2,0)',/mustBePositive/],
    ['gain-negative','trial=readout067(2,-1)',/mustBePositive/],
    ['bias-size','trial=readout067(2,1,[3 4])',/incompatible/],
    ['bias-nan','trial=readout067(2,1,NaN)',/mustBeFinite/],
    ['output-overflow','trial=readout067(1e38,10)',/mustBeFinite/],
    ['method-size','trial=sensor.record([3 4])',/incompatible/],
    ['method-nan','trial=sensor.record(NaN)',/mustBeFinite/],
    ['method-weight','trial=alias.record(2,-1)',/mustBePositive/],
    ['property-size','sensor.Gain=[1 2]',/incompatible/],
    ['property-zero','sensor.Gain=0',/mustBePositive/],
    ['property-nan','sensor.Gain=NaN',/mustBeFinite/],
    ['missing-input','trial=readout067()',/manquant|arguments/i],
    ['extra-input','trial=readout067(1,2,3,4)',/arguments/i],
    ['partial-pair','trial=weighted067(2,1.5)',/incomplet/],
    ['pair-gain','trial=weighted067(2,-1,2)',/mustBePositive/],
    ['pair-size','trial=weighted067(2,[1 2],3)',/incompatible/],
    ['pair-reading','trial=weighted067(2,2,Inf)',/mustBeFinite/]
]

// This independent numerical check also runs when MATLAB is unavailable.
// Both operands of every product after single conversion are dyadic.
function analytical(){
    const columns=Array.from({length:8},()=>[])
    let total=0
    for(let k=1;k<=256;k++){
        const x=(k-128)/16, gain=Math.fround(1+k/100), value=x*gain
        const routed=[x/2,-x,x/2,-x,x+1][k%5]
        total+=value
        total+=2*value
        const row=[Math.fround((x+1/8)*1.25),Math.fround(value+gain/8),
            Math.fround(value-1/8),value,2*value,routed,x-routed,total]
        row.forEach((v,i)=>columns[i].push(v))
    }
    return columns.flat()
}

function repeated(){
    const columns=Array.from({length:4},()=>[])
    for(let i=1;i<=32;i++){
        const base=(i-16)/8
        const one=base+Math.fround(1+i/100)*3
        const two=one-0.75*base
        const three=two+Math.fround(1.1)*(i/4)
        const row=[base,one,two,three]
        row.forEach((v,j)=>columns[j].push(v))
    }
    return columns.flat()
}

function compare(actual,expected,label,rows){
    assert.equal(actual.length,expected.length)
    let signedZeroDifferences=0
    for(let i=0;i<actual.length;i++){
        const a=actual[i], b=expected[i]
        if(!Number.isFinite(a)||a!==b)
            assert.fail(label+' row '+(i%rows+1)+', column '+(Math.floor(i/rows)+1)+': '+a+' vs '+b)
        if(!Object.is(a,b))signedZeroDifferences++
    }
    return {values:actual.length,maxAbsoluteError:0,signedZeroDifferences}
}

async function verify({session,mode,run,source,reference}){
    const engines=[]
    const checkedRuntime=async()=>{
        const info=await session.runtime()
        // Only the automatic worker exposes last. A clear followed by explicit
        // restore may select a different engine. Never match localized prose.
        if(mode==='auto'){
            assert.ok(['wasm','native'].includes(info.last),JSON.stringify(info))
            assert.ok(['wasm','native'].includes(info.engine),JSON.stringify(info))
        }else assert.equal(info.engine,mode)
        engines.push(info)
        return info.engine
    }
    const report=await run(source)
    assert.equal(report.missing,undefined)
    const engine=await checkedRuntime()
    await run(await readFile(path.resolve(__dirname,'../../examples/project067/weights067.m'),'utf8'))
    const result=await session.getMatrix('series')
    const groups=await session.getMatrix('groups')
    assert.deepEqual([result.rows,result.cols],shape)
    assert.deepEqual([groups.rows,groups.cols],repeatingShape)
    assert.equal(result.imag,undefined)
    assert.equal(groups.imag,undefined)
    function check(seriesTarget,groupsTarget,label){
        const series=compare(result.real,seriesTarget,label+' series',shape[0])
        const repeating=compare(groups.real,groupsTarget,label+' groups',repeatingShape[0])
        return {values:series.values+repeating.values,maxAbsoluteError:Math.max(series.maxAbsoluteError,repeating.maxAbsoluteError),
            signedZeroDifferences:series.signedZeroDifferences+repeating.signedZeroDifferences,series,repeating}
    }
    const numerical=check(analytical(),repeated(),'Independent calculation')
    const proof={mode,engine,engines,shape,repeatingShape,classes,numerical,matlab:null,
        sha256:createHash('sha256').update(result.real).update(groups.real).digest('hex')}
    if(reference!=='-'){
        const data=JSON.parse(await readFile(reference,'utf8'))
        assert.match(data.release,/^R?20\d\d[ab]$/)
        assert.deepEqual(data.shape,shape)
        assert.deepEqual(data.repeatingShape,repeatingShape)
        assert.deepEqual(data.classes,classes)
        assert.deepEqual(data.rejected,cases.map(([name])=>name))
        assert.equal(data.identifiers.length,cases.length)
        for(const id of data.identifiers)assert.ok(typeof id==='string'&&id.length>0)
        const decode=hex=>{
            assert.match(hex,/^[0-9a-f]{16}$/i)
            return Buffer.from(hex,'hex').readDoubleBE()
        }
        proof.matlab={release:data.release,...check(data.columnMajorHex.map(decode),data.repeatingHex.map(decode),'MATLAB'),
            rejected:data.rejected}
    }

    // Reject each call after an independent write. A prior write must roll
    // back too, including the underlying object shared by the two aliases.
    await run('one=route067(6,2); assert(one==3);')
    const snapshot=async()=>Buffer.from(await session.call('save','checkpoint-v2'))
    const before=await snapshot()
    assert.match(before.subarray(0,8).toString(),/^MFVS\d{4}$/)
    for(const [name,statement,error] of cases){
        await assert.rejects(run('alias.Gain=7; '+statement+';'),error,name)
        assert.ok((await snapshot()).equals(before),'Rollback failed for '+name)
    }
    proof.rollbackChecks=cases.length

    // Restart the packaged worker, then explicitly import the checkpoint.
    // In both cases the next method call must still mutate the same handle.
    const checkAlias=async()=>{
        await run("alias.Gain=2.5; old=sensor.Total; after=alias.record(4); assert(after==10); assert(sensor.Total==old+10); assert(isa(sensor.Gain,'single'));")
    }
    await session.worker.terminate()
    assert.ok((await snapshot()).equals(before),'Replay changed the committed state')
    await checkAlias()
    await checkedRuntime()
    await session.call('run','clear;')
    await session.call('restoreCheckpoint',before)
    assert.ok((await snapshot()).equals(before),'Explicit restoration changed the committed state')
    await checkAlias()
    proof.recoveredEngine=await checkedRuntime()
    proof.recovery=['worker-replay','checkpoint']
    return proof
}

module.exports=()=>{
    test('0.67 • project argument contracts, switch cells, varargout, rollback and worker replay',
        {timeout:90000},async()=>{
            const {stdout}=await promisify(execFile)(process.execPath,[
                path.join(__dirname,'objects061.cjs'),path.resolve(__dirname,'../out'),'-','067'
            ],{env:{...process.env,MFV_EXPECT:'wasm'},windowsHide:true,timeout:85000})
            const result=JSON.parse(stdout)
            assert.equal(result.engine,'wasm')
            assert.equal(result.numerical.values,2176)
            assert.equal(result.matlab,null)
            assert.equal(result.rollbackChecks,cases.length)
            assert.equal(result.recovery.length,2)
        })
}
module.exports.verify=verify
