// From extension/: MFV_ORDER=AB node test/gestures069.cjs old/viewer.js new/viewer.js result.json
// Chromium only. No engine, host, user profile or installed extension involved.
const {chromium}=require('playwright')
const {buildSync}=require('esbuild')
const assert=require('node:assert/strict')
const {createHash}=require('node:crypto')
const fs=require('node:fs'),path=require('node:path'),os=require('node:os')
const measure=require('./webview-rotation-066.cjs')

const sha=data=>createHash('sha256').update(data).digest('hex')
const [a,b,destination]=process.argv.slice(2)
const pixelsOnly=process.argv[5]==='--pixels-only'
const order=process.env.MFV_ORDER||'AB'
assert.ok(destination&&['AB','BA'].includes(order),'Expected two viewer.js paths, destination and AB/BA order')
const runtime={}
new Function('module',buildSync({entryPoints:['src/ViewerStyle.ts'],bundle:true,platform:'node',write:false}).outputFiles[0].text)(runtime)
const css=runtime.exports.viewerStyle
const viewport={width:1300,height:820}
const report={
    platform:process.platform,arch:process.arch,cpu:os.cpus()[0].model,node:process.version,
    playwright:require('playwright/package.json').version,order,viewport,css:sha(css),pixelsOnly,
    fixture:'41×41 paired surf, sin(x)cos(y) with Gaussian perturbation',runs:{}
}

async function display(){
    const side=41,n=side**2,values=new Float64Array(6*n)
    const spec=[0,1].map(j=>({kind:'surf',rows:side,cols:side,title:'Surface '+j,x:n,y:n,z:n}))
    for(let i=0;i<n;i++){
        const x=(Math.floor(i/side)-20)*.15,y=(i%side-20)*.15
        values[3*n+i]=values[i]=x
        values[4*n+i]=values[n+i]=y
        values[5*n+i]=(values[2*n+i]=Math.sin(x)*Math.cos(y))+.4*Math.exp(-x*x-y*y)
    }
    const raf=()=>new Promise(resolve=>requestAnimationFrame(()=>resolve()))
    await raf()
    const start=performance.now()
    window.dispatchEvent(new MessageEvent('message',{data:{spec,values:values.buffer,type:'figures',revision:1}}))
    const sync=performance.now()-start
    await raf()
    const frame=performance.now()-start
    await raf()
    return {sync,frame,twoFrames:performance.now()-start}
}

async function checkPixels(page){
    const images=[]
    for(const action of ['home','link','ArrowRight','ArrowDown','Shift+ArrowLeft','+']){
        if(action==='link')await page.locator('[data-action=link]').click()
        else if(action!=='home')await page.locator('.stage canvas').first().press(action)
        const pair=await page.evaluate(async()=>{
            const raf=()=>new Promise(resolve=>requestAnimationFrame(()=>resolve()))
            await raf();await raf()
            return Array.from(document.querySelectorAll('.stage canvas'),c=>{
                const bytes=c.getContext('2d').getImageData(0,0,c.width,c.height).data
                const parts=[]
                for(let i=0;i<bytes.length;i+=16384)parts.push(String.fromCharCode(...bytes.subarray(i,i+16384)))
                return btoa(parts.join(''))
            })
        })
        assert.equal(pair.length,2)
        const hashes=pair.map(s=>sha(Buffer.from(s,'base64')))
        if(action!=='home'&&action!=='link'){
            for(let i=0;i<2;i++)assert.notEqual(hashes[i],images.at(-1).hashes[i])
        }
        images.push({action,hashes})
    }
    return images
}

function summary(rows){
    return Object.fromEntries(['sync','frame','twoFrames'].map(key=>{
        const a=rows.map(r=>r[key]).sort((x,y)=>x-y)
        const pct=p=>{
            const h=(a.length-1)*p
            return a[Math.floor(h)]+(h%1)*(a[Math.ceil(h)]-a[Math.floor(h)])
        }
        return [key,{p50:pct(.50),p90:pct(.90),p95:pct(.95),p99:pct(.99),max:a.at(-1)}]
    }))
}

async function run(file){
    const source=fs.readFileSync(file,'utf8')
    const browser=await chromium.launch({executablePath:process.env.MFV_CHROMIUM,headless:true})
    try{
        const page=await browser.newPage({offline:true,viewport,deviceScaleFactor:1})
        const errors=[]
        page.on('pageerror',e=>errors.push(String(e)))
        await page.setContent('<!doctype html><meta charset="utf-8"><style>'+css+'</style><div id="plot-region"></div>')
        await page.evaluate(()=>{window.acquireVsCodeApi=()=>({postMessage(){}})})
        await page.addScriptTag({content:source})
        const opening=await page.evaluate(display)
        if(pixelsOnly){
            const pixels=await checkPixels(page)
            assert.deepEqual(errors,[])
            return {browser:browser.version(),viewer:sha(source),pixels}
        }
        const raw=await measure(page)
        assert.equal(raw.viewer,sha(source))
        assert.equal(raw.rotations.length,120)
        const pixels=await checkPixels(page)
        assert.deepEqual(errors,[])
        return {browser:browser.version(),opening,raw,summary:summary(raw.rotations),pixels}
    }finally{await browser.close()}
}
async function main(){
    for(const name of order){
        const sample=report.runs[name]=await run(name==='A'?a:b)
        if(pixelsOnly)console.log(name,sample.viewer,sample.pixels.length*2,'canvases')
        else console.log(name,sample.raw.viewer,sample.summary.frame)
    }
    const {A,B}=report.runs
    report.match={pixels:JSON.stringify(A.pixels)===JSON.stringify(B.pixels),
        layout:pixelsOnly?null:JSON.stringify(A.raw.layout)===JSON.stringify(B.raw.layout),
        angles:pixelsOnly?null:JSON.stringify(A.raw.angles)===JSON.stringify(B.raw.angles)}
    fs.mkdirSync(path.dirname(destination),{recursive:true})
    fs.writeFileSync(destination,JSON.stringify(report,null,2))
    assert.equal(A.browser,B.browser)
    assert.equal(report.match.pixels,true)
    if(!pixelsOnly)assert.deepEqual(report.match,{pixels:true,layout:true,angles:true})
}
main().catch(e=>{console.error(e);process.exitCode=1})
