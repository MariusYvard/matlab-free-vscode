// Optional headless test. Run in extension/ with Playwright and Chrome.
const { chromium } = require('playwright')
const { buildSync } = require('esbuild')
const assert = require('node:assert/strict')
const { readFileSync } = require('node:fs')
const { join } = require('node:path')

// Use the shipped diagram markup, styles and viewer. Only the VS Code message
// bridge and the solver result are synthetic, so the grid need not be uniform.
const source = buildSync({
    stdin: {
        contents: `import {diagrams} from './src/Charts'
        import {viewerStyle} from './src/ViewerStyle'
        document.head.appendChild(document.createElement('style')).textContent=viewerStyle
        document.body.innerHTML=diagrams([{name:'Test',blocks:[{type:'Scope',id:'1',name:'Scope'}],links:[]}])
        window.acquireVsCodeApi=()=>({postMessage:msg=>window.request=msg})`,
        resolveDir: process.cwd()
    }, bundle:true, write:false
}).outputFiles[0].text
const viewer = process.env.MFV_TEST_OUT
    ? readFileSync(join(process.env.MFV_TEST_OUT,'viewer.js'),'utf8')
    : buildSync({entryPoints:['src/viewer.ts'],bundle:true,write:false}).outputFiles[0].text

async function main(){
    const executablePath=process.env.MFV_CHROMIUM
    const browser = await chromium.launch(executablePath?{executablePath,headless:true}:{channel:'chrome',headless:true})
    try {
        const page = await browser.newPage({viewport:{width:960,height:750}})
        page.setDefaultTimeout(5000)
        const errors=[]
        page.on('pageerror',err=>errors.push(String(err)))
        await page.setContent('<!doctype html><style>button{border:0}canvas{display:block;width:100%}</style><body></body>')
        await page.addScriptTag({content:source})
        await page.addScriptTag({content:viewer})
        const wave=page.locator('#wave'),time=page.locator('#time')
        const measure=page.getByRole('button',{name:'Mesurer',exact:true})
        const simulate=async()=>{
            await page.click('#simulate')
            assert.equal(await page.evaluate(()=>window.request.type),'simulate')
            await page.evaluate(()=>window.postMessage({type:'result',index:0,result:{
                method:'Test',states:1,time:[0,0.03,0.24,0.31,1,1.1],
                traces:[
                    {scope:'Scope',source:'V',port:1,values:[0,1.25,4,0,9,10]},
                    {scope:'Scope',source:'I',port:2,values:[1,3,2,4,5,7]}
                ]
            }},'*'))
            await wave.waitFor()
        }
        await simulate()
        await wave.press('b')
        assert.match(await time.innerText(),/t = 0 s/)
        await wave.press('PageDown')
        assert.match(await time.innerText(),/t = 0.03 s/)
        await wave.press('h')
        assert.match(await time.innerText(),/t = 1.1 s/)
        await wave.press('PageUp')
        assert.match(await time.innerText(),/t = 1 s/)
        await wave.press('End')
        assert.match(await time.innerText(),/t = 1.1 s/)
        await wave.press('Home')
        assert.equal(await measure.getAttribute('aria-pressed'),'false')
        assert.equal(await page.locator('#scope .readings').getAttribute('aria-atomic'),'true')
        await page.click('#stats')
        const stats=page.locator('#statistics tbody tr')
        assert.equal(await stats.count(),2)
        const values=await stats.first().locator('td').allTextContents()
        assert.deepEqual(values.slice(1,4),['0','10','10'])
        assert.ok(Math.abs(Number(values[5])-Math.sqrt((1.25**2+16+81+100)/6))<1e-8)
        await page.click('#night')
        assert.equal(await page.locator('#night').getAttribute('aria-pressed'),'true')
        const bounds=await wave.boundingBox()
        const at=t=>({x:66+t/1.1*(bounds.width-100),y:80})
        await wave.click({position:at(.026)})
        await measure.click()
        await wave.press('ArrowRight')
        assert.equal(await time.innerText(),'A 0.03 s · B 0.24 s · Δt = 0.21 s')
        const differences=page.locator('#samples .difference')
        assert.deepEqual(await differences.allTextContents(),['Δy = 2.75','Δy = -1'])
        await wave.press('Shift+ArrowRight')
        assert.match(await time.innerText(),/Δt = 0 s/)
        await wave.click({position:at(1.09),modifiers:['Shift']})
        assert.equal(await time.innerText(),'A 1.1 s · B 0.24 s · Δt = -0.86 s')
        assert.deepEqual(await differences.allTextContents(),['Δy = -6','Δy = -5'])
        await page.locator('#signals button').first().click()
        assert.deepEqual(await differences.allTextContents(),['Δy = -5'])
        await wave.click({position:at(.30)})
        await wave.press('=')
        await wave.press('=')
        assert.equal(await time.innerText(),'A 1.1 s (hors vue) · B 0.31 s · Δt = -0.79 s')
        assert.equal(await stats.count(),1)
        assert.doesNotMatch(await page.locator('#statistics caption').innerText(),/^6 /)
        await page.click('#anchor')
        assert.deepEqual(await differences.allTextContents(),['Δy = 0'])
        await wave.press('Escape')
        assert.equal(await measure.getAttribute('aria-pressed'),'false')
        await wave.press('m')
        assert.equal(await measure.getAttribute('aria-pressed'),'true')
        await wave.press('ArrowLeft')
        await page.evaluate(()=>document.body.className='vscode-dark')
        await page.setViewportSize({width:320,height:750})
        assert.equal(await time.innerText(),'A 0.31 s · B 0.24 s · Δt = -0.07 s')
        await wave.press('r')
        const reading=page.locator('#scope-repeat')
        assert.match(await reading.textContent(),/A 0.31 s · B 0.24 s · écart de temps -0.07 s.*écart de valeur/)
        const firstReading=await reading.textContent()
        await wave.press('r')
        assert.notEqual(await reading.textContent(),firstReading)
        assert.equal(await time.innerText(),'A 0.31 s · B 0.24 s · Δt = -0.07 s')
        assert.ok(await page.locator('#scope').evaluate(el=>el.scrollWidth===el.clientWidth))
        await page.click('#fit')
        assert.equal(await measure.getAttribute('aria-pressed'),'false')
        await measure.click()
        await page.fill('#step','0.005')
        assert.ok(await wave.isHidden())
        await simulate()
        assert.equal(await measure.getAttribute('aria-pressed'),'false')
        assert.equal(await page.locator('#samples span').count(),2)
        await page.click('#keep-run')
        const compare=async(time,source='V')=>page.evaluate(({time,source})=>window.postMessage({type:'result',index:0,result:{
            method:'nouveau',time,states:1,traces:[
                {scope:'Scope',source,port:1,values:[0,1.25,4,0,9,7]},
                {scope:'Scope',source:'I',port:2,values:[1,3,2,4,5,7]}
            ]}},'*'),{time,source})
        const ticks=[0,.03,.24,.31,1,1.1]
        await compare(ticks.slice(1))
        await page.getByText(/instants différents/).waitFor()
        await compare(ticks,'W')
        await page.getByText(/voies différentes/).waitFor()
        await compare(ticks)
        await page.locator('#comparison[data-ready=true]').waitFor()
        assert.equal(await page.locator('.error-sample').first().textContent(),'Écart réf. -3')
        assert.equal(await stats.first().locator('td').last().textContent(),'3')
        await page.selectOption('#time-unit','1000')
        assert.equal(await time.innerText(),'t = 1100 ms')
        await page.click('#stack')
        const stacked=(await wave.boundingBox()).height
        await page.click('#error-view')
        assert.deepEqual((await stats.first().locator('td').allTextContents()).slice(1,4),['-3','0','3'])
        assert.match(await page.locator('#peak-reading').innerText(),/3 à 1100 ms · V/)
        await page.locator('#signals button').first().click()
        assert.ok((await wave.boundingBox()).height<stacked)
        assert.match(await page.locator('#peak-reading').innerText(),/0 à 0 ms · I/)
        await page.locator('#signals button').first().click()
        await wave.press('ArrowLeft')
        await page.click('#peak')
        assert.equal(await time.innerText(),'t = 1100 ms · fixé')
        const [csv]=await Promise.all([page.waitForEvent('download'),page.click('#scope-csv')])
        const lines=readFileSync(await csv.path(),'utf8').trim().split(/\r?\n/)
        assert.match(lines[0],/^"Temps \(ms\)",.*réf. Test.*écart/)
        assert.equal(lines.length,7)
        assert.equal(lines.at(-1),'1100,7,10,-3,7,7,0')
        await page.click('#keep-run')
        assert.equal(await page.locator('.error-sample').count(),0)
        assert.equal(await stats.first().locator('td').count(),6)
        assert.ok(await page.locator('#error-view').isHidden())
        await page.selectOption('#channel-ref','1')
        assert.match(await page.locator('#comparison').innerText(),/Scope \/ I/)
        assert.match(await page.locator('#peak-reading').innerText(),/4 à/)
        await page.click('#error-view')
        await page.click('#peak')
        assert.match(await time.innerText(),/310 ms/)
        await page.selectOption('#channel-ref','')
        assert.ok(await page.locator('#error-view').isHidden())
        assert.deepEqual(errors,[])
        await page.context().close()
    } finally { await browser.close() }
    console.log('Scope OK · signed sample differences, irregular time, keyboard, mouse, zoom, reset and narrow layout')
}
main().catch(e=>{console.error(e);process.exitCode=1})
