// From extension/: node test/surfaces065.cjs destination oldWasmOut oldNativeOut newWasmOut newNativeOut
const {chromium}=require('playwright')
const {buildSync}=require('esbuild')
const assert=require('node:assert/strict')
const fs=require('node:fs'),path=require('node:path'),os=require('node:os')
const {execFileSync}=require('node:child_process')
const sha=b=>require('node:crypto').createHash('sha256').update(b).digest('hex')
const [dest,...folders]=process.argv.slice(2).map(p=>path.resolve(p))
const read=p=>fs.readFileSync(p,'utf8')
function compile(contents,dir){
    const code=buildSync({stdin:{resolveDir:process.cwd(),contents,loader:'ts'},bundle:true,platform:'node',write:false}).outputFiles[0].text
    const mod={}
    new Function('module','require','__dirname',code)(mod,require,dir)
    return mod.exports
}
const style=[execFileSync('git',['show','4be9236:extension/src/ViewerStyle.ts'],{encoding:'utf8'}),read('src/ViewerStyle.ts')].map(src=>compile(src).viewerStyle)
const src='[X,Y]=meshgrid(-3:0.15:3); Z=sin(X).*cos(Y); surf(X,Y,Z);'
async function input(dir,expected){
    const {RustSession}=compile("export {RustSession} from './src/RustSession'",dir)
    RustSession.preferWasm=()=>expected==='wasm'
    const session=new RustSession()
    try{
        const packets=[]
        for(const code of [src,read('../examples/coupes065.m')]){
            const {plots}=await session.call('run',code)
            assert.equal(plots.length,packets.length+1)
            assert.equal(plots[0].z.length,1681)
            const values=Float64Array.from(plots.flatMap(p=>[...p.x,...p.y,...p.z]))
            const spec=plots.map(p=>({...p,x:p.x.length,y:p.y.length,z:p.z.length}))
            packets.push({spec,values:Buffer.from(values.buffer).toString('base64')})
        }
        const {engine}=await session.runtime()
        assert.equal(engine,expected)
        return packets
    }finally{session.dispose()}
}
async function bench({packet,paired}){
    let revision=0
    const original=Uint8Array.from(atob(packet.values),c=>c.charCodeAt(0)).buffer
    const raf=()=>new Promise(r=>requestAnimationFrame(r))
    const emit=(values=original)=>window.dispatchEvent(new MessageEvent('message',{data:{spec:packet.spec,values,revision:++revision,type:'figures'}}))
    const samples={}
    async function time(name,fn,n){
        const values=samples[name]=[]
        for(let i=0;i<n;i++){
            await raf()
            const t=performance.now()
            fn(i)
            const sync=performance.now()-t
            await raf()
            const frame=performance.now()-t
            await raf()
            values.push({sync,frame,twoFrames:performance.now()-t})
        }
    }
    const canvases=()=>[...document.querySelectorAll('#plot-region canvas')]
    const rotate=()=>canvases()[0].dispatchEvent(new KeyboardEvent('keydown',{key:'ArrowRight',bubbles:true,cancelable:true}))
    await time('initial',()=>emit(),1)
    if(canvases().length!==(paired?2:1))throw Error('Missing canvas')
    await time('repeat',()=>emit(),36)
    const variants=[original.slice(0),original.slice(0)]
    variants.forEach((v,i)=>new Float64Array(v)[2*1681+840]=i?.15:-.15)
    await time('changed',i=>emit(variants[i%2]),36)
    // The first candidate invalidated the scene on hover. Keep that test unchanged.
    await time('create',()=>{canvases()[0].dispatchEvent(new PointerEvent('pointermove',{bubbles:true}));emit()},36)
    if(paired)document.querySelector('[data-action=link]').click()
    await raf();await raf()
    const before=canvases().map(c=>c.toDataURL())
    await time('firstGesture',rotate,1)
    if(canvases().some((c,i)=>c.toDataURL()===before[i]))throw Error('Stationary canvas')
    await time('rotation',rotate,36)
    if(new Set([...document.querySelectorAll('.angles')].map(el=>el.textContent)).size!==1)throw Error('Cameras diverged')
    // A changed interior X coordinate forces full reconstruction in both versions.
    variants.forEach((v,i)=>{const a=new Float64Array(v);a.set(new Float64Array(original));a[840]=i?.01:-.01})
    await time('newGrid',i=>emit(variants[i%2]),36)
    return samples
}
async function main(){
    const report={unit:'ms',cpu:os.cpus()[0].model,node:process.version,runs:[]}
    let browser

    try{
        const data=[]
        for(const [j,dir] of folders.entries()){
            const engine=j%2?'native':'wasm'
            const html='<!doctype html><meta charset="utf-8"><style>'+style[j>>1]+'</style><body><div id="plot-region"></div><script>window.acquireVsCodeApi=()=>({postMessage(){}});'+read(path.join(dir,'viewer.js'))+'</script>'
            const packets=await input(dir,engine)
            const hashes={viewer:sha(read(path.join(dir,'viewer.js'))),css:sha(style[j>>1]),worker:sha(fs.readFileSync(path.join(dir,'worker.js'))),engine:sha(fs.readFileSync(path.join(dir,j%2?'mfv-worker.exe':'mfv_core.wasm'))),data:sha(JSON.stringify(packets))}
            if(j>=2)assert.equal(hashes.data,data[j-2].hashes.data)
            data.push({engine,html,packets,hashes})
        }
        console.log("Inputs OK");if(process.env.MFV_REPS==="0")return;browser=await chromium.launch({executablePath:process.env.MFV_CHROMIUM,headless:true});report.browser=browser.version();for(let i=0;i<Number(process.env.MFV_REPS||3);i++)for(const j of i%2?[3,1,2,0]:[0,2,1,3]){
            const {engine,html,packets,hashes}=data[j]
            const result={pass:i+1,engine,version:j>=2?'candidate':'064',hashes,freeBytes:os.freemem(),time:new Date().toISOString()}
            result.cpuStart=os.cpus().map(c=>c.times);console.log(result.time,result.pass,result.engine,result.version)
            for(const paired of [false,true]){
                const errors=[]
                const page=await browser.newPage({offline:true,viewport:{width:1300,height:820},reducedMotion:'reduce'})
                page.on('pageerror',e=>errors.push(String(e)))
                await page.setContent(html)
                result[paired?'pair':'single']=await page.evaluate(bench,{packet:packets[+paired],paired})
                assert.deepEqual(errors,[])
                await page.close()
            }
            result.cpuEnd=os.cpus().map(c=>c.times);report.runs.push(result)
            fs.writeFileSync(path.join(dest,'surfaces065.json'),JSON.stringify(report))
        }
    }finally{await browser?.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1})
