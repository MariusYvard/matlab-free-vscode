// From the trusted extension/ checkout of MATLAB Free 0.37.0, use
// node render.cjs PATH_TO_EXTRACTED_EXTENSION_OUT DESTINATION.
// Requires the dev dependencies and Playwright with Chromium.
const {chromium}=require('playwright')
const {buildSync}=require(require.resolve('esbuild',{paths:[process.cwd()]}))
const fs=require('node:fs')
const path=require('node:path')
const assert=require('node:assert/strict')
const [packaged,dir]=process.argv.slice(2).map(p=>path.resolve(p))
let receive,packet,panel
const host={
    workspace:{isTrusted:true,textDocuments:[]},
    window:{
        createOutputChannel:()=>({show(){},append(){},dispose(){},appendLine:console.error}),
        createWebviewPanel:()=>panel={webview:{
            onDidReceiveMessage:callback=>{receive=callback;return {dispose(){}}},
            postMessage:async msg=>{packet=msg;return true}
        },onDidDispose(){},reveal(){},dispose(){}}
    },ViewColumn:{Beside:2}
}
const mod={}
const code=buildSync({entryPoints:['src/RustTools.ts'],platform:'node',bundle:true,external:['vscode'],write:false}).outputFiles[0].text
new Function('module','require','__dirname',code)(mod, k=>k==='vscode'?host:require(k),packaged)
const tools = new mod.exports.RustTools()
async function main(){
 const browser=await chromium.launch({executablePath:process.env.MFV_CHROMIUM,headless:true})
 const results={browser:browser.version(),unit:'ms',viewport:[1300,820],samples:{}}
 try{
    const page=await browser.newPage({viewport:{width:1300,height:820}})
    const errors=[]
    page.on('pageerror',e=>errors.push(String(e)))
    await page.emulateMedia({reducedMotion:'reduce'})
    const demo=fs.readFileSync('../examples/trajectoire.m','utf8')
    let revision=0
    for(const [name,src] of Object.entries({
        curve:'x=1:8192; plot(x,sin(x/100));',
        space:'x=1:8192; plot3(x,sin(x/10),cos(x/10));',
        mixed:demo,
        surface:'[X,Y]=meshgrid(-3:0.15:3); Z=sin(X).*cos(Y); surf(X,Y,Z);'
    })){
        packet=null
        await tools.run(src,{path:'trajectoire.m'})
        if(name==='curve'){
            await page.evaluate(()=>window.acquireVsCodeApi=()=>({postMessage:m=>window.ready=m.type}))
            await page.setContent(panel.webview.html)
            assert.equal(await page.evaluate(()=>window.ready),'figuresReady')
            receive({type:'figuresReady'})
        }
        assert.equal(packet.type,'figures')
        const {values,spec,...meta}=packet
        const n=name==='mixed'?5:name==='space'?3:2
        if(name==='surface')assert.equal(spec[0].z,1681)
        else assert.equal(values.byteLength,n*8192*8)
        const samples=await page.evaluate(async ({revision,meta,spec,bytes})=>{
            const values=Uint8Array.from(atob(bytes),c=>c.charCodeAt(0)).buffer
            const samples=[]
            for(let i=0;i<36;i++){
                const data={...meta,values,spec,revision:++revision}
                await new Promise(r=>requestAnimationFrame(r))
                const t=performance.now()
                window.dispatchEvent(new MessageEvent('message',{data}))
                const sync=performance.now()-t
                await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)))
                const twoFrames=performance.now()-t
                if(document.querySelectorAll('#plot-region .plot').length!==spec.length)throw Error('Missing figure')
                if(i>=5)samples.push({sync,twoFrames})
            }
            return samples
        },{meta,spec,revision,bytes:Buffer.from(values).toString('base64')})
        revision+=36
        results.samples[name]=samples
        for(const key of ['sync','twoFrames']){
            const vals=samples.map(s=>s[key]).sort((a,b)=>a-b)
            console.log(name,key,vals[15],(vals[28]+vals[29])/2)
        }
        if(name!=='curve'){
            const pixels=await page.locator('#plot-region canvas').evaluate(canvas=>{
                const ctx=canvas.getContext('2d')
                const data=ctx.getImageData(0,0,canvas.width,canvas.height).data
                let visible=0
                for(let i=3;i<data.length;i+=4)if(data[i]>128)visible++
                return visible
            })
            assert.ok(pixels>1000)
            results[name+'Pixels']=pixels
        }
        if(name==='mixed'){
            assert.equal(await page.locator('#plot-region canvas').count(),1)
            assert.ok(await page.locator('#plot-region svg[tabindex]').count()>=1)
            await page.screenshot({path:path.join(dir,'trajectoire.png'),fullPage:true})
        }
    }
    assert.deepEqual(errors,[])
    fs.writeFileSync(path.join(dir,'render.json'),JSON.stringify(results,null,2))
 }finally{await browser.close();tools.dispose()}
}
main().catch(e=>{console.error(e);process.exitCode=1})
