// Optional: playwright installed separately. Pass a real FIG and SLX for additional smoke tests.
const { chromium } = require('playwright')
const { buildSync } = require('esbuild')
const assert = require('node:assert/strict')
const fs = require('node:fs')
const path = require('node:path')
const packaged = path.resolve(process.env.MFV_TEST_OUT || 'out')
const panels = []
let receive,page
const host={
    workspace:{isTrusted:true,textDocuments:[],fs:{stat:uri=>({...fs.statSync(uri.path),type:1}),readFile:uri=>fs.readFileSync(uri.path)}},
    window:{
        createOutputChannel:()=>({show(){},append(){},dispose(){},appendLine:console.error}),
        createWebviewPanel:()=>{
            const panel={webview:{
                onDidReceiveMessage:callback=>{receive=callback;return {dispose(){}}},
                postMessage:msg=>require('./webview-bridge.cjs')(page,msg)
            },onDidDispose(){},reveal(){},dispose(){}}
            panels.push(panel)
            return panel
        }
    },ViewColumn:{Beside:2},FileType:{File:1},Uri:{joinPath:(uri,...parts)=>({path:path.join(uri.path,...parts)})}
}
const mod={}
const code=buildSync({entryPoints:['src/RustTools.ts'],platform:'node',bundle:true,external:['vscode'],write:false}).outputFiles[0].text
new Function('module','require','__dirname',code)(mod, k=>k==='vscode'?host:require(k),packaged)
const tools = new mod.exports.RustTools()
async function main(){
    let pendingCleanup
    const browser=await chromium.launch(process.env.MFV_CHROMIUM
        ? {executablePath:process.env.MFV_CHROMIUM,headless:true}
        : {channel:'chrome',headless:true})
    try{
        page=await browser.newPage({viewport:{width:1180,height:940}})
        const errors=[]
        page.on('pageerror',e=>errors.push(String(e)))
        page.on('console',e=>{if(e.type()==='error')errors.push(e.text())})
        await page.emulateMedia({reducedMotion:'reduce'})
        await page.exposeFunction('requestSimulation',msg=>receive(msg))
        const display=async panel=>{
            assert.ok(panel.webview.html.includes('nonce-'))
            // Each VS Code webview is a new document with its own CSP nonce.
            await page.goto('about:blank')
            await page.evaluate(()=>{
                window.acquireVsCodeApi=()=>({postMessage:msg=>window.requestSimulation(msg)})
            })
            await page.setContent(panel.webview.html)
            if(panel.webview.html.includes('id="plot-region"')){
                const initialBody=panel.webview.html.split('<script nonce=')[0]
                assert.ok(!initialBody.includes('<section class="plot'))
                assert.ok(!initialBody.includes('data-spectrum=')&&!initialBody.includes('data-plot='))
                await page.locator('#plot-region .plot').first().waitFor({timeout:10000})
                assert.equal(await page.locator('canvas[data-plot*="{"]').count(),0)
                assert.equal(await page.locator('svg[data-spectrum*="{"]').count(),0)
            }
            assert.deepEqual(errors,[])
        }
        await tools.run(fs.readFileSync('../examples/figures.m','utf8'),{path:'figures.m'})
        await display(panels[0])
        assert.equal(await page.locator('canvas').count(),4)
        const surface=page.locator('canvas').nth(2)
        const pixels=()=>surface.evaluate(el=>el.toDataURL())
        const initial=await pixels()
        const tools3=page.locator('.plot').nth(2)
        for(const view of ['xy','xz','yz','iso']){
            const btn=tools3.locator('[data-view='+view+']')
            await btn.click()
            await page.waitForFunction(v=>document.querySelectorAll('.plot')[2].querySelector('[data-view='+v+']').getAttribute('aria-pressed')==='true',view)
            assert.equal((await pixels())===initial,view==='iso')
        }
        for(const name of ['mesh','axes']){
            const btn=tools3.locator('[data-action='+name+']')
            await btn.click()
            await page.waitForFunction(()=>new Promise(r=>requestAnimationFrame(()=>r(true))))
            assert.notEqual(await pixels(),initial)
            await btn.click()
            await page.waitForFunction(()=>new Promise(r=>requestAnimationFrame(()=>r(true))))
        }
        await page.mouse.move(1,1)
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
        await tools3.locator('[data-action=remember]').click()
        await surface.press('0')
        await frame()
        await tools3.locator('[data-action=restore]').click()
        await frame()
        assert.equal(await pixels(),rotated)
        await surface.press(']')
        await surface.press('Enter')
        const note=tools3.locator('.point-readout')
        const pinned=await note.innerText()
        await tools3.locator('[data-action=orientation]').click()
        const az=tools3.locator('.camera-settings input').first()
        await az.press('Home')
        await az.press('ArrowRight')
        await frame()
        assert.deepEqual(errors,[])
        assert.match(await az.getAttribute('aria-valuetext'),/-179 degrés/)
        const [points]=await Promise.all([page.waitForEvent('download'),tools3.locator('[data-action=exportData]').click()])
        assert.match(fs.readFileSync(await points.path(),'utf8'),/Azimut.*Élévation.*\r\n.*,-179,/)
        await tools3.locator('[data-action=orientation]').click()
        assert.match(pinned,/A.*X.*Y.*Z/)
        await surface.press(']')
        assert.match(await tools3.locator('.probe').innerText(),/ΔZ/)
        await surface.press('ArrowDown')
        await frame()
        assert.equal(await note.innerText(),pinned)
        await surface.press('Escape')
        assert.ok(await note.isHidden())
        await tools3.locator('[data-action=restore]').click()
        await frame()
        await page.mouse.move(rect.x+120,rect.y+100)
        await surface.focus()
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
        await surface.press('0')
        await page.mouse.move(1,1)
        await page.evaluate(()=>document.activeElement.blur())
        await frame()
        if(process.env.MFV_PREVIEW){
            fs.writeFileSync(process.env.MFV_PREVIEW.replace('.png','.html'),panels[0].webview.html)
            await page.screenshot({path:process.env.MFV_PREVIEW,fullPage:true})
        }
        const shot=async(name,fullPage=false)=>{
            if(process.env.MFV_PREVIEW)await page.screenshot({path:process.env.MFV_PREVIEW.replace('figures.png',name+'.png'),fullPage})
        }
        const action=name=>page.locator('[data-action="'+name+'"]')
        const theme=async dark=>{
            await page.evaluate(dark=>document.body.className=dark?'vscode-dark':'vscode-light',dark)
            await frame()
        }
        await theme(true)
        assert.ok(await pixels()!==initial,'theme redraw')
        await shot('sombre')
        await theme(false)
        await action('link').click()
        await action('in').nth(1).click()
        await frame()
        assert.deepEqual(await page.locator('output').allTextContents(),Array(4).fill('118 %'))
        const first=page.locator('canvas').first()
        const before=await first.evaluate(el=>el.toDataURL())
        await surface.press('ArrowUp')
        await frame()
        assert.ok(await first.evaluate(el=>el.toDataURL())!==before,'linked rotation')
        await action('reset').nth(1).click()
        await frame()
        assert.deepEqual(await page.locator('output').allTextContents(),Array(4).fill('100 %'))
        await action('link').click()
        await action('expand').nth(2).click()
        await frame()
        assert.equal(await page.locator('.plot:visible').count(),1)
        const large=await surface.boundingBox()
        assert.ok(large.width>rect.width*1.5)
        await page.mouse.move(large.x+(large.width-66)/2,large.y+large.height/2)
        const probe=page.locator('.probe:visible')
        await probe.waitFor({timeout:2000})
        assert.match(await probe.innerText(),/X\s+0\s+Y\s+0\s+Z\s+0/)
        await shot('surface')
        await action('help').click()
        assert.ok(await page.locator('#help').isVisible())
        await page.keyboard.press('Escape')
        assert.ok(await page.locator('#help').isHidden())
        await page.keyboard.press('Escape')
        await frame()
        assert.equal(await page.locator('.plot:visible').count(),4)
        await action('column').click()
        await frame()
        assert.equal((await first.boundingBox()).x,(await page.locator('canvas').nth(1).boundingBox()).x)
        await action('grid').click()
        await page.setViewportSize({width:375,height:800})
        await page.mouse.move(1,1)
        await frame()
        assert.ok(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth))
        assert.ok((await first.boundingBox()).y<(await page.locator('canvas').nth(1).boundingBox()).y)
        await shot('etroit',true)
        const narrow=await first.boundingBox()
        await page.mouse.move(narrow.x+70,narrow.y+70)
        await page.mouse.wheel(0,90)
        await page.waitForFunction(()=>window.scrollY>0,undefined,{timeout:2000})
        assert.equal(await page.locator('output').first().textContent(),'100 %')
        await page.setViewportSize({width:1180,height:940})
        const shell=panels[0].webview.html
        await tools.run(fs.readFileSync('../examples/charts.m','utf8'),{path:'charts.m'})
        await page.locator('.plane svg').first().waitFor()
        assert.equal(panels.length,1)
        assert.equal(panels[0].webview.html,shell)
        assert.equal(await page.locator('canvas').count(),0)
        assert.equal(await page.locator('.plane svg').count(),6)
        await shot('courbes')
        const curve=page.locator('.plane svg[data-spectrum]').first()
        await curve.press('ArrowRight')
        await curve.press('Enter')
        await curve.press('ArrowRight')
        assert.deepEqual(errors,[])
        assert.match(await page.locator('.probe:visible').first().innerText(),/ΔX.*ΔY/)
        assert.equal(await page.locator('.datum:visible').count(),1)
        await shot('mesure')
        await action('follow').click()
        await curve.press('ArrowRight')
        assert.equal(await page.locator('.probe:visible').count(),3)
        await shot('synchro')
        await action('linkAxes').click()
        await curve.press('+')
        assert.ok(await page.locator('svg.cropped').count()>=2)
        await curve.press('0')
        assert.equal(await page.locator('svg.cropped').count(),0)
        await action('linkAxes').click()
        await action('units').first().click()
        await page.locator('div.units input').nth(0).fill('ms')
        await page.locator('div.units input').nth(1).fill('mV')
        await curve.press('ArrowRight')
        assert.equal(await page.locator('.probe:visible').count(),1)
        assert.match(await page.locator('.probe:visible').innerText(),/X ms.*Y mV/)
        await action('follow').click()
        await action('units').first().click()
        await curve.press('Escape')
        assert.equal(await page.locator('.datum:visible').count(),0)
        await curve.press('+')
        const box=()=>curve.evaluate(x=>[x.viewBox.baseVal.width,x.viewBox.baseVal.x])
        assert.ok((await box())[0]<670)
        const left=(await box())[1]
        await curve.press('Shift+ArrowRight')
        assert.ok((await box())[1]>left)
        await curve.press('0')
        assert.deepEqual(await box(),[670,80])
        await action('expand').first().click()
        assert.equal(await page.locator('.plane:visible').count(),1)
        await action('shrink').first().click()
        assert.equal(await page.locator('.plane:visible').count(),6)
        for(const name of ['compare060','sampled','frequency','mimo','calibration','raide','filtre','contraintes','spectre','vecteurs']){
            await tools.run(fs.readFileSync('../examples/'+name+'.m','utf8'),{path:'../examples/'+name+'.m',scheme:'file'})
            await display(panels[0])
            assert.equal(await page.locator('.plane svg').count(),({compare060:3,frequency:3,sampled:2,mimo:4,calibration:1,raide:2,filtre:2,contraintes:1,spectre:1,vecteurs:1})[name])
            if(name==='calibration')assert.equal(await page.locator('path.interval').count(),13)
            if(name==='mimo')assert.match(await page.locator('.plot h2').nth(1).innerText(),/u1 → y2/)
            if(process.env.MFV_PREVIEW)fs.writeFileSync(process.env.MFV_PREVIEW.replace('figures.png',name+'.html'),panels[0].webview.html)
            if(name==='vecteurs'){
                assert.equal(await page.locator('path.vector').count(),34)
                await page.locator('svg[data-spectrum]').press('ArrowRight')
                assert.match(await page.locator('.probe:visible').innerText(),/u\s+.*v\s+/)
            }
            if(name==='filtre'){
                const gain=page.locator('svg[data-spectrum]').first()
                await gain.press('ArrowRight')
                assert.match(await page.locator('.probe:visible').innerText(),/1.953/)
                await gain.press('Escape')
            }
            if(name==='frequency'){
                const nyquist=page.locator('svg[data-spectrum]').last()
                await nyquist.press('ArrowRight')
                assert.match(await page.locator('.probe:visible').innerText(),/rad\/s/)
                await nyquist.press('Escape')
                await page.evaluate(()=>{document.activeElement.blur();window.scrollTo(0,0)})
                await frame()
            }
            await shot(name,true)
        }
        for(const file of ['../test/diagram.mdl','../examples/feedback.mdl','../examples/nested.mdl','../examples/assembly.mdl','../examples/thermique.mdl','../examples/ressort.mdl','../examples/Amplifier.m','../examples/atelier.mdl','../examples/raide.mdl',...process.argv.slice(2)]){
            let clean
            const panel={
                onDidDispose:cb=>{pendingCleanup=cb;clean=()=>{pendingCleanup=undefined;cb()}},
                webview:{
                    onDidReceiveMessage:callback=>{receive=callback;return {dispose(){}}},
                    postMessage:msg=>require('./webview-bridge.cjs')(page,msg)
                }
            }
            await tools.resolveCustomEditor({uri:{path:file,scheme:"file",fsPath:path.resolve(file)}},panel)
            await display(panel)
            if(file.endsWith('atelier.mdl')){
                // Exercise collision handling independently of previous examples.
                await tools.engine.call('run','mesures=123;')
                await tools.run(fs.readFileSync('../examples/atelier.m','utf8'),{path:'atelier.m'})
                await page.click('#pull-params')
                await page.waitForFunction(()=>document.querySelector('[name="K"]').value==='4')
                assert.equal(await page.inputValue('[name="Signal:drive"]'),'0:0 1:1 2:0')
                await page.fill('#duration','2')
                await page.click('#simulate')
                await page.click('#store-traces')
                await page.waitForFunction(()=>document.querySelector('#status').textContent.includes('existe déjà'))
                assert.equal((await tools.engine.call('run','disp(mesures)')).text.trim(),'123')
                await tools.engine.call('run','clear mesures')
                await page.click('#store-traces')
                await page.waitForFunction(()=>document.querySelector('#status').textContent.includes('importées'))
                assert.equal((await tools.engine.call('run','disp(mesures(101,3))')).text.trim(),'4')
                await shot('atelier',true)
                clean()
                console.log(file,'workspace parameters and traces OK')
                continue
            }
            if(/\.(mlapp|m)$/i.test(file)){
                const original=panel.webview.html
                await page.fill('[data-control=Input]','4')
                await page.click('[data-action-app=Calculate]')
                for(let i=0;i<100&&panel.webview.html===original;i++)await page.waitForTimeout(50)
                await display(panel)
                assert.equal(await page.inputValue('[data-control=Result]'),'12')
                assert.equal(await page.locator('.plane svg').count(),1)
                await shot('amplifier',true)
                clean()
                console.log(file,'App Designer action, numeric result and interactive plot OK')
            }else if(/\.mat$/i.test(file)){
                const first=page.locator('#mat-browser article h2').first()
                const key=(await first.innerText()).split(' ')[0]
                await page.fill('#mat-search','__introuvable__')
                assert.equal(await page.locator('article:visible').count(),0)
                await page.fill('#mat-search',key)
                assert.ok(await first.isVisible())
                await page.selectOption('#mat-mode','metadata')
                assert.equal(await page.locator('article[data-mode^="loaded"]:visible').count(),0)
                await page.selectOption('#mat-mode','')
                await page.fill('#mat-search','')
                await shot('variables',true)
            }else if(/\.fig$/i.test(file)){
                const count=await page.locator('svg[role=img],canvas').count()
                assert.ok(count>0)
                console.log(path.basename(file), count,'plots')
            }else{
                const graph=page.locator('.diagram').first()
                const start=await graph.getAttribute('transform')
                await page.locator('[data-action="in"]').first().click()
                await frame()
                assert.notEqual(await graph.getAttribute('transform'),start)
                console.log(path.basename(file),await page.locator('.system p').first().textContent())
                await action('reset').first().click()
                if(path.basename(file)==='raide.mdl'){
                    await page.selectOption('#solver','stiff')
                    await page.fill('#duration','2')
                    await page.fill('#step','0.001')
                    await page.click('#simulate')
                    await page.locator('#scope').waitFor({timeout:10000})
                    assert.equal(await page.locator('#signals button').count(),2)
                    assert.match(await page.locator('#status').innerText(),/2001 échantillons/)
                }else if(['thermique.mdl','ressort.mdl'].includes(path.basename(file))){
                    await page.selectOption('#solver','adaptive')
                    await page.click('#simulate')
                    await page.locator('#scope').waitFor({timeout:10000})
                    assert.match(await page.locator('#status').innerText(),/Euler implicite adaptatif/)
                    assert.match(await page.locator('#samples').innerText(),file.endsWith('ressort.mdl')?/m\/s/:/\(K\)/)
                    await shot(path.basename(file,'.mdl'),true)
                }else if(file==='../examples/feedback.mdl'){
                    await page.locator('#simulate').click()
                    await page.locator('#scope').waitFor({timeout:5000})
                    assert.equal(await page.locator('#signals button').count(),3)
                    assert.match(await page.locator('#status').innerText(),/501 échantillons/)
                    const counts=(await page.locator('#step-counts').innerText()).match(/(\d+) pas actifs · (\d+) au repos/)
                    assert.ok(counts)
                    assert.equal(+counts[1]+ +counts[2],500)
                    await page.mouse.move(2,2)
                    await frame()
                    await shot('simulation',true)
                    const wave=page.locator('#wave'),bounds=await wave.boundingBox()
                    await page.mouse.move(bounds.x+66+(bounds.width-100)*.3,bounds.y+70)
                    await page.mouse.down()
                    await page.mouse.up()
                    assert.match(await page.locator('#samples').innerText(),/0.86466/)
                    await wave.press('ArrowRight')
                    assert.match(await page.locator('#time').innerText(),/1.51/)
                    await page.locator('#signals button').last().click()
                    assert.equal(await page.locator('#samples span').count(),2)
                    await page.mouse.move(bounds.x+100,bounds.y+70)
                    await page.mouse.down()
                    await page.mouse.move(bounds.x+320,bounds.y+70)
                    await page.mouse.up()
                    assert.notEqual(await page.locator('#range').innerText(),'0 – 5 s')
                    await page.locator('#fit').click()
                    assert.equal(await page.locator('#range').innerText(),'0 – 5 s')
                    await page.fill('#step','0')
                    await page.locator('#simulate').click()
                    assert.ok(await page.locator('#scope').isHidden())
                    assert.match(await page.locator('#status').innerText(),/positif/)
                }else if(file==='../examples/nested.mdl'||file==='../examples/assembly.mdl'){
                    await page.locator('#simulate').click()
                    await page.locator('#scope').waitFor({timeout:5000})
                    assert.match(await page.locator('#status').innerText(),/échantillonnage/)
                    await shot(path.basename(file,'.mdl'),true)
                    await page.locator('.system:visible [data-target]').first().click()
                    assert.equal(await page.locator('#systems').inputValue(),'1')
                    await page.locator('.system:visible [data-target]').first().click()
                    assert.equal(await page.locator('#systems').inputValue(),'2')
                }else if(['AWU_clamping.slx','AWU_back_calculation.slx','PID_Controller.slx','ControlStudy_model.slx'].includes(path.basename(file))){
                    const awu=path.basename(file).startsWith('AWU'),pi=path.basename(file)==='PID_Controller.slx'
                    const values=awu?{'Signal:Signal Editor':'0:0 1:0 1:1 2:1 2:-1',TimeStep:0.01,lower_limit:-1,upper_limit:1}:
                        pi?{'In:ref':1,'In:meas[1]':0,'In:meas[2]':0.3,'In:meas[3]':0,TimeStep:0.0001,P_gain_init:0.4,I_gain_init:0.5,ctrl_start_time:0.5,deadzone_comp_flag:0,deadzone_comp_val:0}:
                        {SimEndTime:0.8,TimeStep:0.01,P_gain_model:1,I_gain_model:0.1,D_gain_model:0,FB_off:0,Sens_off:0,Limits:1,Sens_delay:3,Off_dist:0,System_noise:0,Sensor_noise:0}
                    await page.fill('#duration',awu?'5':'1')
                    if(pi)await page.fill('#step','0.0001')
                    for(const [name,v] of Object.entries(values)){
                        await page.fill('.bindings:visible input[name="'+name+'"]',String(v))
                    }
                    await page.click('#simulate')
                    await page.waitForSelector('#scope:visible',{timeout:5000})
                    assert.equal(await page.locator('#signals button').count(),awu?7:pi?1:12)
                    assert.ok((await page.locator('#status').innerText()).includes((awu?501:pi?10001:81)+' échantillons'))
                    if(path.basename(file)==='AWU_clamping.slx')await shot('clamping',true)
                }else if(['BLDC_back_EMF.slx','DSD_control_system.slx'].includes(path.basename(file))){
                    const motor=path.basename(file)==='BLDC_back_EMF.slx'
                    if(!motor)await page.fill('input[name="ts"]','0.01')
                    await page.locator('#simulate').click()
                    await page.locator('#scope').waitFor({timeout:5000})
                    assert.equal(await page.locator('#signals button').count(),motor?1:6)
                    if(motor){
                        const block=page.locator('[data-component="BLDC"]')
                        await block.focus()
                        assert.equal(await page.locator('.component-info').innerText(),'BLDC')
                        await page.locator('[data-component*="Angular"]').first().hover()
                        assert.match(await page.locator('.component-info').innerText(),/Angular/)
                        await page.evaluate(()=>document.activeElement.blur())
                    }
                    await shot(motor?'motor':'controller',true)
                }else if(path.basename(file)==='RLC.slx'){
                    await page.locator('#simulate').click()
                    assert.match(await page.locator('#status').innerText(),/numérique requise/)
                    // Supplied test values give the RC network a 0.5 s time constant.
                    for(const [name,value] of Object.entries({R:2,C:.25,V0:0,VF:1,stepTime:.5})){
                        await page.fill('input[name="'+name+'"]',String(value))
                    }
                    await page.locator('#simulate').click()
                    await page.locator('#scope').waitFor({timeout:5000})
                    assert.equal(await page.locator('#signals button').count(),6)
                    assert.match(await page.locator('#samples').innerText(),/0.99988/)
                    await shot('circuit',true)
                }else if(path.basename(file)==='RLC_ssc.slx'){
                    for(const [name,value] of Object.entries({R:2,C:.25,V0:0,VF:1,stepTime:.5})){
                        await page.fill('input[name="'+name+'"]',String(value))
                    }
                    await page.locator('#simulate').click()
                    await page.locator('#scope').waitFor({timeout:5000})
                    assert.match(await page.locator('#status').innerText(),/Euler implicite/)
                    assert.equal(await page.locator('#signals button').count(),6)
                    await shot('electrical',true)
                }
                clean()
            }
        }
        assert.deepEqual(errors,[])
        console.log('3D pointer, zoom, pan, reset, keyboard, linked views, probe, gallery, theme, narrow panel, 2D model zoom and interactive scope OK')
    } finally {pendingCleanup?.();await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1}).finally(()=>tools.dispose())
