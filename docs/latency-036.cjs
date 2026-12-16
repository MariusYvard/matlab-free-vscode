// Usage: node docs/latency-036.cjs OLD NEW. Both roots contain extracted
// native/ and portable/ VSIX folders. Compare both module loading orders.
const {session}=require('../test/perf/worker.cjs')
const assert=require('node:assert/strict')
const path=require('node:path')
const fs=require('node:fs')
const roots=process.argv.slice(2)
const cases={}
function record(key,raw){
    const summary=raw.map(series=>{
        const values=[...series].sort((a,b)=>a-b)
        assert.equal(values.length,101)
        return {p50:values[50],p95:values[95],series}
    })
    cases[key]=summary
    console.error(key,...summary.map(v=>v.p50.toFixed(5)),(summary[0].p50/summary[1].p50).toFixed(3))
}
const file=(root,mode,name)=>path.join(root,mode,'extension','out',name)
function wasm(root){
    const bytes=fs.readFileSync(file(root,'portable','mfv_core.wasm'))
    const api=new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports
    return (op,data)=>{
        const ptr=api.reserve(data.length)
        new Uint8Array(api.memory.buffer,ptr,data.length).set(data)
        const n=api.process(op)
        if(n<0)throw Error(Buffer.from(api.memory.buffer,api.output(),-n).toString())
        return Buffer.from(api.memory.buffer,api.output(),n)
    }
}
async function main(){
    const svd=fs.readFileSync(path.join(__dirname,'../test/perf/singular.m'),'utf8')
    for(const order of [0,1]){
        const [left,right]=order?[1,0]:[0,1]
        const calls=[]
        for(const j of [left,right])calls[j]=wasm(roots[j])
        const mdl=fs.readFileSync(path.join(__dirname,'../examples/moteur.mdl'))
        const diagram=JSON.parse(calls[0](12,mdl)).systems[0]
        const input=Buffer.from(JSON.stringify([diagram,2,2/20000,1]))
        const raw=[[],[]]
        for(let i=0;i<122;i++){
            const out=[]
            for(const j of i%2?[right,left]:[left,right]){
                const start=performance.now()
                out[j]=calls[j](27,input)
                if(i>=21)raw[j].push(performance.now()-start)
            }
            assert.equal(out[0].length,320144)
            assert.deepEqual(out[0],out[1])
        }
        record('directTrace'+order,raw)
        for(const mode of ['native','portable']){
            const worker=j=>file(roots[j],mode,'worker.js')
            await session(worker(left),a=>session(worker(right),async b=>{
                const run=order?[b,a]:[a,b]
                for(const [name,code] of [['scalar','x=7;'],['singular',svd]]){
                    for(const count of [1,32]){
                        const src=count===1?code:'for iteration=1:32\n'+code+'\nend'
                        const times=[[],[]]
                        for(let i=0;i<122;i++){
                            for(const j of i%2?[right,left]:[left,right]){
                                const start=performance.now()
                                await run[j]('run',src)
                                if(i>=21)times[j].push((performance.now()-start)/count)
                            }
                        }
                        for(const call of run){
                            assert.equal((await call('runtime')).engine,mode==='native'?'native':'wasm')
                            const check=name==='scalar'?'x==7':'abs(sum(answer.*answer)-sum(sum(M.*M)))<1e-8'
                            assert.equal((await call('run','disp('+check+')')).text,'1\n')
                        }
                        record([mode,name,count,order].join('-'),times)
                    }
                }
            }))
        }
    }
    console.log(JSON.stringify({unit:'ms',node:process.version,cases}))
}
main().catch(e=>{console.error(e);process.exitCode=1})
