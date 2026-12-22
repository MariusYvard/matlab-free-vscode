const test=require('node:test')
const assert=require('node:assert/strict')
const path=require('node:path')
const load=(file,host)=>{
    const code=require('esbuild').buildSync({entryPoints:[path.resolve(__dirname,'../src',file+'.ts')],
        platform:'node',bundle:true,external:['vscode'],write:false})
    const mod={exports:{}}
    new Function('module','require','__dirname',code.outputFiles[0].text)(mod,key=>key==='vscode'?host:require(key),
        path.resolve(process.env.MFV_TEST_OUT||'out'))
    return mod.exports
}
const {editableMatrix,parseCellNumber}=load('MatrixWindow')
test('Variable editor • finite numbers only and bounded real matrices',()=>{
    for(const text of ['','  ','NaN','0x10','1;clear','1+2','Infinity','1e400','0'.repeat(65),null,1])
        assert.equal(parseCellNumber(text),undefined)
    assert.equal(parseCellNumber(' -.125e+2 '),-12.5)
    assert.ok(Object.is(parseCellNumber('-0'),-0))
    for(const n of [1,65536,65537]){
        const m={rows:n,cols:1,real:new Float64Array(n)}
        assert.equal(editableMatrix(m),n<=65536)
        assert.equal(editableMatrix({...m,imag:m.real}),false)
        m.real[0]=NaN
        assert.equal(editableMatrix(m),false)
    }
})
test('Variable editor • serialized read/modify/write and stale value refusal in real engine',async t=>{
    const {RustSession}=load('RustSession')
    const s=new RustSession(true)
    t.after(()=>s.dispose())
    await s.call('run','A=[1 2 3;4 5 6];B=99;')
    const first=await s.getMatrix('A')
    const write=s.editCell('A',first,1,2,-9,()=>true)
    const obsolete=s.editCell('A',first,0,0,-12,()=>true)
    const current=await write
    await assert.rejects(obsolete,/Stale/)
    assert.deepEqual([...current.real],[1,4,2,5,3,-9])
    assert.deepEqual([...(await s.getMatrix('A')).real],[1,4,2,5,3,-9])
    assert.equal((await s.getMatrix('B')).real[0],99)
    await assert.rejects(s.editCell('A',current,1,0,NaN,()=>true))
    await assert.rejects(s.editCell('A',current,2,0,1,()=>true))
    let active=true
    const cancelled=s.editCell('A',current,1,0,11,()=>active)
    active=false
    await assert.rejects(cancelled,/Stale/)
    await s.call('run','A(1,2)=12;')
    await assert.rejects(s.editCell('A',current,1,2,6,()=>true),/Stale/)
    assert.deepEqual([...(await s.getMatrix('A')).real],[1,4,12,5,3,-9])
})
test('Variable editor • visible cells only, revision guard, bounded undo and trust',async()=>{
    const messages=[]
    let receive,writes=0
    const webview={onDidReceiveMessage(f){receive=f},postMessage(msg){messages.push(msg)}}
    const host={workspace:{isTrusted:true},ViewColumn:{Two:2},window:{createWebviewPanel:()=>({webview,onDidDispose(){}})}}
    const {VariableExplorerPanel:panel}=load('VariableExplorerPanel',host)
    let data={rows:30,cols:2,real:new Float64Array(60)}
    panel.show(async()=>data,async(_,m,r,c,v,active)=>{
        assert.ok(active())
        const real=m.real.slice()
        real[r+c*m.rows]=v
        writes++
        return data={...m,real}
    })
    panel.update([{name:'A',class:'double',bytes:480,size:'30×2'}])
    const base={name:'A',row:0,col:0,id:1,revision:1}
    await receive({...base,type:'matrix'})
    assert.equal(messages.at(-1).editable,true)
    for(const i of Array.from({length:21},(_,i)=>i+1)){
        await receive({...base,type:'editCell',revision:i,text:String(i)})
        assert.equal(messages.at(-1).nextRevision,i+1)
    }
    await receive({...base,type:'editCell',text:'333'})
    assert.equal(writes,21)
    for(let i=22;i<42;i++)await receive({...base,type:'undoCell',revision:i})
    assert.equal(data.real[0],1)
    assert.equal(messages.at(-1).canUndo,false)
    await receive({...base,type:'editCell',row:13,revision:42,text:'17'})
    assert.equal(messages.at(-1).type,'editRejected')
    host.workspace.isTrusted=false
    await receive({...base,type:'matrix',revision:42})
    assert.equal(messages.at(-1).editable,false)
    await receive({...base,type:'editCell',revision:42,text:'17'})
    assert.equal(writes,41)
    await receive({type:'ready',revision:42})
    const initial=messages.length
    for(let i=0;i<100;i++)panel.update([{name:'z'+i,class:'double',size:'1×1',bytes:8}])
    await receive({...base,type:'matrix',revision:42})
    assert.equal(messages.length,initial)
    await new Promise(done=>setTimeout(done,60))
    assert.equal(messages.length,initial+1)
    assert.equal(messages.at(-1).vars[0].name,'z99')
    assert.equal(messages.at(-1).revision,142)
})
