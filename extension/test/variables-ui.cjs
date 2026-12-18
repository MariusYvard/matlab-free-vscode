// Run from extension with Playwright available and MFV_TEST_OUT pointing to the extracted VSIX.
const assert=require('node:assert/strict')
const path=require('node:path')
const {chromium}=require('playwright')
const {buildSync}=require('esbuild')
const {session}=require('../../test/perf/worker.cjs')
const worker=path.resolve(process.env.MFV_TEST_OUT||'out','worker.js')

function load(name,host){
    const code=buildSync({entryPoints:['src/'+name+'.ts'],platform:'node',bundle:true,external:['vscode'],write:false})
    const mod={}
    new Function('module','require',code.outputFiles[0].text)(mod,key=>key==='vscode'?host:require(key))
    return mod.exports
}

async function check(browser,call,language){
    const page=await browser.newPage()
    page.setDefaultTimeout(5000)
    const errors=[]
    page.on('pageerror',e=>errors.push(e.message))
    page.on('console',m=>{if(m.type()==='error')errors.push(m.text())})
    let receive,requests=0
    const webview={
        onDidReceiveMessage(f){receive=f},
        postMessage:m=>page.evaluate(data=>window.dispatchEvent(new MessageEvent('message',{data})),m)
    }
    const host={env:{language},ViewColumn:{Two:2},window:{createWebviewPanel:()=>({webview,onDidDispose(){}})}}
    const {VariableExplorerPanel:panel}=load('VariableExplorerPanel',host)
    const {decodeMatrix}=load('Binary')
    const report=await call('run','A=reshape(1:240,20,12); B=1;')
    panel.show(async name=>{
        requests++
        return decodeMatrix(await call('getMatrix',name),name)
    })
    panel.update(report.vars)
    await page.exposeFunction('relay',receive)
    await page.evaluate(()=>{window.acquireVsCodeApi=()=>({postMessage:m=>window.relay(m)})})
    await page.setContent(webview.html)
    assert.equal(await page.locator('html').getAttribute('lang'),language)
    await page.click('[data-key=name]')
    assert.equal(await page.locator('td.name').first().innerText(),'B')
    await page.fill('#search','a')
    assert.equal(await page.locator('td.name').count(),1)
    await page.click('td.name button')
    assert.equal(await page.locator('#matrix tr:nth-child(2) td:nth-of-type(2)').innerText(),'21')
    await page.getByRole('button',{name:/↓/}).click()
    await page.getByRole('button',{name:/→/}).click()
    assert.equal(await page.locator('#matrix tr:last-child td:last-child').innerText(),'240')
    assert.equal(requests,1)
    await webview.postMessage({type:'update',revision:2,vars:[]})
    assert.ok(await page.locator('#matrix').isHidden())
    assert.deepEqual(errors,[])
    await page.close()
    console.log(language,'filter, sort and matrix pagination OK')
}

session(worker,async call=>{
    const browser=await chromium.launch({executablePath:process.env.MFV_CHROMIUM,headless:true})
    try{for(const language of ['en','fr'])await check(browser,call,language)}
    finally{await browser.close()}
}).catch(e=>{console.error(e);process.exitCode=1})
