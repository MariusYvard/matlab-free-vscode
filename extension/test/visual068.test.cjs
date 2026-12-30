const test=require('node:test')
const assert=require('node:assert/strict')
const {buildSync}=require('esbuild')
const path=require('node:path')

function load(name,host){
    const code=buildSync({entryPoints:['src/'+name+'.ts'],platform:'node',bundle:true,external:['vscode'],write:false}).outputFiles[0].text
    const mod={}
    new Function('module','require','__dirname',code)(mod,id=>id==='vscode'?host:require(id),path.resolve('out'))
    return mod.exports
}
const {HorizontalPlane,orderCells}=load('Projection')
const {thresholdStats}=load('ScopeThreshold')

test('Linked projections preserve exact double coordinates and reuse the yaw plane',()=>{
    const n=1681,x=Float64Array.from({length:n},(_,i)=>Math.sin(i/15)/2)
    const y=Float64Array.from(x,v=>v*v-.35)
    const plane=new HorizontalPlane(n)
    let old
    for(const yaw of [-.72,-.72,0,Math.PI,4,0]){
        const c=Math.cos(yaw),s=Math.sin(yaw)
        const result=plane.rotate(x,y,yaw,c,s)
        if(old)assert.equal(old,result)
        old=result
        for(let i=0;i<n;i++){
            assert.equal(result[2*i],c*x[i]-s*y[i])
            assert.equal(result[2*i+1],s*x[i]+c*y[i])
        }
    }
})

test('Borrowed painter order is invalidated on flat and clustered fallbacks',()=>{
    const cells=Array.from({length:1600},(_,k)=>({k,depth:0}))
    let scratch
    for(const f of [Math.cos,()=>0,Math.sin,i=>i===8?1:0,Math.cos]){
        for(const cell of cells)cell.depth=f(cell.k)
        const expected=cells.slice().sort((a,b)=>b.depth-a.depth||a.k-b.k)
        scratch=orderCells(cells,scratch,true)
        assert.deepEqual(scratch?.sorted??cells,expected)
    }
})

test('Scope counts strict transitions, plateaus, unequal steps and instantaneous jumps',()=>{
    const time=[0,2,4,4,5,7,10],y=[-1,1,1,-1,0,0,2]
    const expected={up:2,down:1,firstEdge:1,above:6}
    for(const [a,b] of [[0,6],[6,0]])assert.deepEqual(thresholdStats(time,y,a,b,0),expected)
    assert.deepEqual(thresholdStats(time,y,1,3,0),{up:0,down:1,firstEdge:4,above:2})
    assert.deepEqual(thresholdStats(time,y,0,6,2),{up:0,down:0,firstEdge:undefined,above:0})
    assert.deepEqual(thresholdStats([0,5],[2,12],0,1,6),{up:1,down:0,firstEdge:2,above:3})
})

test('Crossings stay finite at very large and very small amplitudes, invalid grids are rejected',()=>{
    for(const v of [Number.MIN_VALUE,Number.MAX_VALUE]){
        assert.deepEqual(thresholdStats([0,8],[-v,v],0,1,0),{up:1,down:0,firstEdge:4,above:4})
    }
    assert.equal(thresholdStats([0,2,1],[1,1,1],0,2,0),undefined)
    assert.equal(thresholdStats([0,0],[1,1],0,1,0),undefined)
    assert.equal(thresholdStats([0,1],[NaN,1],0,1,0),undefined)
    assert.equal(thresholdStats([0,1],[0,1],0,1,Infinity),undefined)
})

test('An overdue output batch drains once in order, even before timers can run',t=>{
    const writes=[]
    let now=0,shows=0
    const output={append:s=>writes.push(s),dispose(){},show(){shows++}}
    const {RustTools}=load('RustTools',{window:{createOutputChannel:()=>output}})
    t.mock.timers.enable({apis:['setTimeout']})
    t.mock.method(performance,'now',()=>now)
    const tools=new RustTools()
    try{
        tools.reveal()
        tools.write('a');tools.write('b')
        now=12
        tools.write('c')
        assert.deepEqual(writes,['a','bc'])
        tools.write('d')
        t.mock.timers.tick(8)
        assert.deepEqual(writes,['a','bc','d'])
        now=260
        tools.write('e');tools.reveal()
        assert.equal(shows,1)
        t.mock.timers.tick(200)
        tools.reveal()
        assert.equal(shows,2)
        assert.deepEqual(writes,['a','bc','d','e'])
    }finally{tools.dispose()}
})
