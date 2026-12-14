// Optional: playwright installed separately. Pass a real FIG and SLX for additional smoke tests.
const { chromium } = require('playwright')
const { buildSync } = require('esbuild')
const assert = require('node:assert/strict')
const fs = require('node:fs')
const path = require('node:path')
const packaged = path.resolve(process.env.MFV_TEST_OUT || 'out')
const panels = []
const host={
    workspace:{fs:{stat:uri=>fs.statSync(uri.path),readFile:uri=>fs.readFileSync(uri.path)}},
    window:{
        createOutputChannel:()=>({show(){},append(){},dispose(){},appendLine:console.error}),
        createWebviewPanel:()=>{
            const panel={webview:{},onDidDispose(){},reveal(){},dispose(){}}
            panels.push(panel)
            return panel
        }
    },ViewColumn:{Beside:2},Uri:{joinPath:()=>null}
}
const mod={}
const code=buildSync({entryPoints:['src/RustTools.ts'],platform:'node',bundle:true,external:['vscode'],write:false}).outputFiles[0].text
new Function('module','require','__dirname',code)(mod, k=>k==='vscode'?host:require(k),packaged)
const tools = new mod.exports.RustTools()
async function main(){
    const browser=await chromium.launch({channel:'chrome',headless:true})
    try{
        const page=await browser.newPage({viewport:{width:1180,height:940}})
        const errors=[]
        page.on('pageerror',e=>errors.push(String(e)))
        page.on('console',e=>{if(e.type()==='error')errors.push(e.text())})
        await page.emulateMedia({reducedMotion:'reduce'})
        const display=async panel=>{
            assert.ok(panel.webview.html.includes('nonce-'))
            // Each VS Code webview is a new document with its own CSP nonce.
            await page.goto('about:blank')
            await page.setContent(panel.webview.html)
            assert.deepEqual(errors,[])
            await page.addStyleTag({content:'body{font-family:system-ui;--vscode-editor-background:#fff;--vscode-foreground:#1a2a3d;--vscode-charts-blue:#2476bf;color:#1a2a3d}'})
        }
        await tools.run(fs.readFileSync('../examples/figures.m','utf8'))
        await display(panels[0])
        assert.equal(await page.locator('canvas').count(),4)
        const surface=page.locator('canvas').nth(2)
        const pixels=()=>surface.evaluate(el=>el.toDataURL())
        const initial=await pixels()
        const frame=()=>page.evaluate(()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(()=>r(true)))))
        const rect=await surface.boundingBox()
        const drag=async()=>{
            await page.mouse.move(rect.x+90,rect.y+90)
            await page.mouse.down()
            await page.mouse.move(rect.x+168,rect.y+139,{steps:5})
            await page.mouse.up()
            await frame()
        }
        await drag()
        const rotated=await pixels()
        assert.ok(rotated!==initial,'rotation')
        await page.mouse.wheel(0,-120)
        await frame()
        const zoomed=await pixels()
        assert.ok(zoomed!==rotated,'wheel zoom')
        await page.keyboard.down('Shift')
        await drag()
        await page.keyboard.up('Shift')
        assert.ok(await pixels()!==zoomed,'pan')
        await surface.press('0')
        await frame()
        assert.ok(await pixels()===initial,'reset')
        await surface.press('ArrowRight')
        await frame()
        assert.ok(await pixels()!==initial,'keyboard rotation')
        if(process.env.MFV_PREVIEW)await page.screenshot({path:process.env.MFV_PREVIEW,fullPage:true})
        for(const file of ['../test/diagram.mdl',...process.argv.slice(2)]){
            const panel={webview:{}}
            await tools.resolveCustomEditor({uri:{path:file}},panel)
            await display(panel)
            if(/\.fig$/i.test(file)){
                const count=await page.locator('svg,canvas').count()
                assert.ok(count>0)
                console.log(path.basename(file), count,'plots')
            }else{
                const graph=page.locator('.diagram').first()
                const start=await graph.getAttribute('transform')
                await page.locator('[data-action="in"]').first().click()
                await frame()
                assert.notEqual(await graph.getAttribute('transform'),start)
                console.log(path.basename(file),await page.locator('.system p').first().textContent())
            }
        }
        assert.deepEqual(errors,[])
        console.log('3D pointer, zoom, pan, reset, keyboard and model zoom OK')
    } finally {await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1}).finally(()=>tools.dispose())
