// Run from extension with Playwright, optionally against a packaged viewer.
const {chromium}=require('playwright')
const {buildSync}=require('esbuild')
const assert=require('node:assert/strict')
const fs=require('node:fs')
const path=require('node:path')
const source=buildSync({stdin:{resolveDir:process.cwd(),contents:`
    import {charts} from './src/Charts'
    import {viewerStyle} from './src/ViewerStyle'
    document.head.appendChild(document.createElement('style')).textContent=viewerStyle
    document.body.innerHTML=charts(['V','V','A','V','V'].map((u,i)=>({
        kind:'plot',x:[0,1,2],y:[1,2,3],xlabel:'Time (s)',ylabel:'Signal ('+u+')',logY:i===4
    })))`},bundle:true,write:false}).outputFiles[0].text
const viewer=process.env.MFV_TEST_OUT?
    fs.readFileSync(path.join(process.env.MFV_TEST_OUT,'viewer.js'),'utf8'):
    buildSync({entryPoints:['src/viewer.ts'],bundle:true,write:false}).outputFiles[0].text

async function main(){
    const browser=await chromium.launch({executablePath:process.env.MFV_CHROMIUM,headless:true})
    try{
        const page=await browser.newPage({viewport:{width:1140,height:840}})
        page.setDefaultTimeout(5000)
        const errors=[]
        page.on('pageerror',err=>errors.push(String(err)))
        await page.setContent('<!doctype html><body></body>')
        await page.addScriptTag({content:source})
        await page.addScriptTag({content:viewer})
        const press=(a,i=0)=>page.locator('[data-action="'+a+'"]').nth(i).evaluate(b=>b.click())
        const dims=()=>page.locator('svg[data-spectrum]').evaluateAll(nodes=>nodes.map(s=>{
            const v=s.viewBox.baseVal
            return [Math.round(v.width),Math.round(v.height)]
        }))
        await press('units',3)
        await page.locator('.y-group').nth(3).selectOption('B')
        await press('linkY')
        await press('in')
        assert.deepEqual(await dims(),[[670,200],[670,200],[670,300],[670,300],[670,300]])
        await press('linkAxes')
        await press('in')
        assert.deepEqual(await dims(),[[447,133],[447,133],[447,300],[447,300],[447,300]])
        await press('home')
        assert.deepEqual(await dims(),Array(5).fill([670,300]))
        const pending=page.waitForEvent('download')
        await press('exportData')
        const csv=fs.readFileSync(await (await pending).path(),'utf8')
        assert.match(csv,/"X s","Y V"/)
        assert.match(csv,/0,1\r\n1,2\r\n2,3/)
        assert.deepEqual(errors,[])
        console.log('Axes Y, independent X, group, units, log scale, reset and CSV passed')
    }finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1})
