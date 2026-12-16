// Run from the isolated VS Code host. Only read the two trusted extracted viewer bundles.
const vscode=require('vscode')
const assert=require('node:assert/strict')
const fs=require('node:fs')
const path=require('node:path')
const {buildSync}=require('esbuild')
const styles={}
new Function('module',buildSync({entryPoints:[path.resolve(__dirname,'../src/ViewerStyle.ts')],platform:'node',bundle:true,write:false}).outputFiles[0].text)(styles)

// Runs inside VS Code's webview after the packaged renderer receives the message.
function measure(host){
    const frame=()=>new Promise(resolve=>requestAnimationFrame(resolve))
    window.addEventListener('message',async ({data})=>{
        if(data.type!=='figures')return
        try{
            await frame()
            await frame()
            const el=document.querySelector('#plot-region canvas')
            const before=el.toDataURL(),raw=[]
            for(let i=0;i<36;i++){
                const start=performance.now()
                el.dispatchEvent(new KeyboardEvent('keydown',{key:'ArrowRight',bubbles:true,cancelable:true}))
                await frame()
                if(i>=5)raw.push(performance.now()-start)
            }
            await frame()
            if(el.toDataURL()===before)throw Error('Stationary canvas')
            const sorted=raw.slice().sort((a,b)=>a-b)
            host.postMessage({raw,p50:sorted[15],p95:(sorted[28]+sorted[29])/2,
                css:[el.clientWidth,el.clientHeight],buffer:[el.width,el.height],ratio:devicePixelRatio})
        }catch(e){host.postMessage({error:e.message})}
    })
}

module.exports=async function(session,companion,previous){
    const current=path.join(vscode.extensions.getExtension('MariusYvard.matlab-free-vscode').extensionPath,'out')
    const results={version:vscode.version,unit:'ms'}
    for(const [scene,source] of Object.entries({
        space:'x=1:8192; plot3(x,sin(x/10),cos(x/10));',
        surface:'[X,Y]=meshgrid(-3:0.15:3); Z=sin(X).*cos(Y); surf(X,Y,Z);'
    })){
        const {plots:[p]}=await session.evaluate(source)
        const spec=[{...p,x:p.x.length,y:p.y.length,z:p.z.length}]
        const model=Float64Array.from([...p.x,...p.y,...p.z])
        const runs=results[scene]={}
        for(const tag of scene==='space'?['old','current']:['current','old']){
            const panel=companion.createPanel()
            const bundle=fs.readFileSync(path.join(tag==='old'?previous:current,'viewer.js'),'utf8')
            try{
                runs[tag]=await new Promise((resolve,reject)=>{
                    const timer=setTimeout(()=>reject(Error('Rotation '+scene+' '+tag)),90000)
                    panel.webview.onDidReceiveMessage(m=>{
                        if(m.type==='figuresReady'){
                            void panel.webview.postMessage({type:'figures',revision:1,spec,values:model.slice().buffer,file:'rotation.m'})
                        }else{
                            clearTimeout(timer)
                            if(m.error)reject(Error(m.error))
                            else resolve(m)
                        }
                    })
                    panel.webview.html='<!doctype html><meta http-equiv="Content-Security-Policy" content="default-src \'none\'; style-src \'unsafe-inline\'; script-src \'nonce-bench\'"><style>'+
                        styles.exports.viewerStyle+'</style><body><div id="plot-region"></div><script nonce="bench">'+
                        'const bridge=acquireVsCodeApi();(function(acquireVsCodeApi){'+bundle+'\n})(()=>bridge);('+measure.toString()+')(bridge)</script>'
                })
                assert.equal(runs[tag].raw.length,31)
                assert.ok(runs[tag].css.every(x=>x>0))
            }finally{panel.dispose()}
        }
        assert.deepEqual(runs.current.css,runs.old.css)
    }
    console.log('MFV_ROTATION '+JSON.stringify(results))
}
