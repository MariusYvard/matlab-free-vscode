const test=require('node:test')
const assert=require('node:assert/strict')
const {buildSync}=require('esbuild')
const library={}
const code=buildSync({stdin:{resolveDir:process.cwd(),contents:`
    export {tracePath} from './src/SignalPath'
    export {intervalStats} from './src/ScopeInterval'
    export {differences} from './src/SurfaceDifference'
    export {orderCells} from './src/Projection'
`},bundle:true,platform:'node',write:false}).outputFiles[0].text
new Function('module',code)(library)
const {tracePath,intervalStats,differences,orderCells}=library.exports
const near=(x,y)=>assert.ok(Math.abs(x-y)<=Math.abs(y)*1e-13, x+' vs '+y)

test('Camera ordering preserves exact painter depths and stable mesh ties as the view rotates',()=>{
    for(const n of [24,511,512,1600,34002]){
        let scratch
        const cells=Array.from({length:n},(_,k)=>({k:k+Math.floor(k/40),depth:0}))
        for(const yaw of [-.72,.24,1.5707963267948966,-2.36]){
            for(const p of cells){
                p.depth=Math.sin(yaw)*(p.k%41)+Math.cos(yaw)*Math.floor(p.k/41)
                if(p.k%7===0)p.depth=1
                if(p.k%9===0)p.depth=1+Number.EPSILON
            }
            const expected=cells.slice().sort((a,b)=>b.depth-a.depth||a.k-b.k)
            const reuse=orderCells(cells,scratch)
            if(scratch)assert.equal(reuse,scratch)
            scratch=reuse
            assert.deepEqual(cells.map(e=>e.k),expected.map(e=>e.k))
        }
    }
})

test('Near-flat and highly clustered surfaces retain every cell on sort fallback',()=>{
    const cells=Array.from({length:1600},(_,i)=>({k:1599-i,depth:i?0.25:1}))
    const compare=(a,b)=>b.depth-a.depth||a.k-b.k
    let scratch
    for(const spread of [0,Number.MIN_VALUE,Number.EPSILON,1]){
        for(const cell of cells)cell.depth=cell.k===1599?1:cell.k*spread
        const expected=cells.slice().sort(compare)
        scratch=orderCells(cells,scratch)
        assert.deepEqual(cells,expected)
        cells.reverse()
    }
    for(const p of cells)p.depth=0
    orderCells(cells,scratch)
    assert.ok(cells.every((cell,i)=>cell.k===i))
})

test('Scope integrates a crossing on the actual time grid, including a repeated time',()=>{
    const t=[0,1,1,4],v=[-1,1,2,2]
    const stats=intervalStats(t,v,0,3)
    assert.deepEqual(stats,intervalStats(t,v,3,0))
    near(stats.rms,Math.sqrt((1/3+12)/4))
    near(stats.integral,6)
    near(stats.average,1.5)
    near(stats.slope,.75)
    assert.equal(intervalStats(t,v,1,2),undefined)
    assert.equal(intervalStats([1,0,2],[0,2,4],0,2),undefined)
    assert.equal(intervalStats([0,2],[NaN,2],0,1),undefined)
})

test('Weighted RMS stays finite for large or tiny amplitudes',()=>{
    for(const scale of [1e-290,1e280,Number.MAX_VALUE]){
        const v=intervalStats([0,2],[-scale,scale],0,1)
        near(v.rms,scale/Math.sqrt(3))
        near(v.slope,scale)
        assert.equal(v.integral,0)
    }
})

test('Topology traversal includes branches and closed loops, separates physical links',()=>{
    const edges=[{from:0,to:1},{from:1,to:2},{from:2,to:1},{from:2,to:3},
        {from:4,to:2,physical:true},{from:4,to:5,physical:true}]
    assert.deepEqual([...tracePath(edges,0,'down').distance],[[0,0],[1,1],[2,2],[3,3]])
    assert.deepEqual([...tracePath(edges,1,'up').links],[0,2,1])
    assert.deepEqual([...tracePath(edges,1,'down',1).links],[1])
    assert.deepEqual([...tracePath(edges,2,'physical').distance],[[2,0],[4,1],[5,2]])
    assert.deepEqual([...tracePath(edges,2,'down').links],[2,3,1])
    assert.equal(tracePath([{from:3,to:3}],3,'down').links.size,1)
})

test('Difference map checks units, coordinates and strict tolerance on signed deviations',()=>{
    const a={rows:2,cols:2,x:[0,0,1,1],y:[0,1,0,1],z:[1,2,3,4],zlabel:'Z (m)'}
    const b={...a,z:[2,0,5,4]}
    const d=differences(a,b,1)
    assert.equal(d.peak,1)
    assert.equal(d.outside,2)
    assert.equal(d.bias,.25)
    assert.equal(d.rms,1.5)
    assert.equal(differences(a,a,0).scale,0)
    for(const payload of [{x:[0,0,2,1]},{zlabel:'Z (s)'},{xlabel:'X (m)'},{z:[Infinity,1,2,3]}]){
        assert.equal(differences(a,{...b,...payload},1),undefined)
    }
    assert.equal(differences(a,b,-1),undefined)
})
