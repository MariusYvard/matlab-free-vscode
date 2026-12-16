// Compare trusted checkouts with their own packaged workers. The clock stops
// before projecting to plain JS arrays or sending the packet to the panel.
const {buildSync}=require('../extension/node_modules/esbuild')
const assert=require('node:assert/strict')
const path=require('node:path')
const [before,after,oldTree]=process.argv.slice(2)
function host(dir,tree){
    function load(file){
        const {outputFiles}=buildSync({entryPoints:[path.resolve(tree,'extension/src/'+file+'.ts')],platform:'node',bundle:true,write:false})
        const mod={}
        new Function('module','require','__dirname',outputFiles[0].text)(mod,require,path.resolve(dir))
        return mod.exports
    }
    const {RustSession}=load('RustSession')
    const {readFigures}=load('PlotFrame')
    const worker=new RustSession(true)
    return {worker,readFigures}
}
const stats=raw=>{
    const sorted=raw.slice().sort((x,y)=>x-y)
    return {raw,p50:sorted[50],p95:sorted[95],max:sorted[100]}
}
const scenes={
    dense:()=> 'x=1:8192; plot3(x,sin(x/10),cos(x/10));',
    moving:i=>'x=1:8192; y=x/10+'+i+'/100; plot3(x,sin(y),cos(y));',
    cloud:i=>'x=1:16000; scatter3(x,x/2,x+'+i+');',
    surface:i=>'[X,Y]=meshgrid(-4:0.1:4); Z=sin(X).*cos(Y)+'+i+'; surf(X,Y,Z);'
}
async function main(){
    const pair=[host(before,oldTree),host(after,path.resolve(__dirname,'..'))]
    const results={}
    try{
        for(const [name,source] of Object.entries(scenes)){
            const times=[[],[]], unpack=[[],[]]
            for(const h of pair)await h.worker.call('run','clear')
            for(let i=0;i<111;i++){
                const out=[]
                for(const k of i%2?[1,0]:[0,1]){
                    const h=pair[k], code=source(i)
                    const start=performance.now()
                    const frame=await h.worker.project(code,async()=>undefined,true)
                    const ready=performance.now()
                    const result=h.readFigures(frame)
                    const end=performance.now()
                    if(i>=10){times[k].push(end-start);unpack[k].push(end-ready)}
                    out[k]=result
                }
                assert.deepEqual(out[0].packet.spec,out[1].packet.spec)
                assert.ok(out[1].packet.values.byteLength>150000)
                assert.deepEqual(Buffer.from(out[0].packet.values),Buffer.from(out[1].packet.values))
                assert.deepEqual(out[0].report.vars,out[1].report.vars)
                assert.equal(out[0].report.text,out[1].report.text)
            }
            results[name]={total:times.map(stats),decode:unpack.map(stats)}
            console.error(name,results[name].total.map(s=>[s.p50,s.p95]))
        }
        for(const h of pair)assert.equal((await h.worker.runtime()).engine,'wasm')
        console.log(JSON.stringify({unit:'ms',node:process.version,results}))
    }finally{for(const h of pair)h.worker.dispose()}
}
main().catch(e=>{console.error(e);process.exitCode=1})
