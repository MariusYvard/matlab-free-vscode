// Invoked by gpu.cjs with MFV_GPU_GRIDS=1. Use the same browser and timing
// protocol as scatter3, including the forced read of a pixel after each turn.
const assert=require('node:assert/strict')
module.exports=async function testGrid(page){
    await page.setViewportSize({width:640,height:720})
    await page.evaluate(async()=>{
        document.body.className='vscode-light'
        let revision=100
        window.grid=(kind,rows,cols,deform=false)=>{
            const n=rows*cols,values=new Float64Array(3*n)
            for(let col=0;col<cols;col++)for(let row=0;row<rows;row++){
                const k=row+col*rows,x=col/(cols-1)*6-3,y=row/(rows-1)*6-3
                values[k]=x
                values[n+k]=y
                values[2*n+k]=Math.sin(x)*Math.cos(y)
            }
            // A single interior displacement must disable axis reconstruction.
            if(deform)values[n+rows+1]+=.15
            const spec=[{kind,x:n,y:n,z:n,rows,cols}]
            window.sourceXYZ=values.slice()
            window.dispatchEvent(new MessageEvent('message',{data:{type:'figures',revision:++revision,spec,values:values.buffer}}))
        }
        window.buffer=()=>{
            const el=canvas()
            return el.getContext('2d').getImageData(0,0,el.width,el.height).data
        }
        window.checkGrid=()=>{
            const a=window.reference,b=buffer()
            // Canvas leaves partially transparent seams between antialiased
            // polygons. Measure the silhouette at half coverage, and also
            // report the stricter near-opaque overlap to expose this effect.
            let common=0,all=0,error=0,opaqueCommon=0,opaqueAll=0
            for(let i=0;i<a.length;i+=4){
                if(a[i+3]>=230||b[i+3]>=230)opaqueAll++
                if(a[i+3]>=230&&b[i+3]>=230)opaqueCommon++
                if(a[i+3]>=128||b[i+3]>=128)all++
                if(a[i+3]<128||b[i+3]<128)continue
                common++
                error+=Math.abs(a[i]-b[i])+Math.abs(a[i+1]-b[i+1])+Math.abs(a[i+2]-b[i+2])
            }
            return {common,coverage:common/all,opaqueCoverage:opaqueCommon/opaqueAll,meanRGB:error/(3*common)}
        }
        await settle()
    })
    const toggle=page.locator('button[data-action=webgl]')
    const data={}
    const float32=process.env.MFV_GPU_FORMAT==='float32'
    async function verify(rows,cols,deform=false){
        const n=rows*cols
        const stride=float32?12:deform?6:2
        const {maxError,...actual}=await page.evaluate(([n,r,regular])=>verifyVertices(n,r,regular),[n,rows,!float32&&!deform])
        assert.deepEqual(actual,{offsets:[0,stride,stride*rows,stride*(rows+1),stride*n,(stride+1)*n],size:(stride+1)*n+8,error:0})
        return maxError
    }
    for(const kind of ['mesh','surf']){
        const shape={kind,rows:129,cols:161}
        await page.evaluate(async ({kind,rows,cols})=>{
            grid(kind,rows,cols)
            await settle()
            window.reference=buffer()
        },shape)
        const record=data[kind]={...shape}
        record.canvas=await page.evaluate(()=>turns())
        await page.evaluate(async()=>{key('Home');await settle()})
        await toggle.click()
        await page.evaluate(()=>settle())
        assert.equal(await toggle.getAttribute('aria-pressed'),'true',kind)
        record.check=await page.evaluate(()=>checkGrid())
        console.log(kind,'fidelity',record.check)
        assert.ok(record.check.common>10000&&record.check.coverage>.95&&record.check.meanRGB<45)
        record.upload=await page.evaluate(()=>window.upload)
        if(process.env.MFV_GPU_COMPACT==='1')assert.deepEqual(record.upload,{calls:2,geometry:(float32?13:3)*shape.rows*shape.cols+8,palette:1024})
        console.log(kind,'transfer',record.upload)
        record.webgl=await page.evaluate(()=>turns())
        if(process.env.MFV_GPU_COMPACT==='1')record.maxError=await verify(shape.rows,shape.cols)
        console.log(kind,'readback',record.canvas.readback.p50,record.canvas.readback.p95,
            record.webgl.readback.p50,record.webgl.readback.p95)
        assert.equal(await toggle.getAttribute('aria-pressed'),'true')
        await page.evaluate(async()=>{key('Home');await settle()})
        const target=await page.evaluate(()=>{
            const el=canvas(),box=el.getBoundingClientRect()
            return {x:box.x+(el.clientWidth-66)/2,y:box.y+el.clientHeight/2}
        })
        await page.mouse.move(1,1)
        await page.mouse.move(target.x,target.y)
        assert.match(await page.locator('.probe:visible').innerText({timeout:3000}),/X\s+0\s+Y\s+0\s+Z\s+0/)
        await page.evaluate(async()=>{
            key('ArrowLeft',true)
            await settle()
        })
        // The probe must use this camera, even if the WebGL renderer did not
        // project any vertices on the CPU during the pan.
        await page.mouse.move(target.x-28,target.y)
        assert.match(await page.locator('.probe:visible').innerText({timeout:3000}),/X\s+0\s+Y\s+0\s+Z\s+0/)
        await page.evaluate(async()=>{
            key('+')
            document.body.className='vscode-dark'
            await settle()
            await settle()
        })
        assert.equal(await toggle.getAttribute('aria-pressed'),'true')
        assert.deepEqual(await page.evaluate(()=>window.upload),record.upload)
        await page.evaluate(()=>gl.getExtension('WEBGL_lose_context').loseContext())
        await page.waitForFunction(()=>document.querySelector('[data-action=webgl]').getAttribute('aria-pressed')==='false')
        await page.evaluate(async()=>{document.body.className='vscode-light';key('Home');await settle();await settle()})
        assert.ok(await page.evaluate(()=>checkGrid().coverage>.99))
        // Retry with a failed allocation. The initial Canvas drawing and
        // its inspection tools must stay available.
        await page.evaluate(async()=>{
            const proto=WebGL2RenderingContext.prototype,original=proto.bufferData
            try{
                proto.bufferData=()=>{throw Error('Simulated allocation failure')}
                document.querySelector('button[data-action=webgl]').click()
            }finally{proto.bufferData=original}
            await settle()
        })
        assert.equal(await toggle.getAttribute('aria-pressed'),'false')
        assert.match(await page.locator('.gpu-status').textContent(),/indisponible/)
        assert.ok(await page.evaluate(()=>checkGrid().coverage>.99))
    }
    // Include thin grids, especially two rows, where nearly every other
    // instance would incorrectly connect opposite edges without the row guard.
    if(process.env.MFV_GPU_COMPACT==='1')for(const [rows,cols,deform] of [[2,9],[11,2],[9,17],[9,17,true]]){
        await page.evaluate(async ([r,c,d])=>{grid('surf',r,c,d);await settle()},[rows,cols,deform])
        await toggle.click()
        await page.evaluate(()=>settle())
        assert.equal(await toggle.getAttribute('aria-pressed'),'true')
        await verify(rows,cols,deform)
    }
    return data
}
