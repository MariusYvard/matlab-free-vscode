// Run from extension/: node test/gpu.cjs PATH_TO_EXTRACTED_OUT [results.json]
// The isolated test browser defaults to software WebGL. MFV_GPU_DEVICE=hardware
// selects Direct3D 11 on Windows. Do not pass these options to VS Code.
// With MFV_GPU_COMPACT=1 set MFV_GPU_FORMAT=float32 for the 0.43 VSIX.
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
        await page.evaluate(float32=>{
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
            const getError=proto.getError
            window.errorChecks=0
            proto.getError=function(){window.errorChecks++;return getError.call(this)}
            window.contexts=0
            HTMLCanvasElement.prototype.getContext=function(type,...args){
                if(type!=='webgl2')return get.call(this,type,...args)
                window.contexts++
                if(window.blocked)return null
                window.upload={calls:0,geometry:0,palette:0}
                return window.gl=get.call(this,type,...args)
            }
            // Read back the actual GPU input buffer outside the timed runs.
            window.verifyVertices=(n,rows=0,regular=false)=>{
                const components=regular?1:3
                const stride=float32?12:components*2
                const bytes=new Uint8Array(gl.getBufferParameter(gl.ARRAY_BUFFER,gl.BUFFER_SIZE))
                gl.getBufferSubData(gl.ARRAY_BUFFER,0,bytes)
                const positions=float32?new Float32Array(bytes.buffer,0,3*n):new Int16Array(bytes.buffer,0,components*n)
                const count=rows?4:1
                for(let i=0;i<count;i++){
                    if(gl.getVertexAttrib(i,gl.VERTEX_ATTRIB_ARRAY_TYPE)!==(float32?gl.FLOAT:gl.SHORT)
                        ||gl.getVertexAttrib(i,gl.VERTEX_ATTRIB_ARRAY_NORMALIZED)!==(!float32)
                        ||gl.getVertexAttrib(i,gl.VERTEX_ATTRIB_ARRAY_SIZE)!==components
                        ||gl.getVertexAttrib(i,gl.VERTEX_ATTRIB_ARRAY_STRIDE)!==stride)throw Error('Vertex format mismatch')
                }
                let maxError=0,z
                for(let axis=0;axis<3;axis++){
                    const source=window.sourceXYZ.subarray(axis*n,(axis+1)*n)
                    const low=Math.min(...source),high=Math.max(...source)
                    const normalized=source.map(v=>high===low?0:(v-low)/(high-low)-.5)
                    for(let i=0;i<n;i++){
                        const v=normalized[i]
                        if(regular&&axis<2){
                            const t=axis?(i%rows)/(rows-1):Math.floor(i/rows)/(n/rows-1)
                            if(Math.abs(t-.5-v)>1e-14)throw Error('Nonuniform axis')
                            continue
                        }
                        const raw=positions[regular?i:3*i+axis]
                        const actual=float32?raw:raw/65534
                        const error=Math.abs(actual-v)
                        if(float32?Math.fround(v)!==raw:error>1/131068+1e-15)throw Error('Vertex error '+error)
                        if((v===0||Math.abs(v)===.5)&&actual!==v)throw Error('Vertex endpoint')
                        maxError=Math.max(maxError,error)
                    }
                    if(axis===2)z=normalized
                }
                for(let k=0;k<n-rows;k++){
                    if(rows&&(k+1)%rows===0)continue
                    const v=rows?(z[k]+z[k+1]+z[k+rows+1]+z[k+rows])/4:z[k]
                    if(bytes[stride*n+k]!==Math.round((v+.5)*255))throw Error('Color index mismatch')
                }
                const offsets=Array.from({length:rows?6:2},(_,i)=>gl.getVertexAttribOffset(i,gl.VERTEX_ATTRIB_ARRAY_POINTER))
                return {maxError,offsets,size:bytes.length,error:gl.getError()}
            }
            window.scene=(n,kind='scatter3',offset=0)=>{
                const points=new Float64Array(3*n)
                let seed=5
                for(let i=0;i<3;i++){
                    const base=i*n
                    points[base]=-1
                    points[base+1]=1
                    points[base+2]=(i+1)*offset
                    for(let j=3;j<n;j++){
                        seed=(Math.imul(seed,1664525)+1013904223)>>>0
                        points[base+j]=seed/2147483648-1
                    }
                }
                window.sourceXYZ=points.slice()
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
        },process.env.MFV_GPU_FORMAT==='float32')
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
            const checks=await page.evaluate(()=>window.errorChecks)
            record.webgl=await page.evaluate(()=>turns())
            record.errorChecks=await page.evaluate(()=>window.errorChecks)-checks
            if(process.env.MFV_GPU_ASYNC==='1')assert.equal(record.errorChecks,0)
            if(process.env.MFV_GPU_PROBE==='1'){
                record.probe=await require('./gpu-probe.cjs')(page,count)
                console.log(count,'probe',record.probe.first,record.probe.p50,record.probe.p95)
            }
            assert.deepEqual(await page.evaluate(()=>window.upload),record.upload)
            if(process.env.MFV_GPU_COMPACT==='1'){
                const stride=process.env.MFV_GPU_FORMAT==='float32'?12:6
                const geometry=(stride+1)*count
                assert.deepEqual(record.upload,{calls:2,geometry,palette:1024})
                const {maxError,...actual}=await page.evaluate(n=>verifyVertices(n),count)
                assert.deepEqual(actual,{offsets:[0,stride*count],size:geometry,error:0})
                record.maxError=maxError
            }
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
            if(process.env.MFV_GPU_ASYNC==='1'){
                // The first draw after resize must still catch allocation errors.
                await page.evaluate(()=>{gl.getError=()=>gl.OUT_OF_MEMORY})
                await page.setViewportSize({width:560,height:720})
                await page.waitForFunction(()=>document.querySelector('[data-action=webgl]').getAttribute('aria-pressed')==='false')
                assert.match(await page.locator('.gpu-status').textContent(),/indisponible/)
                await page.setViewportSize({width:640,height:720})
                await page.evaluate(()=>settle())
                await compare(original,'resize failure')
            }
            // These coordinates round to zero on the 16-bit GPU copy.
            // The probe must still display all three original measurements.
            await page.evaluate(async()=>{scene(3,'scatter3',1e-6);await settle()})
            await toggle.click()
            await page.evaluate(()=>settle())
            assert.equal(await toggle.getAttribute('aria-pressed'),'true')
            await page.mouse.move(centre.x,centre.y)
            assert.match(await page.locator('.probe:visible').innerText({timeout:3000}),/X\s+0\.000001\s+Y\s+0\.000002\s+Z\s+0\.000003/)
            await page.setViewportSize({width:330,height:580})
            await page.evaluate(async()=>{document.body.className='vscode-dark';await settle();await settle()})
            assert.equal(await toggle.getAttribute('aria-pressed'),'true')
            assert.ok(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth))
            await page.evaluate(async()=>{scene(128,'plot3');await settle()})
            assert.equal(await toggle.count(),0)
            assert.ok(await page.evaluate(()=>gl.isContextLost()))
            console.log('Probe, PNG, pan/zoom, reset, no WebGL, context loss, retry, narrow panel and cleanup OK')
            if(process.env.MFV_GPU_PROBE==='1'){
                await page.setViewportSize({width:640,height:720})
                await page.evaluate(async()=>{scene(4096,'plot3');await settle()})
                assert.equal(await toggle.count(),0)
                results.plot3Probe=await require('./gpu-probe.cjs')(page,4096)
            }
            if(process.env.MFV_GPU_GRIDS==='1')results.grids=await require('./gpu-grid.cjs')(page)
        }
        assert.deepEqual(errors,[])
        if(dest)fs.writeFileSync(dest,JSON.stringify(results,null,2))
    }catch(error){console.error(error);process.exitCode=1}
    finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1})
