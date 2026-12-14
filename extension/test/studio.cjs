// Optional headless check. Drive the real editor through a small TextDocument adapter.
const { chromium }=require('playwright')
const {buildSync}=require('esbuild')
const assert=require('node:assert/strict')
const path=require('node:path')
const fs=require('node:fs')
const out=path.resolve(process.env.MFV_TEST_OUT||'out')
let editListener,receive,page,modelText=''
const disposable={dispose(){}}
const doc={version:1,getText:()=>modelText,positionAt:n=>n,save:async()=>true}
const host={
    workspace:{
        onDidChangeTextDocument(fn){editListener=fn;return disposable},
        async applyEdit(edit){
            modelText=edit.text
            doc.version++
            editListener({document:doc})
            return true
        }
    },
    Range:class {},
    WorkspaceEdit:class {replace(uri,range,text){this.text=text}}
}
const panel={
    onDidDispose(fn){this.close=fn},
    webview:{
        onDidReceiveMessage(fn){receive=fn;return disposable},
        postMessage:msg=>page.evaluate(data=>window.postMessage(data,'*'),msg)
    }
}
function bundle(file){
    const code=buildSync({entryPoints:['src/'+file+'.ts'],platform:'node',bundle:true,external:['vscode'],write:false}).outputFiles[0].text
    const mod={}
    new Function('module','require','__dirname',code)(mod,k=>k==='vscode'?host:require(k),out)
    return mod.exports
}
const {BlockEditor}=bundle('BlockEditor')
const {starter,encode}=bundle('BlockModel')
async function main(){
    const browser=await chromium.launch({channel:'chrome',headless:true})
    try{
        page=await browser.newPage({viewport:{width:1250,height:940}})
        const errors=[]
        page.on('pageerror',err=>{errors.push(err.message);console.error(err.message)})
        page.setDefaultTimeout(4000)
        await page.exposeFunction('requestEditor',msg=>receive(msg))
        const visit=async()=>{
            await page.goto('about:blank')
            await page.evaluate(()=>{window.acquireVsCodeApi=()=>({postMessage:msg=>window.requestEditor(msg)})})
            await page.setContent(panel.webview.html)
            await page.waitForFunction(()=>document.querySelector('#notice').innerText==='Synchronisé')
        }
        modelText=encode(starter())
        await new BlockEditor().resolveCustomTextEditor(doc,panel)
        await visit()
        const run=async()=>{
            await page.click('#simulate')
            await page.waitForSelector('#scope:visible')
        }
        const snap=async name=>{
            if(process.env.MFV_PREVIEW)await page.screenshot({path:process.env.MFV_PREVIEW.replace('figures.png',name+'.png'),fullPage:true})
        }
        await page.click('[data-kind=Gain]')
        await run()
        assert.match(await page.locator('#samples').innerText(),/1.977/)
        await snap('studio')
        await page.fill('[data-key=Gain]','3')
        await page.press('[data-key=Gain]','Enter')
        await page.waitForSelector('#scope',{state:'hidden'})
        await run()
        assert.match(await page.locator('#samples').innerText(),/2.966/)
        assert.match(modelText,/Gain "3"/)
        const box=await page.locator('[data-kind=Gain]').boundingBox()
        await page.mouse.move(box.x+50,box.y+30)
        await page.mouse.down()
        await page.mouse.move(box.x+80,box.y+105,{steps:6})
        await page.mouse.up()
        await page.waitForFunction(()=>document.querySelector('#notice').innerText==='Modifié')
        assert.match(modelText,/Position \[280, 180/)
        await page.click('#save-model')
        await page.waitForFunction(()=>document.querySelector('#notice').innerText==='Enregistré')
        await visit()
        assert.equal(await page.locator('[data-kind=Gain] span').innerText(),'× 3')
        await page.locator('[data-wire]').first().press('Delete')
        assert.equal(await page.locator('[data-wire]').count(),2)
        await page.locator('.out').first().click()
        await page.locator('.in').first().click()
        assert.equal(await page.locator('[data-wire]').count(),3)
        await run()
        modelText=encode({blocks:[],wires:[]})
        doc.version++
        editListener({document:doc})
        await page.waitForSelector('.empty')
        await page.keyboard.press('/')
        await page.keyboard.type('echelon')
        assert.equal(await page.locator('#matches').innerText(),'1')
        await page.fill('#query','missingXYZ')
        await page.waitForSelector('#no-block')
        await page.click('#clear-query')
        await page.fill('#query','sum')
        assert.equal(await page.locator('.tile:visible span').innerText(),'Somme')
        await page.fill('#query','constant')
        await page.press('#query','Enter')
        await page.fill('#query','gain')
        await page.locator('[data-block=Gain]').dragTo(page.locator('#board'),{targetPosition:{x:314,y:72}})
        assert.equal(await page.locator('[data-kind=Gain]').count(),1)
        await page.fill('#query','scope')
        await page.click('[data-block=Scope]')
        await page.fill('#query','integrateur')
        await page.press('#query','ArrowDown')
        await page.keyboard.press('Enter')
        await page.fill('#query','')
        await page.press('#query','Escape')
        await page.click('#remove-block')
        assert.equal(await page.locator('.box').count(),3)
        for(let i=0;i<2;i++){
            await page.locator('.out').nth(i).click()
            await page.locator('.in').nth(i).click()
        }
        await run()
        assert.match(await page.locator('#samples').innerText(),/Gain\s+2/)
        await page.locator('#board').dblclick({position:{x:300,y:245}})
        assert.ok(await page.locator('#query').evaluate(el=>el===document.activeElement))
        await page.fill('#query','pid discret')
        await page.press('#query','Enter')
        await page.waitForSelector('[data-kind=DiscretePIDController]')
        assert.equal(await page.locator('.chosen').evaluate(el=>el.offsetTop),210)
        await page.click('#remove-block')
        await page.setViewportSize({width:490,height:850})
        await page.click('#fit-board')
        assert.ok((await page.locator('.box').last().boundingBox()).x<400)
        assert.ok(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth))
        await snap('studio-narrow')
        await page.click('#toggle-library')
        await page.fill('#query','oscillo')
        await page.waitForSelector('[data-block=Scope]')
        await snap('studio-mobile-library')
        await page.press('#query','Escape')
        modelText='Model {\n  Name "Foreign"\n}\n'
        doc.version++
        editListener({document:doc})
        await page.waitForFunction(()=>document.querySelector('#notice').innerText==='Lecture seule')
        assert.deepEqual(errors,[])
        console.log('Editor: move, wire, disconnect, add, remove, update, reload, simulate, narrow panel and foreign model guard OK')
    } finally {panel.close?.();await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1})
