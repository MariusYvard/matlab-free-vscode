// Compare trusted extracted VSIX workers in alternating pairs. See docs/performances-046.md.
const fs = require('node:fs')
const path = require('node:path')
const os = require('node:os')
const assert = require('node:assert/strict')
const { createHash } = require('node:crypto')
const { execFileSync } = require('node:child_process')
const { session } = require('./worker.cjs')
const { performance } = require('node:perf_hooks')
const v53=process.env.MFV_COMPARE==='053'
const latest=v53||process.env.MFV_COMPARE==='052'
const next=latest||process.env.MFV_COMPARE==='051'
const current=next||process.env.MFV_COMPARE==='050'
const cases = {
    // Cold must remain first for the paired warm-case loop.
    cold:'Démarrage et premier scalaire', scalar:'Scalaire à chaud', script:'Boucle et condition',
    matrix:'Produit 128 × 128', large:'Produit 256 × 256', power:'Puissance matricielle',
    fourier:'FFT fixe', filtering:'Filtrage', singular:'SVD fixe', response:'Réponse indicielle',
    simulation:'Boucle de rétroaction MDL', drift:'Produit variable', sweep:'FFT à une fréquence variable',
    solve:'Système linéaire', vector:'Produits vectoriels', changing:'FFT à deux fréquences variables',
    primefft:'FFT complexe 997', varysvd:'SVD variable', rankpair:'SVD et rang',
    ...(current?{bands:'Produit à trois bandes variables',diffusion:'Diffusion périodique'}:{})
}
const script = key => fs.readFileSync(path.join(__dirname,key+'.m'),'utf8')
const model = fs.readFileSync(path.join(__dirname,'../../examples/feedback.mdl'))
const text = {
    scalar:'answer=1+1;',
    script:'answer=0;\nfor j=1:32\nif j>16\nanswer=answer+j;\nelse\nanswer=answer-j;\nend\nend'
}
const repeat = 31, warmup = 5, rounds = 3, boots = 11
const hash = data => createHash('sha256').update(data).digest('hex')
const fileOf = (root, name) => path.join(root,'extension','out',name)
const workerOf = root => fileOf(root,'worker.js')
const pairOrder = k => k%2 ? [1,0] : [0,1]
const info = root => {
    const {name,version} = JSON.parse(fs.readFileSync(path.join(root,'extension','package.json')))
    assert.equal(name,'matlab-free-vscode')
    const native = fileOf(root,'mfv-worker.exe')
    return {version,worker:hash(fs.readFileSync(workerOf(root))),
        wasm:hash(fs.readFileSync(fileOf(root,'mfv_core.wasm'))),
        native:fs.existsSync(native) ? hash(fs.readFileSync(native)) : null}
}
function stats(raw) {
    const sorted = [...raw].sort((a,b)=>a-b)
    const p = q => {
        const pos = (sorted.length-1)*q
        const base = Math.floor(pos)
        return sorted[base]+(sorted[Math.ceil(pos)]-sorted[base])*(pos-base)
    }
    return {p50:p(.5), p95:p(.95), raw}
}
const binary = {}
function codecs() {
    const {buildSync} = require('../../extension/node_modules/esbuild')
    new Function('module',buildSync({
        entryPoints:[path.join(__dirname,'../../extension/src/Binary.ts')],
        platform:'node',bundle:true,write:false
    }).outputFiles[0].text)(binary)
}
async function memory(root,engine) {
    // Fresh Node host for each observation. The executable's private process
    // is not included in the RSS of Node, so compare only the same backend.
    const start = process.memoryUsage.rss()
    return session(workerOf(root),async call => {
        for(let i=0;i<5;i++)await call('run',script('large'))
        const after = process.memoryUsage.rss()
        assert.equal((await call('runtime')).engine,engine)
        return {start,after}
    })
}
async function value(call) {
    const {real,imag,rows,cols} = binary.exports.decodeMatrix(await call('getMatrix','answer'),'answer')
    return {rows,cols,planes:imag ? [real,imag] : [real]}
}
function verify(key,record,old,current) {
    assert.equal(old.rows,current.rows,key)
    assert.equal(old.cols,current.cols,key)
    assert.equal(old.planes.length,current.planes.length,key)
    for(let i=0;i<old.planes.length;i++){
        const a=old.planes[i],b=current.planes[i]
        assert.ok(a.length>0&&a.length===b.length,key)
        for(let j=0;j<a.length;j++){
            const d=Math.abs(a[j]-b[j])
            if(!Number.isFinite(d)||d>2e-9+2e-7*Math.abs(a[j]))throw Error(key+' #'+j+' '+a[j]+' vs '+b[j])
            if(d>record.maxAbs)record.maxAbs=d
        }
        record.verified+=a.length
    }
    if(['scalar','cold','script'].includes(key)){
        assert.equal(old.rows*old.cols,1)
        assert.equal(old.planes[0][0],key==='script'?256:2)
    }
}
async function compare(roots,engine) {
    const builds=roots.map(info)
    for(const build of builds)assert.equal(!!build.native,engine==='native')
    const samples={}
    const cold=[[],[]],first={maxAbs:0,verified:0}
    for(let k=0;k<boots;k++){
        const outputs=[]
        for(const h of pairOrder(k)){
            const start=performance.now()
            await session(workerOf(roots[h]),async call=>{
                await call('run',text.scalar)
                cold[h].push(performance.now()-start)
                assert.equal((await call('runtime')).engine,engine)
                outputs[h]=await value(call)
            })
        }
        verify('cold',first,...outputs)
    }
    samples.cold={...first,timing:cold.map(stats)}
    for(const key of Object.keys(cases).slice(1)){
        const times=[[],[]], record={maxAbs:0,verified:0}
        const sim=key==='simulation'
        const source=sim ? '' : text[key]??script(key)
        const variable=/\bpass\b/.test(source)
        await session(workerOf(roots[0]),a=>session(workerOf(roots[1]),async b=>{
            const calls=[a,b]
            const models=[]
            if(sim)for(const call of calls)models.push(JSON.stringify([(await call('diagram',model)).systems[0],2,0.01,1]))
            for(let block=0;block<rounds;block++){
                for(let i=0;i<warmup+repeat;i++){
                    const input=variable?'pass='+(i+1)+';\n'+source:source
                    const results=[]
                    for(const h of pairOrder(block+i)){
                        const t=performance.now()
                        const reply=sim ? binary.exports.decodeTraces(await calls[h]('simulateBinary',models[h])) : await calls[h]('run',input)
                        const elapsed=performance.now()-t
                        if(i>=warmup)times[h].push(elapsed)
                        if(sim)results[h]={rows:reply.time.length,cols:reply.traces.length+1,planes:[reply.time,...reply.traces.map(t=>t.values)]}
                    }
                    // Numerical transfers and all comparisons are outside the timed interval.
                    if(sim||i===warmup+repeat-1||variable&&i>=warmup){
                        if(!sim)for(const h of [0,1])results[h]=await value(calls[h])
                        verify(key,record,...results)
                    }
                }
            }
            for(const call of calls)assert.equal((await call('runtime')).engine,engine)
        }))
        const timing=times.map(stats)
        samples[key]={...record,timing}
        console.error(engine,key,timing.map(x=>x.p50.toFixed(4)).join(' → '))
    }
    const rss=roots.map(root=>JSON.parse(execFileSync(process.execPath,[__filename,'--rss',root,engine],{encoding:'utf8'})))
    return {builds,samples,rss}
}

