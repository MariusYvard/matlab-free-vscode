// Run in extension with MFV_TEST_OUT set to the absolute path of a trusted extracted out directory.

const { buildSync } = require(require.resolve('esbuild',{paths:[process.cwd()]}))
const assert = require('node:assert/strict')
const fs = require('node:fs')
const path = require('node:path')
const packaged = path.resolve(process.env.MFV_TEST_OUT || 'out')
const panels = []
let receive,packet
const host={
    workspace:{isTrusted:true,textDocuments:[],fs:{stat:uri=>({...fs.statSync(uri.path),type:1}),readFile:uri=>fs.readFileSync(uri.path)}},
    window:{
        createOutputChannel:()=>({show(){},append(){},dispose(){},appendLine:console.error}),
        createWebviewPanel:()=>{
            const panel={webview:{
                onDidReceiveMessage:callback=>{receive=callback;return {dispose(){}}},
                postMessage:async msg=>{packet=msg;return true}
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

const dir=process.argv[2]
const extended=['066','067'].includes(process.argv[3])
const suffix=process.argv[3]==='067'?'-067.html':'-066.html'
const list=[
 ['coupes065.m','coupes','Coupes XYZ','Les sondes et caméras sont liées. Déplacez le curseur de coupe ou cliquez sur un profil. Dans la vue 3D, pressez H pour le maximum et B pour le minimum.'],
 ['figures.m','vues-3d','Surfaces 3D','Réglez la vue en degrés avec Angles. Sélectionnez un sommet et activez Repère pour comparer deux positions.'],
 ['compare061.m','mesures','Mesures 2D','Liez les axes Y pour comparer les tensions en volts. Activez les axes X pour aligner aussi le courant. Entrée fixe un échantillon de référence.'],
 ['feedback.mdl','oscilloscope','Oscilloscope','Deux calculs préenregistrés de feedback.mdl sur 5 s, au pas de 0,1 s. Activez Voies séparées et Écart seul. Pic |Δ| place le curseur au maximum visible.']
]
async function main(){
 for(const [name,slug,title,hint] of list){
  const file='../examples/'+name
  const model=name.endsWith('.mdl')
  let panel,dispose,second
  packet=null
  if(model){
    panel={webview:{onDidReceiveMessage:callback=>{receive=callback;return {dispose(){}}},postMessage:async msg=>{packet=msg;return true}},onDidDispose:cb=>dispose=cb}
    await tools.resolveCustomEditor({uri:{path:file,scheme:'file',fsPath:path.resolve(file)}},panel)
    await receive({type:'simulate',index:0,values:[],duration:5,step:0.1,input:1,solver:'fixed'})
    assert.ok(packet?.frame instanceof ArrayBuffer,packet?.error)
    const reference=packet
    await receive({type:'simulate',index:0,values:[],duration:5,step:0.1,input:1,solver:'stiff'})
    assert.ok(packet?.frame instanceof ArrayBuffer,packet?.error)
    second=Buffer.from(packet.frame).toString('base64')
    packet=reference
  }else{
    await tools.run(fs.readFileSync(file,'utf8'),{path:name})
    panel=panels[0]
    await receive({type:'figuresReady'})
  }
  assert.ok(packet&&!packet.error,packet?.error)
  const key=model?'frame':'values'
  const { [key]:data,...meta}=packet
  assert.ok(data instanceof ArrayBuffer)
  const b64=Buffer.from(data).toString('base64')
  const nav='<nav class="demo" aria-label="Démonstrations"><b>MATLAB Free · 0.65.0</b>'+list.map(([n,s,t])=>'<a '+(slug===s?'aria-current="page" ':'')+'href="'+s+'-065.html">'+t+'</a>').join('')+'</nav><p class="demo-note">'+hint+'</p>'
  const style='<style>body{margin:0 auto!important;width:100%;max-width:1450px!important;box-sizing:border-box;font-family:system-ui,sans-serif}.demo{display:flex;align-items:center;gap:6px;flex-wrap:wrap;background:#112d43;padding:12px 18px;font:14px system-ui;color:#fff}.demo b{margin-right:auto}.demo a{color:white;text-decoration:none;padding:6px 12px;border-radius:4px}.demo a:hover,.demo a[aria-current]{background:#006cb5}.demo-note{background:#e8f4fd;color:#0c385d;margin:0;padding:12px 18px;font:14px/1.5 system-ui}.sim-controls,.bindings,#dismiss,#status{display:none!important}.models{max-width:1200px;margin:auto}</style>'
  const pre='window.acquireVsCodeApi=()=>({postMessage:m=>{}});'
  const after=';window.postMessage({...'+JSON.stringify(meta).replace(/</g,'\\u003c')+','+key+':Uint8Array.from(atob("'+b64+'"),c=>c.charCodeAt(0)).buffer},"*");'+(model?'setTimeout(()=>{document.querySelector("#stats").click();document.querySelector("#night").click()},70)':'')
  const run=model?';window.addEventListener("message",function init(e){if(e.data?.type!=="result")return;window.removeEventListener("message",init);document.querySelector("#keep-run").click();window.postMessage({...e.data,frame:Uint8Array.from(atob("'+second+'"),c=>c.charCodeAt(0)).buffer},"*");const b=document.querySelector("#keep-run");b.addEventListener("click",()=>{b.disabled=true;b.textContent="Recharger la page pour comparer"})});':slug==='mesures'?';window.addEventListener("message",e=>{if(e.data?.type==="figures")document.querySelector("[data-action=follow]")?.click()});':''
  const inspect=slug==='coupes'?';window.addEventListener("message",e=>{if(e.data?.type==="figures"){document.querySelector("[data-action=link]").click();document.querySelector("[data-action=inspect]").click();document.querySelectorAll("[data-action=section]").forEach(b=>b.click())}});':''
  let html=panel.webview.html.replace('</head>','<meta name="viewport" content="width=device-width, initial-scale=1"><title>'+title+' · MATLAB Free</title>'+style+'</head>').replace(/<body[^>]*>/,m=>m+nav).replace(/<script nonce="[^"]*">/,m=>m+pre).replace('</script></body>',()=>run+inspect+after+'</script></body>')
  if(extended){
    html=html.replaceAll('-065.html',suffix).replace('MATLAB Free · 0.65.0','MATLAB Free · '+require('../package.json').version)
    if(slug==='coupes'){
      const map=`;window.addEventListener('message',e=>{
        if(e.data?.type!=='figures')return
        document.querySelector('[data-action=difference]').click()
        const box=document.querySelector('.delta-controls input')
        box.value='0.1';box.dispatchEvent(new Event('input'))
        document.querySelector('.delta-controls button:nth-of-type(3)').click()
      });`
      html=html.replace(hint,'Carte B − A et coupes liées. Parcourez la carte avec les flèches. H rejoint la bosse de 0,4. Permutez les surfaces pour inverser le signe ou changez la tolérance.').replace('</script></body>',()=>map+'</script></body>')
    }
    if(model){
      const inspect=`;document.querySelector('.trace-panel').open=true;document.querySelector('#interval-toggle').click();`
      html=html.replace(hint,'Deux essais de feedback.mdl sur 5 s, au pas de 0,1 s. Le bilan interpole les points entre les curseurs. Sous le Scope, suivez le signal dans la boucle de rétroaction.').replace('</script></body>',()=>inspect+'</script></body>')
    }
  }
  assert.ok(html.includes(pre)&&html.includes(b64)&&!html.includes(process.cwd()))
  fs.writeFileSync(path.join(dir,slug+(extended?suffix:'-065.html')),html)
  console.log(slug,html.length,(await tools.runtime()).engine)
  dispose?.()
 }
}
main().catch(e=>{console.error(e);process.exitCode=1}).finally(()=>tools.dispose())
