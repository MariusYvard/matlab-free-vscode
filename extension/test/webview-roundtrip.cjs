// Round trip through a real VS Code webview. Reuse an identical computed
// result for both paths. No solver, canvas work or synthetic clock.
const assert=require('node:assert/strict')
const vscode=require('vscode')
const {performance}=require('node:perf_hooks')
module.exports=async function testTransport(session,system,companion) {
    const report=await session.simulateTraces(system,2,.0001)
    const frame=report.time.buffer
    const arrays={...report,time:Array.from(report.time),traces:report.traces.map(t=>({...t,values:Array.from(t.values)}))}
    // VS Code decides how to encode buffers from the owning extension's
    // engine target. Use the installed companion, not the test runner.
    const panel=companion.createPanel()
    const samples={arrays:[],binary:[]}
    let pending
    const listener=panel.webview.onDidReceiveMessage(msg=>pending?.(msg))
    function waitForReply(send,stage='ready') {
        return new Promise((resolve,reject)=>{
            const timeout=setTimeout(()=>reject(Error('Webview sans réponse · '+stage)),60000)
            pending=msg=>{clearTimeout(timeout);pending=undefined;msg.error?reject(Error(msg.error)):resolve(msg)}
            send()
        })
    }
    try{
        const ready=await waitForReply(()=>{
            panel.webview.html=`<!doctype html><html><head><meta http-equiv="Content-Security-Policy" content="default-src 'none'; script-src 'nonce-transport'"></head><body>
            <script nonce="transport">
                const host=acquireVsCodeApi()
                window.addEventListener('error',e=>host.postMessage({error:e.message}))
                window.addEventListener('message',({data})=>{
                    if(data.spec){
                        const cols=data.values?new Float64Array(data.values):undefined
                        let sum=0,n=0
                        for(const key of ['x','y','z']){
                            const field=data.spec[0][key]
                            if(field===undefined)continue
                            const axis=cols?cols.subarray(n,n+field):field
                            for(const v of axis)sum+=v
                            n+=axis.length
                        }
                        host.postMessage({id:data.id,n,sum})
                        return
                    }
                    let time,values
                    if(data.frame){
                        const v=new DataView(data.frame)
                        const n=v.getUint32(8,true),offset=16+8*Math.ceil(v.getUint32(4,true)/8)
                        const meta=JSON.parse(new TextDecoder().decode(new Uint8Array(data.frame,16,v.getUint32(4,true))))
                        if(v.getUint32(0)!==0x4d465431||meta.traces.length!==1)throw Error('MFT1')
                        time=new Float64Array(data.frame,offset,n)
                        values=new Float64Array(data.frame,offset+8*n,n)
                    }else{
                        time=data.result.time
                        values=data.result.traces[0].values
                    }
                    let sum=0
                    for(let i=0;i<time.length;i++)sum+=time[i]+values[i]
                    host.postMessage({n:time.length,sum,id:data.id})
                })
                host.postMessage({ready:true})
            </script></body></html>`
        })
        assert.ok(ready.ready)
        let expected=0
        for(let i=0;i<report.time.length;i++)expected+=report.time[i]+report.traces[0].values[i]
        for(let i=0;i<36;i++)for(const key of (i%2?['arrays','binary']:['binary','arrays'])){
            const id=key+i
            const message=key==='arrays'?{id,result:arrays}:{id,frame}
            const start=performance.now()
            const response=await waitForReply(()=>panel.webview.postMessage(message),id)
            const elapsed=performance.now()-start
            assert.equal(response.id,id)
            assert.equal(response.n,20001)
            assert.equal(response.sum,expected)
            assert.ok(frame.byteLength>0)
            if(i>=5)samples[key].push(elapsed)
        }
        console.log('MFV_WEBVIEW '+JSON.stringify({platform:process.platform,version:vscode.version,unit:'ms',bytes:frame.byteLength,samples}))
        const studies={}
        for(const [name,source] of Object.entries({
            curve:'x=1:8192; plot(x,sin(x/100));',
            space:'x=1:8192; plot3(x,sin(x/10),cos(x/10));'
        })){
            const {plots}=await session.evaluate(source)
            const p=plots[0]
            const spec=[{kind:p.kind,x:p.x.length,y:p.y.length,...(p.z?{z:p.z.length}:{})}]
            const numbers=new Float64Array([...p.x,...p.y,...(p.z??[])])
            const expected=numbers.reduce((a,b)=>a+b,0)
            const stats=studies[name]={samples:{arrays:[],binary:[]},bytes:numbers.byteLength}
            for(let i=0;i<36;i++)for(const key of (i%2?['arrays','binary']:['binary','arrays'])){
                const id=name+key+i
                const message=key==='arrays'?{id,spec:plots}:{id,spec,values:numbers.buffer}
                const start=performance.now()
                const response=await waitForReply(()=>panel.webview.postMessage(message),id)
                const elapsed=performance.now()-start
                assert.equal(response.id,id)
                assert.equal(response.n,numbers.length)
                assert.equal(response.sum,expected)
                if(i>=5)stats.samples[key].push(elapsed)
            }
        }
        console.log('MFV_FIGURES '+JSON.stringify(studies))
    }finally{listener.dispose();panel.dispose()}
}
