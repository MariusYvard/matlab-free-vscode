// From extension/: node test/inspection069.cjs path/to/oscilloscope-066.html outputDirectory
// The sibling coupes demo is used for the keyboard and ARIA smoke test.
const {chromium}=require('playwright')
const assert=require('node:assert/strict')
const fs=require('node:fs'),path=require('node:path')
const {pathToFileURL}=require('node:url')

async function main(){
    const source=path.resolve(process.argv[2]),dir=path.resolve(process.argv[3])
    fs.mkdirSync(dir,{recursive:true})
    const browser=await chromium.launch({executablePath:process.env.MFV_CHROMIUM,headless:true})
    try{
        const page=await browser.newPage({offline:true,viewport:{width:1440,height:950}})
        page.setDefaultTimeout(20000)
        const errors=[]
        page.on('pageerror',e=>errors.push(String(e)))
        async function open(file){
            const url=pathToFileURL(file).href
            await page.goto(url)
            assert.equal(page.url(),url)
        }
        await open(source)
        const panel=page.locator('#interval-panel')
        await panel.locator('tbody tr').first().waitFor()
        const wave=page.locator('#wave'),time=page.locator('#time')
        const mode=panel.getByRole('combobox',{name:'Mesure'})
        await mode.selectOption('cycles')
        const threshold=panel.getByRole('spinbutton',{name:'Seuil'})
        await threshold.fill('0.5')
        const first=panel.locator('tbody tr').first()
        assert.match(await first.innerText(),/Deux fronts montants/)
        await wave.press('j')
        assert.match(await time.innerText(),/Front montant/)
        const demo=await time.innerText()
        // Inject only a local viewer fixture, separately from the feedback
        // model. Use trajectories with known interpolated rising and falling
        // crossings so no solver reference or native binary is needed.
        const fixture={method:'Test UI · grille irrégulière',states:0,time:[0,1,2,3,5,7,9,10],traces:[
            {source:'Impulsions',scope:'Étalon',port:1,values:[-1,1,-1,1,-1,1,-1,-1]},
            {source:'Constante',scope:'Étalon',port:2,values:[1,1,1,1,1,1,1,1]}
        ]}
        await page.evaluate(result=>window.dispatchEvent(new MessageEvent('message',{data:{
            type:'result',index:document.getElementById('systems').selectedIndex,result
        }})),fixture)
        await threshold.fill('0')
        const cells=await first.locator('td').allTextContents()
        assert.equal(cells.length,5)
        for(const [i,n] of [2,2.75,2/5.5,250/5.5].entries())assert.ok(Math.abs(+cells[i+1]-n)<1e-6,cells)
        await wave.press('j')
        assert.match(await time.innerText(),/Front descendant à 8 s/)
        const backward=await time.innerText()
        await wave.press('k')
        assert.match(await time.innerText(),/Front descendant à 8 s/)
        const forward=await time.innerText()
        assert.notEqual(backward,forward)
        await panel.screenshot({path:path.join(dir,'cycles-069.png')})
        await wave.press('m')
        await wave.press('Shift+j')
        assert.match(await time.innerText(),/A 7 s.*B 9 s/)
        await wave.press('Escape')
        await page.locator('#signals button').first().click()
        await wave.press('j')
        assert.match(await time.innerText(),/Aucun front précédent/)
        await threshold.fill('')
        assert.match(await panel.locator('caption').innerText(),/seuil fini/)

        await open(path.join(path.dirname(source),path.basename(source).replace('oscilloscope','coupes')))
        const left=page.locator('.stage canvas').first()
        const link=page.locator('[data-action=link]')
        const reading=page.locator('.camera-reading').first()
        await left.press('r')
        const orientation=await reading.textContent()
        assert.match(orientation,/Azimut.*Élévation.*Zoom/)
        await left.press('r')
        assert.notEqual(await reading.textContent(),orientation)
        const before=await link.getAttribute('aria-pressed')
        await left.press('l')
        assert.notEqual(await link.getAttribute('aria-pressed'),before)
        await left.press('l')
        assert.equal(await link.getAttribute('aria-pressed'),before)
        assert.deepEqual(errors,[])
        const report={browser:browser.version(),demo,fixture,cells,backward,forward,orientation}
        fs.writeFileSync(path.join(dir,'inspection069.json'),JSON.stringify(report,null,2))
        console.log('PASS',cells,orientation)
    }finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1})
