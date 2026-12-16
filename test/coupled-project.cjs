// From the MATLAB Free repository root, run node test/coupled-project.cjs <extracted extension/out/worker.js> <Spatial Math source dir> <result.json>
const assert=require('node:assert/strict')
const fs=require('node:fs')
const path=require('node:path')
const {createHash}=require('node:crypto')
const {session}=require(path.resolve('test/perf/worker.cjs'))
const [worker,dir,out]=process.argv.slice(2)
const blobs={
    "colnorm": "ec1a48f0c733d70779a49ce9ac88aeb612a75edc",
    "vex": "b6a182bbf793d199d3b661f1739e9961d898ee81",
    "skew": "4470c57d99ed7b315e5427906d9ae7bd972e4a68",
    "isvec": "1973759aed7b1137fbb44b3c3246c74766bdfb9f",
    "unit": "37e8332450907a5c9711521aac48070c4cb82db1"
}
const sources={}
for(const [name,sha] of Object.entries(blobs)){
    const content=fs.readFileSync(path.join(dir,name+'.m'),'utf8').replace(/\r\n/g,'\n')
    assert.equal(createHash('sha1').update('blob '+Buffer.byteLength(content)+'\0').update(content).digest('hex'),sha)
    sources[name]=content
}
const trials={
    colnorm:'A=[3 0 0 1;4 5 0 2;0 12 7 2]; disp(colnorm(A)-vecnorm(A))',
    vex:'disp(vex([0 -3 2;3 0 -1;-2 1 0])-[1;2;3])',
    isvec:'disp(double(isvec([1;2;3],3))-1)',
    skew:'disp(skew([1;2;3])-[0 -3 2;3 0 -1;-2 1 0])',
    unit:'disp(unit([3;4;0])-[0.6;0.8;0])'
}
async function main(){
    const report={blobs,repository:'https://github.com/petercorke/spatialmath-matlab'}
    for(const wasm of [true,false])await session(worker,async call=>{
        const mode=(await call('runtime')).engine
        assert.equal(mode,wasm?'wasm':'native')
        const norms=await call('run',fs.readFileSync('examples/normes_capteurs.m','utf8'))
        assert.deepEqual(norms.plots[0].y,[5,13,7,3])
        const diag=await call('diagram',fs.readFileSync('examples/joule_mixte.mdl'))
        const heat=await call('simulate',JSON.stringify([{...diag.systems[0],solver:'stiff'},600,0.5,1]))
        assert.equal(heat.traces.length,9)
        const traces=heat.traces.map(t=>t.values)
        assert.ok(Math.abs(traces[0].at(-1)-126.85)<0.0001)
        const external={}
        for(const [name,code] of Object.entries(trials)){
            await call('run','clear')
            try{
                const r=await call('project',JSON.stringify([code,name==='skew'?{skew:sources.skew,isvec:sources.isvec}:{[name]:sources[name]}]))
                if(r.missing)throw Error('Missing function '+r.missing)
                const values=r.text.trim().split(/\s+/).map(Number)
                assert.equal(values.length,{colnorm:4,vex:3,isvec:1,skew:9,unit:3}[name])
                assert.ok(values.every(x=>Number.isFinite(x)&&Math.abs(x)<1e-10))
                external[name]='ok'
            }catch(e){external[name]=e.message}
        }
        console.log(mode,external,traces[0].at(-1))
        report[mode]={external,traces}
    },{wasm})
    fs.writeFileSync(out,JSON.stringify(report))
}
main().catch(e=>{console.error(e);process.exitCode=1})
