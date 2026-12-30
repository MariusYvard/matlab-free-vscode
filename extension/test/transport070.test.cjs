const test=require('node:test')
const assert=require('node:assert/strict')
const {Worker}=require('node:worker_threads')
const {once}=require('node:events')
const {buildSync}=require('esbuild')
const path=require('node:path')
function load(name){
    const module={}
    const code=buildSync({entryPoints:[require.resolve('../src/'+name+'.ts')],bundle:true,platform:'node',write:false}).outputFiles[0].text
    new Function('module','require','__dirname',code)(module,require,path.resolve(__dirname,'../out'))
    return module.exports
}
test('compact responses require negotiation and never coalesce writes',async()=>{
    for(const deltaText of [false,true]){
        const w=new Worker(require.resolve('../out/worker.js'),{workerData:{scriptText:true,shortSource:true,deltaText}})
        const call=async m=>{const p=once(w,'message');w.postMessage(m);return (await p)[0]}
        try{
            const a=await call('rx=1;')
            assert.equal(typeof a,'string')
            assert.ok(JSON.parse(a).vars.length)
            assert.equal(await call('rx=1;'),deltaText?'':a)
            assert.ok((await call('rassert(0);')).error)
            assert.equal(await call('rx=1;'),deltaText?'':a)
            await call('rx=x+1;')
            await call('rx=x+1;')
            assert.equal((await call('rassert(x==3);')).error,undefined)
            assert.ok(JSON.parse(await call('ry=8;')).vars.length===2)
        }finally{await w.terminate()}
    }
})
test('session replies remain isolated across errors and queued updates',async()=>{
    const {RustSession}=load('RustSession')
    const s=new RustSession(true)
    try{
        await s.runtime()
        const run=source=>s.call('run',source)
        const a=await run('x=eye(3);')
        a.vars.length=0
        await assert.rejects(run('assert(0);'))
        const b=await run('x=eye(3);')
        assert.equal(b.vars.length,1)
        await Promise.all([run('x=x+1;'),run('x=x+1;'),run('assert(x(1,1)==3);')])
    }finally{s.dispose()}
})
test('surface depth bounds preserve painter order and deterministic ties',()=>{
    const {orderCells}=load('Projection')
    let cache
    for(const shape of [i=>i%29,i=>i===5?1:0,i=>Math.cos(i*.33),()=>-1]){
        const cells=Array.from({length:1681},(_,k)=>({k,depth:shape(k)}))
        const values=cells.map(c=>c.depth)
        const expected=cells.slice().sort((a,b)=>b.depth-a.depth||a.k-b.k)
        cache=orderCells(cells,cache,true,Math.min(...values),Math.max(...values))
        assert.deepEqual(cache?.sorted??cells,expected)
    }
})
