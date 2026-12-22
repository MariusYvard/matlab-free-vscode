const {chromium}=require('playwright')
const {pathToFileURL}=require('node:url')
const fs=require('node:fs'),path=require('node:path')
const assert=require('node:assert/strict')
function percentile(samples,p){
 const ordered=[...samples].sort((a,b)=>a-b)
 const position=(ordered.length-1)*p/100
 const i=Math.floor(position)
 const next=ordered[i+1]??ordered[i]
 return ordered[i]+(next-ordered[i])*(position-i)
}
;(async()=>{
 const b=await chromium.launch({executablePath:process.env.MFV_CHROMIUM,headless:true})
 const all=JSON.parse(fs.readFileSync('docs/benchmark-056.json')).rows
 const url=pathToFileURL(path.resolve('docs/performances-056.html')).href
 try{
  const page=await b.newPage({viewport:{width:1440,height:900}})
  const errors=[]
  page.on('pageerror',e=>errors.push(e.message))
  await page.goto(url)
  await page.waitForSelector('#dashboard')
  assert.deepEqual(await page.evaluate(()=>all),all)
  if(process.env.MFV_SHOTS)await page.screenshot({path:path.join(process.env.MFV_SHOTS,'desktop.png')})
  const options=id=>page.locator('#'+id+' option').evaluateAll(a=>a.map(x=>x.value))
  for(const name of await options('family')){
   await page.selectOption('#family',name)
   if(name.startsWith('Archives')){
     assert.equal((await options('target')).length,7)
     assert.match(await page.locator('#notice').innerText(),/0.54.0/)
   }
   for(const metric of ['50','90','95','99','100']){
    await page.selectOption('#metric',metric)
    assert.equal(await page.locator('#rows tr').count(),all.filter(r=>r.family===name).length)
    assert.doesNotMatch(await page.locator('#dashboard').innerText(),/NaN|undefined|Infinity/)
   }
   console.log(name,await page.locator('#rows tr').count())
  }
  await page.click('#reset')
  const first=all[0]
  await page.selectOption('#target',first.target)
  await page.selectOption('#campaign',first.campaign)
  await page.selectOption('#kind',first.kind)
  await page.selectOption('#sort','slow')
  await page.selectOption('#metric','95')
  const filtered=all.filter(x=>['family','target','campaign','kind'].every(k=>x[k]===first[k]))
  assert.equal(await page.locator('#rows tr').count(),filtered.length)
  let exported
  for(const type of ['json','csv']){
   const dl=page.waitForEvent('download')
   await page.click('#'+type)
   const file=await dl
   const raw=fs.readFileSync(await file.path(),'utf8')
   if(type==='json'){
     exported=JSON.parse(raw)
     assert.equal(exported.length,filtered.length)
     for(const [i,x] of exported.entries()){
       const orig=filtered.find(y=>y.key===x.key)
       assert.deepEqual(x.A,orig.A);assert.deepEqual(x.B,orig.B)
       assert.equal(x.a,percentile(orig.A,95))
       assert.equal(x.b,percentile(orig.B,95))
       assert.equal(x.delta,100*(x.b/x.a-1))
       if(i)assert.ok(exported[i-1].delta>=x.delta)
     }
   }else{
     const lines=raw.split('\r\n')
     assert.equal(lines.length,filtered.length+1)
     assert.equal(lines[0],'family,target,campaign,kind,key,name,unit,a,b,delta,metric,nA,nB')
     for(const [i,row] of exported.entries()){
       const expected=[row.family,row.target,row.campaign,row.kind,row.key,row.name,row.unit,row.a,row.b,row.delta,95,row.A.length,row.B.length]
       assert.equal(lines[i+1],expected.map(value=>'"'+String(value).replaceAll('"','""')+'"').join(','))
     }
   }
  }
  await page.fill('#search','no matching row')
  assert.equal(await page.locator('#rows tr').count(),0)
  assert.ok(await page.locator('#csv').isDisabled())
  await page.click('#reset')
  for(const width of [390,768,1440]){
   await page.setViewportSize({width,height:844})
   assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth),width)
   await page.locator('#rows button').first().click()
   assert.equal(await page.locator('#percentiles tr').count(),6)
   assert.doesNotMatch(await page.locator('dialog').innerText(),/NaN|undefined|Infinity/)
   assert.ok((await page.locator('#curveB').getAttribute('points')).length>100)
   await page.keyboard.press('Escape')
   assert.ok(await page.locator('dialog').isHidden())
   if(width===390&&process.env.MFV_SHOTS)await page.screenshot({path:path.join(process.env.MFV_SHOTS,'mobile.png'),fullPage:true})
  }
  assert.deepEqual(errors,[])
  console.log(all.length,'rows, raw data, filters, sorting, CSV, JSON, 390/768/1440 OK')
 }finally{await b.close()}
})().catch(e=>{console.error(e);process.exitCode=1})
