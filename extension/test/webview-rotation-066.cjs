// Invoke from an isolated Playwright CDP driver on the coupes065.m webview
// before any camera interaction. Compare viewer with the extracted viewer.js
// SHA-256. Do not mix this clock with extension host or output-panel timings.
const assert=require('node:assert/strict')
const {createHash}=require('node:crypto')

module.exports=async function measureRotation(frame){
    const scripts=await frame.evaluate(()=>Array.from(document.scripts,s=>s.textContent)
        .filter(s=>s.includes('figuresReady')&&s.includes('plot-region')))
    assert.equal(scripts.length,1,'Expected one inline MATLAB Free viewer')
    const viewer=createHash('sha256').update(scripts[0]).digest('hex')
    const report=await frame.evaluate(async()=>{
        const raf=()=>new Promise(resolve=>requestAnimationFrame(()=>resolve()))
        const views=[...document.querySelectorAll('.stage canvas')]
        const link=document.querySelector('[data-action=link]')
        const captions=()=>[...document.querySelectorAll('.angles')].map(e=>e.textContent)
        if(views.length!==2||!link||link.getAttribute('aria-pressed')==='true')
            throw Error('Expected two independent surface views')
        await raf();await raf()
        const layout=views.map(c=>[c.clientWidth,c.clientHeight,c.width,c.height])
        if(layout.some(a=>a.some(n=>!n))||document.hidden)throw Error('Invisible webview')
        const key=name=>views[0].dispatchEvent(new KeyboardEvent('keydown',{
            key:name,bubbles:true,cancelable:true
        }))
        const rotate=()=>key('ArrowRight')
        async function time(change){
            await raf()
            const start=performance.now()
            change()
            const sync=performance.now()-start
            await raf()
            const frame=performance.now()-start
            await raf()
            return {sync,frame,twoFrames:performance.now()-start}
        }
        const angles=[]
        function checkPair(){
            const [a,b]=captions()
            if(!a||a!==b||a===angles.at(-1))throw Error('Stationary or divergent cameras')
            angles.push(a)
        }
        const home=captions()
        const initial=await time(rotate)
        const [left,right]=captions()
        if(left===home[0]||right!==home[1])throw Error('Single gesture failed')
        const linked=await time(()=>link.click())
        checkPair()
        if(angles[0]!==left)throw Error('Unexpected shared orientation')
        const first=await time(rotate)
        checkPair()
        const rotations=[]
        for(let i=0;i<120;i++){
            rotations.push(await time(rotate))
            checkPair()
        }
        // Readback can switch Canvas to a software path. Verify movement
        // outside the timing loop only, after all measured gestures.
        const before=views.map(c=>c.toDataURL())
        await time(rotate)
        checkPair()
        const changed=views.map((c,i)=>c.toDataURL()!==before[i])
        key('Home')
        await raf();await raf()
        link.click()
        if(captions().some((a,i)=>a!==home[i])||link.getAttribute('aria-pressed')==='true')
            throw Error('Could not restore initial view')
        return {initial,link:linked,first,rotations,angles,layout,changed,ratio:devicePixelRatio}
    })
    assert.deepEqual(report.changed,[true,true])
    for(const t of [report.initial,report.link,report.first,...report.rotations]){
        assert.ok(t.sync>=0&&t.frame>=t.sync&&t.frame>0&&t.twoFrames>=t.frame)
    }
    return {...report,viewer,unit:'ms'}
}