function render(data) {
    return `<!doctype html>
<html lang="fr"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>MATLAB Free · Mesures locales 0.46.0</title>
<style>
*{box-sizing:border-box}body{margin:0;background:#f6f7f5;color:#172e38;font:16px/1.5 system-ui,sans-serif}
header{background:#102e36;color:white;border-top:5px solid #fc853d}main,header>div{max-width:1180px;padding:24px 4%;margin:auto}
h1{font-size:clamp(1.7rem,5vw,3rem);line-height:1.1;margin:.6rem 0;letter-spacing:-.04em}h2{font-size:1.28rem}
header b{color:#ffb57e;font-size:.86rem;letter-spacing:.08em}p{margin:8px 0 16px}.actions{display:flex;flex-wrap:wrap;gap:12px;align-items:end}
select,button{display:block;color:inherit;background:white;font:inherit;border:1px solid #9ab0b1;border-radius:7px;padding:8px 12px}
button{color:white;background:#155a53;cursor:pointer}label{font-weight:550;font-size:.93rem}
.stats{display:grid;grid-template-columns:repeat(auto-fit,minmax(210px,1fr));gap:10px;margin:20px 0}
.stats>div,details,.frame{background:white;border:1px solid #dfe5e2;border-radius:9px;padding:14px}
.stats b{display:block;font-size:1.5rem;line-height:1.3}
.stats span,small{color:#425d60;font-size:.88rem}.frame{padding:0;overflow:auto}
table{width:100%;border-collapse:collapse;white-space:nowrap;font-variant-numeric:tabular-nums;text-align:right;font-size:.91rem}
td,th{padding:10px 12px;border-bottom:1px solid #e6ece9}thead{background:#dcebe6}th:first-child{text-align:left}
tbody th{font-weight:550}tbody tr:hover{background:#f4faf8}td:nth-child(3){font-weight:bold;background:#fff6ee}
.down{color:#00634f}.up{color:#993708}td.bar{min-width:120px;width:20%}i{display:block;height:6px;border-radius:2px;background:#627b85}i+i{background:#d46322;margin-top:3px}
summary{cursor:pointer;font-weight:bold}details{margin-top:16px}a{color:#006052}code{overflow-wrap:anywhere}button:focus-visible,select:focus-visible{outline:3px solid #dc661f}
@media(max-width:540px){.stats{grid-template-columns:1fr 1fr}.stats b{font-size:1.14rem}.stats>div{padding:10px}td,th{padding:7px}body{font-size:15px}}
</style></head>
<body><header><div><b>MATLAB FREE &nbsp; / &nbsp; 0.45.2 → 0.46.0</b><h1>Temps de calcul et de communication</h1>
<p id="machine"></p>Mesures locales sur les moteurs extraits des VSIX. Le chronomètre inclut les échanges avec le worker et exclut le démarrage de VS Code, les vues et le dessin.</div></header>
<main><div class="actions">
<label>Moteur<select id="engine"><option value="wasm">WebAssembly SIMD</option><option value="native">Natif Windows x64</option></select></label>
<label>Mesure<select id="metric"><option value="p50">Médiane</option><option value="p95">95ᵉ percentile</option></select></label>
<label>Ordre<select id="order"><option value="default">Scénarios</option><option value="slow">Hausses en premier</option><option value="fast">Baisses en premier</option></select></label>
<button id="download">Données brutes JSON</button></div>
<div class="stats" id="stats" aria-live="polite"></div>
<p>Une variation négative correspond à une durée plus courte en 0.46.0. Les barres comparent les deux versions sur la même ligne, en gris pour la 0.45.2 et en orange pour la 0.46.0.</p>
<div class="frame" tabindex="0" role="region" aria-label="Résultats détaillés, défilement horizontal possible">
<table><thead><tr><th>Scénario</th><th>0.45.2 · ms</th><th>0.46.0 · ms</th><th>Variation</th><th>Comparaison</th><th>Écart numérique max.</th></tr></thead><tbody id="lines"></tbody></table></div>
<p><small id="rss"></small></p>
<details open><summary>Comment lire ces résultats</summary>
<p>La charge de Windows, la fréquence du processeur, les caches et l’ordonnancement des workers influencent ces mesures. Aucun seuil de significativité n’est appliqué. Un scénario isolé ne démontre ni accélération durable ni régression.</p>
<p>Les deux versions alternent en premier et en second. Au démarrage, 11 workers neufs par version exécutent chacun un premier calcul scalaire. À chaud, les deux sessions d’un scénario restent ouvertes durant trois séries de cinq passages de chauffe et 31 mesures. Les percentiles sont interpolés sur les 93 valeurs conservées. Les calculs fixes peuvent profiter des caches.</p>
<p>La préparation des données dans les scripts est incluse. Le modèle feedback.mdl est chargé avant la mesure. Le décodage de ses traces est inclus. Ce modèle diffère du scénario Simulink du banc Linux. L’analyse de compatibilité et le débogueur sont hors périmètre.</p>
<p>Les résultats sont vérifiés hors chronomètre, pour chaque passage mesuré sur les entrées variables et à la fin de chaque série pour les scripts fixes. Les traces et les scalaires à froid sont tous comparés. La tolérance est de 2 × 10⁻⁹ + 2 × 10⁻⁷ fois la valeur absolue de référence. L’écart maximal porte sur les composantes réelles ou imaginaires. La comparaison entre versions ne valide pas à elle seule la conformité à MATLAB.</p></details>
<p><a href="performances-046.md">Méthode et reproduction</a> · <a href="../test/perf/compare046.cjs">Script de mesure</a></p></main>
<script id="data" type="application/json">${JSON.stringify(data).replaceAll('<','\\u003c')}</script>
<script>
const $=id=>document.getElementById(id)
const data=JSON.parse($('data').textContent)
const n=(x,d=3)=>x.toLocaleString('fr-FR',{minimumFractionDigits:d,maximumFractionDigits:d})
$('machine').textContent=[data.date,data.platform,data.cpu,'Node '+data.node].join(' · ')
const card=(x,t)=>'<div><b>'+x+'</b><span>'+t+'</span></div>'
function draw(){
    const {samples,rss}=data[$('engine').value],metric=$('metric').value
    const rows=Object.entries(samples).map(([id,s])=>{
        const [prev,next]=s.timing.map(t=>t[metric])
        return {id,prev,next,diff:100*(next/prev-1),error:s.maxAbs,checked:s.verified}
    })
    const cold=rows[0],warm=rows.slice(1)
    $('stats').innerHTML=card(n(cold.next,2)+' ms','Démarrage et calcul')+card(n(warm[0].next,4)+' ms','Scalaire à chaud')+
        card(warm.filter(x=>x.diff<0).length+' sur '+warm.length,'Durées plus courtes à chaud')+
        card(n(rows.reduce((acc,x)=>acc+x.checked,0),0),'Composantes contrôlées, répétitions incluses')
    const order=$('order').value
    if(order!=='default')rows.sort((a,b)=>(a.diff-b.diff)*(order==='slow'?-1:1))
    $('lines').innerHTML=rows.map(({id,prev,next,diff,error})=>{
        const bar=x=>'<i style="width:'+100*x/Math.max(prev,next)+'%"></i>'
        return '<tr><th scope="row">'+data.cases[id]+'</th><td>'+n(prev,4)+'</td><td>'+n(next,4)+'</td><td class="'+(diff>0?'up':'down')+'">'+
            (diff>0?'+':'')+n(diff,1)+' %</td><td class="bar">'+bar(prev)+bar(next)+'</td><td>'+(error?error.toExponential(2):'0')+'</td></tr>'
    }).join('')
    $('rss').textContent='Mémoire résidente de Node avant et après cinq produits 256 × 256, un processus neuf par version. '+
        rss.map((r,i)=>(i?'0.46.0':'0.45.2')+' · '+n(r.start/1048576,1)+' → '+n(r.after/1048576,1)+' Mio').join(' / ')+'. Mesure instantanée, hors exécutable Rust natif et hors VS Code.'
}
for(const id of ['engine','metric','order'])$(id).onchange=draw
$('download').onclick=()=>{
    const a=document.createElement('a')
    a.href=URL.createObjectURL(new Blob([JSON.stringify(data,null,2)],{type:'application/json'}))
    a.download='matlab-free-046.json'
    a.click()
    setTimeout(()=>URL.revokeObjectURL(a.href),1000)
}
draw()
</script></body></html>\n`
}
async function main(args){
    if(args[0]==='--rss') {
        console.log(JSON.stringify(await memory(args[1],args[2])))
        return
    }
    const [oldWasm,newWasm,oldNative,newNative,out]=args
    if(!out)throw Error('Usage: node compare046.cjs old-wasm new-wasm old-win new-win report.html')
    const reports=[oldWasm,newWasm,oldNative,newNative].map(info)
    assert.deepEqual(reports.map(x=>x.version),v53?['0.52.0','0.53.0','0.52.0','0.53.0']:latest?['0.51.0','0.52.0','0.51.0','0.52.0']:next?['0.50.0','0.51.0','0.50.0','0.51.0']:current?['0.49.0','0.50.0','0.49.0','0.50.0']:['0.45.2','0.46.0','0.45.2','0.46.0'])
    assert.equal(process.platform+'-'+process.arch,'win32-x64')
    codecs()
    const date=new Intl.DateTimeFormat('fr-FR',{timeZone:'Europe/Paris',dateStyle:'long'}).format(new Date())
    const data={date,platform:process.platform+'-'+process.arch,cpu:os.cpus()[0].model.trim(),
        node:process.version,cases,warmup,repeat,rounds,boots}
    for(const [engine,roots] of [['wasm',[oldWasm,newWasm]],['native',[oldNative,newNative]]]) {
        data[engine]=await compare(roots,engine)
    }
    if(current)fs.writeFileSync(path.join(path.dirname(out),v53?'benchmark-053.json':latest?'benchmark-052.json':next?'benchmark-051.json':'benchmark-050.json'),JSON.stringify(data))
    const report=render(data)
    fs.writeFileSync(out,v53?report.replaceAll('0.45.2','0.52.0').replaceAll('0.46.0','0.53.0').replaceAll('performances-046','performances-053').replaceAll('matlab-free-046','matlab-free-053'):latest?report.replaceAll('0.45.2','0.51.0').replaceAll('0.46.0','0.52.0').replaceAll('performances-046','performances-052').replaceAll('matlab-free-046','matlab-free-052'):next?report.replaceAll('0.45.2','0.50.0').replaceAll('0.46.0','0.51.0').replaceAll('performances-046','performances-051').replaceAll('matlab-free-046','matlab-free-051'):current?report.replaceAll('0.45.2','0.49.0').replaceAll('0.46.0','0.50.0').replaceAll('performances-046','performances-050').replaceAll('matlab-free-046','matlab-free-050'):report)
    for(const engine of ['wasm','native']){
        const {samples,rss}=data[engine]
        const warm=Object.values(samples).slice(1)
        const faster=key=>warm.filter(x=>x.timing[1][key]<x.timing[0][key]).length
        console.log({engine,fasterP50:faster('p50'),fasterP95:faster('p95'),
            verified:Object.values(samples).reduce((n,x)=>n+x.verified,0),
            maxAbs:Math.max(...Object.values(samples).map(x=>x.maxAbs)),rss})
    }
}
main(process.argv.slice(2)).catch(e=>{console.error(e);process.exitCode=1})
