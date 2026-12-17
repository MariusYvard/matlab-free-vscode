// From the repo root, pass the extracted native VSIX extension/out/worker.js.
const {session} = require('./perf/worker.cjs')
const fs = require('node:fs')
const assert = require('node:assert/strict')
async function run(){
    const report = {}
    for(const wasm of [true,false]){
        const engine = wasm ? 'wasm':'native'
        const rows = report[engine] = []
        await session(process.argv[2],async call=>{
            const original = fs.readFileSync('examples/relais_hysteresis.mdl','utf8')
            for (const [rise,fall,high] of [[1,1,.3735],[1.75,2.25,.085],[.125,7,.0117],[3,2,.021],[5,1.3,.019]]){
                const mdl = original.replace('OnOutputValue "-1"','OnOutputValue "-'+fall+'"')
                    .replace('OffOutputValue "1"','OffOutputValue "'+rise+'"').replace('0.3735',String(high))
                const graph = (await call('diagram',Buffer.from(mdl))).systems[0]
                const up = high/rise, period = up + high/fall
                const exact = t => Math.min(rise*(t%period),fall*(period-(t%period)))
                for (const solver of ['fixed','adaptive','stiff']){
                    for (const steps of [1,8,125]){
                        const data = await call('simulate',JSON.stringify([{...graph,solver},1,1/steps,0]))
                        const series = data.traces[0].values
                        assert.equal(series.length,steps+1)
                        const error = Math.max(...series.map((y,i)=>Math.abs(y-exact(i/steps))))
                        assert.ok(error < 1e-8,JSON.stringify({error,solver,steps,rise,fall,high}))
                        rows.push({solver,rise,fall,high,steps,samples:series.length,
                            expectedEvents:2*Math.floor(1/period)+Number(1%period>=up),maxError:error})
                    }
                }
            }
            assert.equal((await call('runtime')).engine,engine)
        },{wasm})
    }
    for(const [engine,rows] of Object.entries(report)){
        console.log('Relay', engine, rows.length, 'cases, maximum error', Math.max(...rows.map(r=>r.maxError)))
    }
}
run().catch(e=>{console.error(e);process.exitCode=1})
