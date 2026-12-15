// Optional read-only interoperability probe. Run after npm test in extension/.
const fs=require('node:fs')
const assert=require('node:assert/strict')
function bundle(name){
    const mod={}
    const code=require('esbuild').buildSync({
        entryPoints:['src/'+name+'.ts'],platform:'node',bundle:true,external:['vscode'],write:false
    }).outputFiles[0].text
    const base=require('node:path').resolve(process.env.MFV_TEST_OUT||'out')
    new Function('module','require','__dirname',code)(mod,require,base)
    return mod.exports
}
const session=new (bundle('RustSession').RustSession)()
const {appPage,readApp}=bundle('AppDesigner')
async function main(){
    const file=process.argv[2]
    if(!file)throw Error('node test/corpus.cjs <archive.mltbx>')
    const bytes=fs.readFileSync(file)
    const report={sha256:require('node:crypto').createHash('sha256').update(bytes).digest('hex'),
        models:0,plain:0,probe:0,apps:0,fields:0,actions:0,admitted:0,details:{}}
    const pack=await session.call('toolbox',bytes)
    // No execution of scripts, callbacks, installation hooks or native binaries.
    // These deliberately synthetic values test reachability, not model accuracy.
    for(const [name,hex] of Object.entries(pack.models)){
        report.models++
        const record=report.details[name]={}
        try {
            const {systems}=await session.call('diagram',Buffer.from(hex,'hex'))
            const sys=systems[0]
            const bindings=Object.fromEntries((sys.parameters||[]).map(name=>[name,
                name.startsWith("Signal:")?"0:0 0.1:0 0.1:1 1:1":
                name.startsWith("Coeffs:")?/den/i.test(name)?"1 1":"1":
                name.startsWith("LTI:")?"1;1 1":/(Dumin|ratemin|LowerLimit)/i.test(name)?-1:1]))
            for(const mode of ['plain','probe']){
                try{
                    const model=mode==='plain'?sys:{...sys,bindings}
                    const result=await session.call('simulate',JSON.stringify([model,1,.01,1]))
                    assert.equal(result.time.at(-1),1)
                    assert.ok(result.traces.length&&result.traces.every(t=>t.values.length===result.time.length&&t.values.every(Number.isFinite)))
                    record[mode]='ok'
                    report[mode]++
                }catch(e){record[mode]=e.message}
            }
        }catch(e){record.error=e.message}
    }
    for(const [name,hex] of Object.entries(pack.apps)){
        report.apps++
        try{
            const app=readApp((await session.call('extract',Buffer.from(hex,'hex'))).code)
            report.fields+=app.fields.size
            report.actions+=[...app.fields.values()].filter(f=>app.handlers.has(f.callback)).length
            report.admitted+=(appPage(app).match(/data-action-app=/g)||[]).length
        }catch(e){report.details[name]={error:e.message}}
    }
    console.log(JSON.stringify(report,null,2))
}
main().catch(err=>{console.error(err);process.exitCode=1}).finally(()=>session.dispose())
