// From extension/: node test/inspection068.cjs path/to/oscilloscope-066.html outputDirectory
const {chromium}=require('playwright')
const assert=require('node:assert/strict')
const fs=require('node:fs')
const path=require('node:path')
const {pathToFileURL}=require('node:url')

async function main(){
    const url=pathToFileURL(path.resolve(process.argv[2])).href
    const dir=path.resolve(process.argv[3])
    const browser=await chromium.launch({executablePath:process.env.MFV_CHROMIUM,headless:true})
    try{
        const page=await browser.newPage({offline:true,viewport:{width:1440,height:950}})
        page.setDefaultTimeout(15000)
        const errors=[]
        page.on('pageerror',e=>errors.push(String(e)))
        await page.goto(url)
        assert.equal(page.url(),url)
        const panel=page.locator('#interval-panel')
        await panel.locator('tbody tr').first().waitFor()
        const first=panel.locator('tbody tr').first().locator('td')
        const summary=await first.allTextContents()
        const download=page.waitForEvent('download')
        await panel.locator('button').click()
        const csv=fs.readFileSync(await (await download).path(),'utf8')
        const rows=csv.trim().split(/\r?\n/).slice(1).map(s=>s.split(',').map(Number))
        const y=rows.map(r=>r[1])
        const level=(Math.min(...y)+Math.max(...y))/2
        let up=0,down=0,time=0,firstEdge
        for(let i=1;i<rows.length;i++){
            const [a,u]=rows[i-1],[b,v]=rows[i]
            if((u>level)===(v>level)){
                if(u>level)time+=b-a
                continue
            }
            const x=a+(level-u)*(b-a)/(v-u)
            firstEdge??=x
            if(v>u){up++;time+=b-x}
            else{down++;time+=x-a}
        }
        assert.ok(up+down>0)
        const mode=panel.getByRole('combobox',{name:'Mesure'})
        await mode.selectOption('edges')
        const input=panel.getByRole('spinbutton',{name:'Seuil'})
        await input.fill(String(level))
        const result=await first.allTextContents()
        assert.deepEqual(result.slice(0,3),[summary[0],String(up),String(down)])
        assert.ok(Math.abs(+result[3]-firstEdge)<1e-7)
        assert.ok(Math.abs(+result[4]-time)<1e-7)
        await panel.screenshot({path:path.join(dir,'franchissements-068.png')})
        await input.fill('')
        assert.match(await panel.locator('caption').innerText(),/seuil fini/)
        assert.ok(await panel.locator('button').isDisabled())
        await input.fill(String(Math.max(...y)))
        assert.deepEqual((await first.allTextContents()).slice(1),['0','0','Aucun','0'])
        await mode.selectOption('summary')
        assert.deepEqual(await first.allTextContents(),summary)
        assert.deepEqual(errors,[])
        const report={browser:browser.version(),samples:rows.length,level,up,down,firstEdge,time,result}
        fs.writeFileSync(path.join(dir,'franchissements-068.json'),JSON.stringify(report,null,2))
        console.log('PASS',report)
    }finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1})
