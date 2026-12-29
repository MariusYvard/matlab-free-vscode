// Run in extension with Playwright, against a trusted extracted viewer.
// Compare every RGBA byte with an independent, forced full reconstruction.
const {chromium}=require('playwright')
const {buildSync}=require('esbuild')
const assert=require('node:assert/strict')
const fs=require('node:fs'),path=require('node:path')
const sha=bytes=>require('node:crypto').createHash('sha256').update(bytes).digest('hex')
const [out,dest]=process.argv.slice(2)
const viewer=fs.readFileSync(path.join(out,'viewer.js'),'utf8')
const style={}
new Function('module',buildSync({entryPoints:['src/ViewerStyle.ts'],platform:'node',bundle:true,write:false}).outputFiles[0].text)(style)

async function compare(){
    const canvases=()=>[...document.querySelectorAll('#plot-region canvas')]
    let revision=0,localCopies=0,linkedFrames=0
    const draw=CanvasRenderingContext2D.prototype.drawImage
    CanvasRenderingContext2D.prototype.drawImage=function(...args){
        if(args.length===9&&args[0] instanceof HTMLCanvasElement)localCopies++
        return draw.apply(this,args)
    }
    const frames=[],assert=(ok,message)=>{if(!ok)throw Error(message)}
    const key=(canvas,key)=>canvas.dispatchEvent(new KeyboardEvent('keydown',{key,bubbles:true}))
    const raf=()=>new Promise(r=>requestAnimationFrame(r))
    const emit=(spec,values)=>window.dispatchEvent(new MessageEvent('message',{data:{type:'figures',revision:++revision,spec,values:values.buffer}}))
    const image=c=>c.getContext('2d').getImageData(0,0,c.width,c.height).data
    const labels=()=>[...document.querySelectorAll('footer')].map(e=>e.innerText).join('|')
    const same=(a,b)=>a.length===b.length&&a.every((v,i)=>v===b[i])
    for(const [rows,cols] of [[2,9],[7,4],[33,41],[41,41]]){
        const n=rows*cols
        const data=new Float64Array(6*n)
        const spec=['surf','mesh'].map((kind,i)=>({kind,rows,cols,x:n,y:n,z:n,layout:[1,2,i+1],title:'Field '+i}))
        for(let i=0;i<n;i++){
            const row=i%rows,col=Math.floor(i/rows)
            data[i]=col
            data[n+i]=row
            data[2*n+i]=Math.sin(i/3)*Math.cos(col)
        }
        data.set(data.subarray(0,3*n),3*n)
        emit(spec,data)
        await raf()
        // The same backing buffer is modified repeatedly to catch aliasing.
        const m=Math.floor(n/2)
        // No camera gesture before the local edits. These cases exercise
        // overlap with the background grid and other occluding faces.
        for(const [name,mutate] of [
            ['local peak',()=>{data[2*n+m]=.86;data[5*n+m]=-.75}],
            ['local valley',()=>{data[2*n+m]=-.75;data[5*n+m]=.88}],
            ['local cluster',()=>{for(const i of [m-1,m,m+1])data[2*n+i]=data[5*n+i]=.21}],
            ['local edge',()=>{data[2*n]=.17;data[6*n-1]=-.5}],
            ['interior X',()=>{data[m]+=.21}],
            ['interior Y',()=>{data[4*n+m]-=.17}],
            ['new min X',()=>{data[3*n]=-19}],
            ['new max Y',()=>{data[n+m]=105}],
            ['new min Z',()=>{data[2*n+m]=-87}],
            ['constant Z',()=>data.fill(3,5*n,6*n)],
            ['constant X',()=>data.fill(4,0,n)],
            ['deformed XYZ',()=>{for(let i=0;i<6*n;i++)data[i]=Math.sin((i+1)*.39)+Math.cos(i*.09)}],
            ['shared vertex positions',()=>{for(let i=0;i<n;i++)data[3*n+i]=data[i]=i%2}],
            ['no change',()=>{}]
        ]){
            const old=canvases()
            if(!name.startsWith('local')){
                key(old[0],'ArrowRight')
                key(old[1],'+')
                await raf()
            }
            mutate()
            emit(spec,data)
            assert(canvases().every((e,i)=>e===old[i]),'Unexpected teardown '+name)
            const actual=old.map(image),captions=labels()
            // A pinned measurement explicitly invalidates the reuse path.
            key(old[0],'Enter')
            emit(spec,data)
            assert(canvases().every((e,i)=>e!==old[i]),'Expected teardown '+name)
            assert(labels()===captions,'Stale bounds '+name)
            canvases().forEach((el,i)=>assert(same(actual[i],image(el)),'Image mismatch '+name+' '+rows+'x'+cols+' '+i))
            frames.push({name,rows,cols,comparedBytes:actual[0].length+actual[1].length})
        }
        const before=canvases()
        spec[0].title='Renamed'
        emit(spec,data)
        assert(before[0]!==canvases()[0]&&document.querySelector('.plot h2').textContent==='Renamed','Stale title')
        const previous=canvases()
        spec[0].rows=rows===cols?1:cols;spec[0].cols=rows===cols?n:rows
        emit(spec,data)
        assert(previous[0]!==canvases()[0],'Reused different topology')
    }
    assert(localCopies>0,'Local update path never ran')
    // Changing the active camera multiple times in one turn should enqueue
    // a single gallery paint, with all controls updated before rasterization.
    await raf();await raf()
    document.querySelector('[data-action=link]').click()
    await raf();await raf()
    const original=window.requestAnimationFrame
    window.requestAnimationFrame=function(fn){linkedFrames++;return original.call(this,fn)}
    try{
        key(canvases()[0],'ArrowRight')
        key(canvases()[0],'ArrowRight')
    }finally{window.requestAnimationFrame=original}
    assert(linkedFrames===1,'Linked views scheduled multiple frames')
    await raf()
    assert(new Set([...document.querySelectorAll('.angles')].map(e=>e.textContent)).size===1,'Camera mismatch')
    return {frames,localCopies,linkedFrames}
}
async function main(){
    const browser=await chromium.launch({executablePath:process.env.MFV_CHROMIUM,headless:true})
    try{
        const page=await browser.newPage({offline:true,viewport:{width:1160,height:640}})
        const errors=[]
        page.on('pageerror',err=>errors.push(String(err)))
        await page.setContent('<!doctype html><style>'+style.exports.viewerStyle+'</style><div id="plot-region"></div>')
        await page.evaluate(()=>window.acquireVsCodeApi=()=>({postMessage(){}}))
        await page.addScriptTag({content:viewer})
        const {frames,localCopies,linkedFrames}=await page.evaluate(compare)
        assert.equal(frames.length,56)
        assert.deepEqual(errors,[])
        const report={browser:browser.version(),viewer:sha(viewer),localCopies,linkedFrames,frames,images:frames.length*2,bytes:frames.reduce((n,f)=>n+f.comparedBytes,0)}
        console.log('PASS',report.images,'images',report.bytes,'bytes')
        if(dest)fs.writeFileSync(dest,JSON.stringify(report,null,2))
    }catch(e){console.error(e);process.exitCode=1}
    finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1})
