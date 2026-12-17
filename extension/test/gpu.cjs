// Run from extension/: node test/gpu.cjs PATH_TO_EXTRACTED_OUT [results.json]
// The isolated test browser defaults to software WebGL. MFV_GPU_DEVICE=hardware
// selects Direct3D 11 on Windows. Do not pass these options to VS Code.
const {chromium}=require('playwright')
const {buildSync}=require('esbuild')
const assert=require('node:assert/strict')
const fs=require('node:fs')
const path=require('node:path')
const styles={}
new Function('module',buildSync({entryPoints:['src/ViewerStyle.ts'],platform:'node',bundle:true,write:false}).outputFiles[0].text)(styles)
const [out,dest]=process.argv.slice(2)
const script=fs.readFileSync(path.join(out,'viewer.js'),'utf8')

async function main(){
    const hardware=process.env.MFV_GPU_DEVICE==='hardware'
    const browser=await chromium.launch({executablePath:process.env.MFV_CHROMIUM,headless:true,
        args:hardware?['--use-angle=d3d11','--disable-software-rasterizer','--enable-gpu']:
            ['--use-angle=swiftshader','--enable-unsafe-swiftshader']})
    try{
        const page=await browser.newPage({viewport:{width:640,height:720}})
        const errors=[]
        page.on('pageerror',e=>errors.push(e.message))
        await page.setContent('<!doctype html><style>'+styles.exports.viewerStyle+'</style><body><div id="plot-region"></div>')
        await page.evaluate(()=>{
            let rev=0
            window.acquireVsCodeApi=()=>({postMessage:m=>window.ready=m.type})
            const get=HTMLCanvasElement.prototype.getContext
            // Count bytes handed to WebGL. Exclude the camera uniforms,
            // driver-internal copies and browser compositor traffic.
            const proto=WebGL2RenderingContext.prototype
            for(const f of ['bufferData','bufferSubData','uniform4uiv']){
                const original=proto[f]
                proto[f]=function(...args){
                    const input=args[f==='bufferSubData'?2:1]
                    const key=f==='uniform4uiv'?'palette':'geometry'
                    window.upload[key]+=input.byteLength??input
                    window.upload.calls++
                    return original.apply(this,args)
                }
            }
            window.contexts=0
            HTMLCanvasElement.prototype.getContext=function(type,...args){
                if(type!=='webgl2')return get.call(this,type,...args)
                window.contexts++
                if(window.blocked)return null
                window.upload={calls:0,geometry:0,palette:0}
                return window.gl=get.call(this,type,...args)
            }
            window.scene=(n,kind='scatter3')=>{
                const points=new Float64Array(3*n)
                let seed=5
                for(let i=0;i<3;i++){
                    const base=i*n
                    points[base]=-1
                    points[base+1]=1
                    for(let j=3;j<n;j++){
                        seed=(Math.imul(seed,1664525)+1013904223)>>>0
                        points[base+j]=seed/2147483648-1
                    }
                }
                const spec=[{kind,x:n,y:n,z:n}]
                window.dispatchEvent(new MessageEvent('message',{data:{type:'figures',revision:++rev,spec,values:points.buffer}}))
            }
            window.next=()=>new Promise(resolve=>requestAnimationFrame(resolve))
            window.settle=async()=>{await next();await next()}
            window.canvas=()=>document.querySelector('.stage canvas')
            window.key=(key,shiftKey=false)=>canvas().dispatchEvent(new KeyboardEvent('keydown',{key,shiftKey,bubbles:true,cancelable:true}))
            window.snapshot=()=>canvas().toDataURL()
            window.turns=async()=>{
                key('Home')
                await settle()
                const el=canvas(),ctx=el.getContext('2d')
                const before=snapshot(),draw=[],readback=[]
                const raf=window.requestAnimationFrame
                for(let i=0;i<36;i++){
                    await next()
                    let callback
                    // Capture the scheduled draw and time its submission. A pixel
                    // read forces completion, including any software GL transfer.
                    try{
                        window.requestAnimationFrame=cb=>{callback=cb;return 1}
                        key('ArrowRight')
                    }finally{window.requestAnimationFrame=raf}
                    const start=performance.now()
                    callback(start)
                    const submitted=performance.now()-start
                    ctx.getImageData(0,0,1,1)
                    if(i>=5){draw.push(submitted);readback.push(performance.now()-start)}
                }
                if(before===snapshot())throw Error('Stationary figure')
                function stats(raw){
                    const copy=raw.slice().sort((a,b)=>a-b)
                    return {raw,p50:copy[15],p95:(copy[28]+copy[29])/2}
                }
                return {draw:stats(draw),readback:stats(readback)}
            }
        })
        await page.addScriptTag({content:script})
        assert.equal(await page.evaluate(()=>window.ready),'figuresReady')
        const results={browser:browser.version(),unit:'ms',scenes:{}}
        const toggle=page.locator('button[data-action=webgl]')
        for(const count of [8192,32768]){
            await page.evaluate(async n=>{scene(n);await settle()},count)
            if(count===8192)assert.equal(await page.evaluate(()=>window.contexts),0)
            const record=results.scenes[count]={}
            const dims=await page.evaluate(()=>[canvas().width,canvas().height])
            results.canvas=dims
            record.canvas=await page.evaluate(()=>turns())
            console.log(count,'canvas',record.canvas.readback.p50,record.canvas.readback.p95)
            if(process.env.MFV_CANVAS_ONLY==='1')continue
            await toggle.focus()
            await page.keyboard.press('Enter')
            await page.evaluate(()=>settle())
            assert.equal(await toggle.getAttribute('aria-pressed'),'true')
            results.renderer=await page.evaluate(()=>{
                const info=gl.getExtension('WEBGL_debug_renderer_info')
                return info?gl.getParameter(info.UNMASKED_RENDERER_WEBGL):gl.getParameter(gl.RENDERER)
            })
            if(hardware){
                assert.match(results.renderer,/Direct3D11|D3D11/i)
                assert.doesNotMatch(results.renderer,/SwiftShader|WARP|Basic Render|software/i)
            }
            record.upload=await page.evaluate(()=>window.upload)
            record.webgl=await page.evaluate(()=>turns())
            assert.deepEqual(await page.evaluate(()=>window.upload),record.upload)
            if(process.env.MFV_GPU_COMPACT==='1')assert.deepEqual(record.upload,{calls:2,geometry:13*count,palette:1024})
            console.log(count,'scatter3 transfer',record.upload)
            assert.equal(await toggle.getAttribute('aria-pressed'),'true')
            console.log(count,results.renderer,record.webgl.readback.p50,record.webgl.readback.p95)
        }
        if(process.env.MFV_CANVAS_ONLY!=='1'){
            await page.evaluate(async()=>{scene(3);await settle()})
            const image=()=>page.evaluate(()=>snapshot())
            const compare=async (expected,label)=>{
                const metrics=await page.evaluate(async ref=>{
                    const actual=canvas()
                    const prev=new Image()
                    prev.src=ref
                    await prev.decode()
                    const copy=document.createElement('canvas')
                    copy.width=actual.width
                    copy.height=actual.height
                    const ctx=copy.getContext('2d')
                    ctx.drawImage(prev,0,0)
                    const rgba=el=>el.getContext('2d').getImageData(0,0,el.width,el.height).data
                    const a=rgba(actual),b=rgba(copy)
                    let delta=0,different=0
                    for(let i=0;i<a.length;i+=4){
                        let error=Math.abs(a[i+3]-b[i+3])
                        for(let c=0;c<3;c++)error+=Math.abs(a[i+c]*a[i+3]-b[i+c]*b[i+3])/255
                        delta+=error
                        if(error>8)different++
                    }
                    return {different,delta,centre:pixel(),size:[actual.width,actual.height]}
                },expected)
                console.log(label,metrics)
                assert.deepEqual(metrics.size,results.canvas)
                assert.deepEqual(metrics.centre,centre.rgba)
                assert.ok(metrics.different<metrics.size[0]*metrics.size[1]*.005,label)
            }
            const original=await image()
            const centre=await page.evaluate(()=>{
                const el=canvas(),x=(el.clientWidth-66)/2,y=el.clientHeight/2
                const pixel=()=>Array.from(el.getContext('2d').getImageData(Math.floor(x),Math.floor(y),1,1).data)
                window.pixel=pixel
                const box=el.getBoundingClientRect()
                return {x:x+box.x,y:y+box.y,rgba:pixel()}
            })
            assert.equal(centre.rgba[3],255)
            await toggle.click()
            await page.evaluate(()=>settle())
            assert.equal(await toggle.getAttribute('aria-pressed'),'true')
            assert.deepEqual(await page.evaluate(()=>pixel()),centre.rgba)
            await page.mouse.move(centre.x,centre.y)
            assert.match(await page.locator('.probe:visible').innerText({timeout:3000}),/X\s+0\s+Y\s+0\s+Z\s+0/)
            const gpu=await image()
            assert.ok(gpu.startsWith('data:image/png;base64,'))
            await page.evaluate(async()=>{key('ArrowRight');key('+');key('ArrowDown',true);await settle()})
            assert.notEqual(await image(),gpu)
            await page.evaluate(async()=>{key('Home');await settle()})
            await compare(gpu,'home')
            await toggle.click()
            await page.evaluate(()=>settle())
            await compare(original,'manual')
            await page.evaluate(()=>window.blocked=true)
            await toggle.click()
            assert.equal(await toggle.getAttribute('aria-pressed'),'false')
            assert.match(await page.locator('.gpu-status').textContent(),/indisponible/)
            await compare(original,'blocked')
            await page.evaluate(()=>window.blocked=false)
            await toggle.click()
            await page.evaluate(()=>settle())
            assert.equal(await toggle.getAttribute('aria-pressed'),'true')
            await page.evaluate(()=>gl.getExtension('WEBGL_lose_context').loseContext())
            await page.waitForFunction(()=>document.querySelector('[data-action=webgl]').getAttribute('aria-pressed')==='false')
            await page.evaluate(()=>settle())
            await compare(original,'context loss')
            await toggle.click()
            await page.evaluate(()=>settle())
            await compare(gpu,'retry')
            await page.setViewportSize({width:330,height:580})
            await page.evaluate(async()=>{document.body.className='vscode-dark';await settle();await settle()})
            assert.equal(await toggle.getAttribute('aria-pressed'),'true')
            assert.ok(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth))
            await page.evaluate(async()=>{scene(128,'plot3');await settle()})
            assert.equal(await toggle.count(),0)
            assert.ok(await page.evaluate(()=>gl.isContextLost()))
            console.log('Probe, PNG, pan/zoom, reset, no WebGL, context loss, retry, narrow panel and cleanup OK')
            if(process.env.MFV_GPU_GRIDS==='1')results.grids=await require('./gpu-grid.cjs')(page)
        }
        assert.deepEqual(errors,[])
        if(dest)fs.writeFileSync(dest,JSON.stringify(results,null,2))
    }catch(error){console.error(error);process.exitCode=1}
    finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1})
