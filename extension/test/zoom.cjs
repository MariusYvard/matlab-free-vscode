// Run from extension/: node test/zoom.cjs OLD_OUT CURRENT_OUT [results.json]
// Playwright + Chromium. Pass only trusted, extracted extension bundles.
// Measures the CPU callback that prepares each rotation, excluding display time.
const { chromium }=require('playwright')
const { buildSync }=require('esbuild')
const assert=require('node:assert/strict')
const fs=require('node:fs')
const path=require('node:path')
const styles={}
new Function('module',buildSync({entryPoints:['src/ViewerStyle.ts'],platform:'node',bundle:true,write:false}).outputFiles[0].text)(styles)
const [old,current,dest]=process.argv.slice(2)
const bundles=[old,current].map(dir=>fs.readFileSync(path.join(dir,'viewer.js'),'utf8'))

async function main(){
    const browser=await chromium.launch({executablePath:process.env.MFV_CHROMIUM,headless:true})
    const results={browser:browser.version(),unit:'ms',scenes:{}}
    try{
        const page=await browser.newPage({viewport:{width:1300,height:820}})
        const errors=[]
        page.on('pageerror',err=>errors.push(err.message))
        for(const bundle of bundles){
            await page.evaluate(({bundle,css})=>{
                const frame=document.createElement('iframe')
                frame.width='620'
                frame.height='780'
                document.body.append(frame)
                const doc=frame.contentDocument
                doc.open()
                doc.write('<!doctype html><style>'+css+'</style><body><div id="plot-region"></div>')
                doc.close()
                const script=doc.createElement('script')
                script.textContent='function acquireVsCodeApi(){return {postMessage(){}}}\n'+bundle
                doc.body.append(script)
            },{bundle,css:styles.exports.viewerStyle})
        }
        for(const kind of ['plot3','scatter3','mesh','surf']){
            const record=await page.evaluate(async kind=>{
                const frames=[...document.querySelectorAll('iframe')].map(f=>f.contentWindow)
                const next=()=>new Promise(resolve=>requestAnimationFrame(resolve))
                const grid=kind==='mesh'||kind==='surf',rows=81,n=grid?rows*rows:8192
                for(const win of frames){
                    const a=new win.Float64Array(3*n)
                    for(let i=0;i<n;i++){
                        const x=(i%rows)*.075-3,y=Math.floor(i/rows)*.075-3
                        a[i]=grid?x:i
                        a[n+i]=grid?y:Math.sin(i/10)
                        a[2*n+i]=grid?Math.sin(x)*Math.cos(y):Math.cos(i/10)
                    }
                    const spec=[{kind,x:n,y:n,z:n,rows,cols:rows}]
                    win.dispatchEvent(new win.MessageEvent('message',{data:{type:'figures',revision:win.revision=(win.revision||0)+1,spec,values:a.buffer}}))
                }
                await next()
                await next()
                const canvases=frames.map(win=>win.document.querySelector('canvas'))
                const key=(i,key,shiftKey=false)=>canvases[i].dispatchEvent(new frames[i].KeyboardEvent('keydown',{key,shiftKey,bubbles:true,cancelable:true}))
                function check(){
                    const [a,b]=canvases.map(c=>c.toDataURL())
                    if(a!==b)throw Error('Pixel mismatch '+kind)
                }
                check()
                const home=canvases[0].toDataURL()
                for(let i=0;i<2;i++){
                    for(let j=0;j<12;j++)key(i,'+')
                    key(i,'ArrowRight',true)
                }
                await next()
                await next()
                check()
                if(canvases[0].toDataURL()===home)throw Error('Zoom did not change the view')
                const samples=[[],[]]
                const original=frames.map(win=>win.requestAnimationFrame)
                for(let j=0;j<36;j++){
                    await next()
                    for(const i of j%2?[0,1]:[1,0]){
                        // Execute only the scheduled draw now. Keep the two
                        // renderers at the same angle and alternate the order.
                        let draw
                        frames[i].requestAnimationFrame=cb=>{draw=cb;return 1}
                        key(i,'ArrowRight')
                        frames[i].requestAnimationFrame=original[i]
                        const start=performance.now()
                        draw(start)
                        if(j>=5)samples[i].push(performance.now()-start)
                    }
                    if(j%7===0)check()
                }
                check()
                for(let i=0;i<2;i++)key(i,'Home')
                await next()
                await next()
                check()
                if(canvases[0].toDataURL()!==home)throw Error('Home did not reset the view')
                return {width:canvases[0].width,height:canvases[0].height,n,samples}
            },kind)
            for(const raw of record.samples){
                assert.equal(raw.length,31)
                const sorted=raw.slice().sort((a,b)=>a-b)
                console.log(kind,'p50',sorted[15],'p95',(sorted[28]+sorted[29])/2)
            }
            results.scenes[kind]=record
        }
        assert.deepEqual(errors,[])
        if(dest)fs.writeFileSync(dest,JSON.stringify(results,null,2))
    }finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1})
