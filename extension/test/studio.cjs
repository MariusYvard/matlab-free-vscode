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
    window:{},commands:{},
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
        postMessage:msg=>require('./webview-bridge.cjs')(page,msg)
    }
}
function bundle(file){
    const code=buildSync({entryPoints:['src/'+file+'.ts'],platform:'node',bundle:true,external:['vscode'],write:false}).outputFiles[0].text
    const mod={}
    new Function('module','require','__dirname',code)(mod,k=>k==='vscode'?host:require(k),out)
    return mod.exports
}
const {BlockEditor,importDiagram}=bundle('BlockEditor')
const {starter,encode,cascade,mixer,catalog}=bundle('BlockModel')
// Interface ports are managed by the subsystem inspector.
const insertable=Object.keys(catalog).filter(k=>!['Inport','Outport'].includes(k)).sort()
async function importCheck(file){
    const folder=fs.mkdtempSync(path.join(require('node:os').tmpdir(),'mfv-copy-'))
    const uri=path=>({path,scheme:'file',fsPath:path})
    const dest=uri(path.join(folder,'copy.mdl'))
    const source=uri(path.resolve(file)),before=fs.readFileSync(source.path)
    let opened=false
    host.workspace.isTrusted=true
    host.workspace.fs={stat:u=>fs.statSync(u.path),readFile:u=>fs.readFileSync(u.path)}
    Object.assign(host.window,{showQuickPick:async list=>list[0],showSaveDialog:async()=>dest,showInformationMessage:async()=>true})
    host.commands.executeCommand=async(cmd,u,type)=>{opened=cmd==='vscode.openWith'&&u===dest&&type==='matlab-free.blocks'}
    const {RustSession}=bundle('RustSession')
    const engine=new RustSession()
    try{
        await importDiagram(source)
        assert.ok(opened)
        const copy=fs.readFileSync(dest.path)
        const read=data=>engine.diagram(data,async name=>fs.readFileSync(path.join(path.dirname(file),name+'.mdl')))
        const run=async bytes=>{
            const sys=(await read(bytes)).systems[0]
            const args=path.basename(file)==='raide.mdl'
                ? [{...sys,solver:'stiff'},2,0.001,1]
                : [sys,5,0.01,1]
            const result=await engine.call('simulate',JSON.stringify(args))
            return result.traces.map(t=>t.values)
        }
        assert.deepEqual(await run(copy),await run(before))
        await assert.rejects(importDiagram(source),/existe déjà/)
        assert.deepEqual(fs.readFileSync(dest.path),copy)
        assert.deepEqual(fs.readFileSync(source.path),before)
        console.log('Editable copy, equivalent traces and original preserved:',path.basename(file))
    }finally{
        engine.dispose()
        if(fs.existsSync(dest.path))fs.unlinkSync(dest.path)
        fs.rmdirSync(folder)
    }
}
async function main(){
    for(const f of ['../examples/assembly.mdl','../examples/moteur.mdl','../examples/triphase.mdl','../examples/raide.mdl','../examples/zero_pole_discret.mdl',...process.argv.slice(2)])await importCheck(f)
    const browser=await chromium.launch(process.env.MFV_CHROMIUM
        ? {executablePath:process.env.MFV_CHROMIUM,headless:true}
        : {channel:'chrome',headless:true})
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
        const startVersion=doc.version
        const links=page.locator('#block-links button')
        assert.equal(await links.count(),2)
        await links.first().press('Enter')
        assert.equal(await page.locator('.chosen .body').getAttribute('data-kind'),'Step')
        assert.ok(await page.locator('.chosen .body').evaluate(el=>el===document.activeElement))
        await links.first().click()
        assert.equal(await page.locator('.chosen .body').getAttribute('data-kind'),'Gain')
        assert.equal(doc.version,startVersion)
        await run()
        assert.match(await page.locator('#samples').innerText(),/1.977/)
        await snap('studio')
        await page.click('#stats')
        await page.click('#night')
        await page.waitForSelector('#statistics tbody tr')
        if(process.env.MFV_PREVIEW)await page.locator('#scope').screenshot({path:process.env.MFV_PREVIEW.replace('figures.png','scope.png')})
        await page.click('#night')
        await page.click('#stats')
        const tiles=await page.locator('.tile').evaluateAll(nodes=>nodes.map(el=>el.dataset.block).sort())
        assert.deepEqual(tiles,insertable)
        await page.click('#copy-block')
        assert.equal(await page.locator('[data-kind=Gain]').count(),2)
        assert.equal(await page.locator('#block-links .placeholder').count(),1)
        assert.equal(await page.locator('[data-wire]').count(),3)
        await page.click('#undo')
        assert.equal(await page.locator('[data-kind=Gain]').count(),1)
        await page.keyboard.press('Control+y')
        assert.equal(await page.locator('[data-kind=Gain]').count(),2)
        await page.keyboard.press('Control+z')
        await page.click('#arrange')
        assert.equal(await page.locator('.box').first().evaluate(el=>el.offsetLeft),30)
        await page.click('#undo')
        await page.click('#fit-board')
        await page.click('[data-kind=Gain]')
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
        await page.fill('#query','commutateur')
        await page.press('#query','Enter')
        assert.equal(await page.locator('.chosen .in').count(),3)
        await page.selectOption('[data-key=Criteria]','u2 >= Threshold')
        await page.click('#remove-block')
        await page.fill('#query','porte logique')
        await page.press('#query','Enter')
        await page.selectOption('[data-key=Operator]','NOT')
        assert.equal(await page.locator('.chosen .in').count(),1)
        await page.click('#remove-block')
        for(const [query,kind] of [['moteur cc à vide','DCMotor'],['moteur cc en charge','LoadedDCMotor'],['pont en h','AveragedHBridge'],['buck moyenné','AveragedBuck'],['triphasé','PMSM'],['pont pwm','PWMBridge'],['abaisseur pwm','PWMBuck']]){
            await page.fill('#query',query)
            assert.equal(await page.locator('.tile:visible').getAttribute('data-block'),kind)
        }
        for(const [query,kind] of [['table 1D','Lookup1D'],['table 2D','Lookup2D'],['quantification','Quantizer'],['arrondi','Rounding'],['atan2','Trigonometry'],['modulo','Math'],['signedSqrt','Sqrt'],['hystérésis','Relay'],['backlash','Backlash'],['limiteur de pente','RateLimiter'],['retard pur','TransportDelay']]){
            await page.fill('#query',query)
            await page.press('#query','Enter')
            assert.equal(await page.locator('.chosen .body').getAttribute('data-kind'),kind)
            if(kind==='Rounding')await page.selectOption('[data-key=Operator]','round')
            if(kind==='Sqrt')await page.selectOption('[data-key=Operator]','signedSqrt')
            if(kind==='Math'){
                await page.selectOption('[data-key=Operator]','mod')
                assert.equal(await page.locator('.chosen .in').count(),2)
                await page.selectOption('[data-key=Operator]','square')
                assert.equal(await page.locator('.chosen .in').count(),1)
            }
            if(kind==='Trigonometry'){
                await page.selectOption('[data-key=Operator]','atan2')
                assert.equal(await page.locator('.chosen .in').count(),2)
                await page.selectOption('[data-key=Operator]','tanh')
                assert.equal(await page.locator('.chosen .in').count(),1)
            }
            if(kind==='Lookup2D'){
                await page.selectOption('[data-key=ExtrapMethod]','Linear')
                await page.selectOption('[data-key=InterpMethod]','Nearest')
                assert.equal(await page.inputValue('[data-key=ExtrapMethod]'),'Clip')
                assert.ok(await page.locator('[data-key=ExtrapMethod]').isDisabled())
                await page.selectOption('[data-key=BreakpointsSpecification]','Even spacing')
                assert.equal(await page.inputValue('[data-key=BreakpointsForDimension2Spacing]'),'1')
                await page.selectOption('[data-key=InterpMethod]','Linear Lagrange')
                assert.ok(await page.locator('[data-key=ExtrapMethod]').isEnabled())
            }
            await page.click('#remove-block')
        }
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
        await page.setViewportSize({width:1250,height:940})
        modelText=encode(cascade())
        doc.version++
        editListener({document:doc})
        await page.click('[data-kind=SubSystem]')
        await page.click('#open-child')
        await page.click('[data-kind=Gain]')
        await page.fill('[data-key=Gain]','4')
        await page.press('[data-key=Gain]','Enter')
        await page.selectOption('#solver','adaptive')
        await run()
        assert.match(await page.locator('#status').innerText(),/adaptatif/)
        assert.match(await page.locator('#samples').innerText(),/3.955/)
        await snap('hierarchie')
        await page.selectOption('#solver','stiff')
        await run()
        assert.match(await page.locator('#status').innerText(),/TR-BDF2/)
        assert.match(await page.locator('#samples').innerText(),/3.955/)
        await page.click('[data-kind=SubSystem]')
        await page.click('#open-child')
        assert.equal(await page.locator('#levels button').count(),3)
        await page.click('[data-kind=Inport]')
        assert.ok(await page.locator('#remove-block').isHidden())
        await page.click('#levels button:first-child')
        await page.click('#undo')
        await page.waitForSelector('[data-kind=Gain]')
        assert.match(await page.locator('[data-kind=Gain]').innerText(),/2/)
        await page.click('#redo')
        await visit()
        await run()
        assert.match(await page.locator('#samples').innerText(),/3.955/)
        const folder=fs.mkdtempSync(path.join(require('node:os').tmpdir(),'mfv-export-'))
        const slx=path.join(folder,'model.slx')
        host.window.showSaveDialog=async()=>({scheme:'file',path:slx,fsPath:slx})
        try{
            await page.click('#export-slx')
            await page.waitForFunction(()=>document.querySelector('#guide').innerText.includes('créée'))
            const original=fs.readFileSync(slx)
            assert.equal(original.slice(0,2).toString(),'PK')
            await page.click('#export-slx')
            await page.waitForFunction(()=>document.querySelector('#guide').innerText.includes('impossible'))
            assert.deepEqual(fs.readFileSync(slx),original)
        }finally{
            if(fs.existsSync(slx))fs.unlinkSync(slx)
            fs.rmdirSync(folder)
        }
        modelText=encode(mixer())
        doc.version++
        editListener({document:doc})
        await page.click('[data-kind=SubSystem]')
        await page.selectOption('[data-ports=Inport]','1')
        assert.match(await page.locator('#guide').innerText(),/Débranchez/)
        await page.selectOption('[data-ports=Outport]','3')
        assert.equal(await page.locator('.chosen .out').count(),3)
        await page.selectOption('[data-ports=Outport]','2')
        await run()
        assert.equal(await page.locator('#signals button').count(),2)
        assert.equal(await page.locator('#matches').innerText(),String(insertable.length))
        await snap('multiports')
        host.window.showOpenDialog=async()=>[{path:'../examples/melangeur.mdl'}]
        for(const kind of ['SubSystem','Sum']){
            host.window.showQuickPick=async list=>list.find(x=>x.block.kind===kind)
            const selector='[data-kind='+kind+']'
            const before=await page.locator(selector).count()
            await page.click('#insert-module')
            await page.waitForFunction(([s,n])=>document.querySelectorAll(s).length===n,[selector,before+1])
            await page.click('#undo')
            assert.equal(await page.locator(selector).count(),before)
        }
        console.log('External library block + subsystem OK')
        modelText='Model {\n  Name "Foreign"\n}\n'
        doc.version++
        editListener({document:doc})
        await page.waitForFunction(()=>document.querySelector('#notice').innerText==='Lecture seule')
        assert.deepEqual(errors,[])
        console.log('Editor: move, wire, disconnect, add, remove, update, reload, simulate, narrow panel and foreign model guard OK')
    } finally {panel.close?.();await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1})
