// Run from extension with Playwright available and MFV_TEST_OUT pointing to the extracted VSIX.
const assert=require('node:assert/strict')
const path=require('node:path')
const {chromium}=require('playwright')
const {buildSync}=require('esbuild')

function load(name,host){
    const code=buildSync({entryPoints:['src/'+name+'.ts'],platform:'node',bundle:true,external:['vscode'],write:false})
    const mod={}
    new Function('module','require','__dirname',code.outputFiles[0].text)(mod,key=>key==='vscode'?host:require(key),path.resolve(process.env.MFV_TEST_OUT||'out'))
    return mod.exports
}

async function check(browser,session,language){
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
    const host={workspace:{isTrusted:true},env:{language},ViewColumn:{Two:2},window:{createWebviewPanel:()=>({webview,onDidDispose(){}})}}
    const {VariableExplorerPanel:panel}=load('VariableExplorerPanel',host)
    const report=await session.call('run','A=reshape(1:240,20,12); B=1;')
    panel.show(async name=>{
        requests++
        return session.getMatrix(name)
    },(...args)=>session.editCell(...args))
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
    const cell=page.locator('[data-cell="19,11"]')
    const jump=async(row,col)=>{
        await page.locator('#matrix input[type=number]').first().fill(String(row))
        await page.locator('#matrix input[type=number]').last().fill(String(col))
        await page.getByRole('button',{name:language==='fr'?'Aller à la cellule':'Go to cell'}).click()
        await page.locator('[data-cell="'+(row-1)+','+(col-1)+'"]:focus').waitFor()
    }
    await jump(2,1)
    await jump(20,12)
    assert.equal(requests,1)
    await cell.click()
    await page.fill('#cell-value','2+2')
    await page.press('#cell-value','Enter')
    assert.equal(await page.locator('#cell-value').evaluate(el=>el.validity.valid),false)
    await page.press('#cell-value','Escape')
    assert.equal(await page.locator('#editor').count(),0)
    await cell.click()
    await page.fill('#cell-value','-3.5e1')
    await page.press('#cell-value','Enter')
    await cell.filter({hasText:'-35'}).waitFor()
    assert.equal((await session.getMatrix('A')).real[239],-35)
    await page.getByRole('button',{name:language==='fr'?'Annuler la modification':'Undo edit'}).click()
    await cell.filter({hasText:'240'}).waitFor()
    assert.equal((await session.getMatrix('A')).real[239],240)
    await cell.click()
    await session.call('run','A(1,1)=99;')
    await page.fill('#cell-value','17')
    await page.press('#cell-value','Enter')
    await page.getByRole('button',{name:language==='fr'?'Recharger':'Reload'}).click()
    await page.locator('[data-cell="0,0"]').filter({hasText:'99'}).waitFor()
    assert.equal((await session.getMatrix('A')).real[239],240)
    await webview.postMessage({type:'update',revision:4,vars:[]})
    assert.ok(await page.locator('#matrix').isHidden())
    assert.deepEqual(errors,[])
    await page.close()
    console.log(language,'filter, sort, matrix pagination, edit, undo and stale rejection OK')
}

;(async()=>{
    const {RustSession}=load('RustSession')
    const session=new RustSession(true)
    const browser=await chromium.launch({executablePath:process.env.MFV_CHROMIUM,headless:true})
    try{for(const language of ['en','fr'])await check(browser,session,language)}
    finally{session.dispose();await browser.close()}
})().catch(e=>{console.error(e);process.exitCode=1})
