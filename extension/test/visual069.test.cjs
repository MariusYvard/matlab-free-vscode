const test=require('node:test')
const assert=require('node:assert/strict')
const {buildSync}=require('esbuild')
function load(name){
    const lib={}
    const code=buildSync({entryPoints:['src/'+name+'.ts'],bundle:true,platform:'node',write:false}).outputFiles[0].text
    new Function('module',code)(lib)
    return lib.exports
}
const {cycleStats,findEdge}=load('ScopeThreshold')
const {HorizontalPlane,drawBox}=load('Projection')
const t=[0,1,2,3,5,7,9,10],y=[-1,1,-1,1,-1,1,-1,-1]

test('Scope weights complete cycles by time and excludes partial boundaries',()=>{
    // Rising at 0.5, 2.5, 6 and falling at 1.5, 4, 8 s.
    const result=cycleStats(t,y,0,7,0)
    assert.equal(result.count,2)
    assert.equal(result.period,2.75)
    assert.equal(result.frequency,2/5.5)
    assert.ok(Math.abs(result.duty-250/5.5)<1e-12)
    assert.deepEqual(result,cycleStats(t,y,7,0,0))
    assert.deepEqual(cycleStats(t,y,1,4,0),{count:0})
    assert.deepEqual(cycleStats(t,y,0,3,0),{count:1,period:2,frequency:.5,duty:50})
    assert.equal(cycleStats(t,y,3,3,0),undefined)
    assert.equal(cycleStats([0,2,1],y,0,2,0),undefined)
    assert.equal(cycleStats(t,y,0,7,NaN),undefined)
})

test('Plateaus at the threshold and repeated times do not fabricate periods',()=>{
    const time=[0,1,1,1,2,3,4],values=[0,1,0,1,0,0,1]
    assert.deepEqual(cycleStats(time,values,0,6,0),{count:2,period:1.5,frequency:2/3,duty:100*(2/3)})
    assert.deepEqual(cycleStats([0,1,1,1,1,2],[-1,-1,1,-1,1,1],0,5,0),{count:0})
    for(const scale of [Number.MIN_VALUE,Number.MAX_VALUE]){
        assert.deepEqual(cycleStats([0,1,2,3],[-scale,scale,-scale,scale],0,3,0),
            {count:1,period:2,frequency:.5,duty:50})
    }
})

test('Edge navigation lands on adjacent samples within the current range',()=>{
    assert.deepEqual(findEdge(t,y,7,0,7,-1,0),{index:5,rising:false,time:8})
    assert.deepEqual(findEdge(t,y,5,0,7,1,0),{index:6,rising:false,time:8})
    assert.deepEqual(findEdge(t,y,4,0,7,1,.5),{index:5,rising:true,time:6.5})
    assert.equal(findEdge(t,y,6,6,7,1,0),undefined)
    assert.equal(findEdge(t,y,6,6,7,-1,0),undefined)
    assert.equal(findEdge(t,y,7,0,7,-1,1),undefined)
    assert.deepEqual(findEdge([1,1],[1,-1],0,0,1,1,0),{index:1,rising:false,time:1})
})

function frame(yaw,pitch,unit=240){
    return {co:Math.cos(yaw),si:Math.sin(yaw),cp:Math.cos(pitch),sp:Math.sin(pitch),
        cx:338,cy:205,unit,zScale:.78}
}
function project(v,x,y,z){
    const d=v.si*x+v.co*y
    return {x:v.cx+(v.co*x-v.si*y)*v.unit,y:v.cy-(v.sp*d+v.cp*z*v.zScale)*v.unit,
        depth:v.cp*d-v.sp*z*v.zScale,z}
}
test('Linked projections remain exact with two independent Z scales and viewports',()=>{
    const x=Float64Array.from({length:1681},(_,i)=>Math.sin(i/15)/2)
    const y=Float64Array.from(x,v=>v*v-.35)
    const points=Array.from(x,()=>({x:0,y:0,depth:0,z:0}))
    const plane=new HorizontalPlane(x.length)
    for(const yaw of [-.72,.14,0,Math.PI,0]){
        for(const z of [x,y]){
            const v=frame(yaw,z===x ? .48 : .35,z===x?200:410)
            plane.rotate(x,y,yaw,v.co,v.si,{z,view:v,points})
            for(let i=0;i<points.length;i++)assert.deepEqual(points[i],project(v,x[i],y[i],z[i]))
        }
    }
})
test('Grid geometry preserves all octants, ordering, alpha and edge-only mode',()=>{
    for(const yaw of [0,.5,-.5,2,-2])for(const pitch of [0,.4,-.4,2])for(const grid of [true,false]){
        const v=frame(yaw,pitch),expected=[],actual=[]
        const ctx={beginPath(){},moveTo(x,y){actual.push([x,y])},lineTo(x,y){actual.push([x,y])},
            stroke(){actual.push(this.globalAlpha)}}
        drawBox(ctx,v,grid)
        const far=[v.si*v.cp,v.co*v.cp,-v.sp].map(a=>a>=0 ? .5 : -.5)
        for(let i=0;i<3;i++)for(let j=0;j<=5;j++){
            if(!grid&&j>0&&j<5)continue
            const h=j/5-.5
            for(const pair of [[[h,-.5],[h,.5]],[[-.5,h],[.5,h]]]){
                for(const [a,b] of pair){
                    const q=far.slice()
                    q[(i+1)%3]=a;q[(i+2)%3]=b
                    const p=project(v,...q)
                    expected.push([p.x,p.y])
                }
                expected.push(j===0||j===5 ? .18 : .105)
            }
        }
        assert.deepEqual(actual,expected)
        assert.equal(ctx.globalAlpha,1)
    }
})
