// Fresh workspace with debug057.m, and the extension installed from a VSIX.
const v=require('vscode'),assert=require('node:assert/strict')
exports.run=async function(){
    for(let i=0;i<3;i++)await cycle()
    console.log('DAP 0.58 three successive cycles PASS')
}
async function cycle(){
    const root=v.workspace.workspaceFolders[0].uri
    const doc=await v.workspace.openTextDocument(v.Uri.joinPath(root,'debug057.m'))
    await v.window.showTextDocument(doc)
    await v.extensions.getExtension('MariusYvard.matlab-free-vscode').activate()
    const bp=new v.SourceBreakpoint(new v.Location(doc.uri,new v.Position(3,0)))
    v.debug.addBreakpoints([bp])
    let session, stops=0, ended=false,closed=false
    const end=v.debug.onDidTerminateDebugSession(s=>{if(s.id===session?.id)closed=true})
    const tracker=v.debug.registerDebugAdapterTrackerFactory('matlab-free',{
        createDebugAdapterTracker(target){
            session=target
            return {onDidSendMessage(e){
                if(e.type==='response')console.log('DAP',e.request_seq,e.command,e.success)
                if(e.event==='stopped')stops++
                if(e.event==='terminated')ended=true
            }}
        }
    })
    const wait=async ready=>{
        for(let i=0;i<500;i++){
            if(ready())return
            await new Promise(resolve=>setTimeout(resolve,50))
        }
        throw Error('Timeout waiting for debugger, stops='+stops)
    }
    try{
        assert.ok(await v.commands.executeCommand('matlab-free.debugFile'))
        await wait(()=>stops===1)
        const request=(command,args={})=>session.customRequest(command,{threadId:1,...args})
        await request('continue')
        await wait(()=>stops===2)
        const [frame]=(await request('stackTrace')).stackFrames
        assert.equal(frame.line,4)
        const [{variablesReference}]=(await request('scopes',{frameId:frame.id})).scopes
        const {variables}=await request('variables',{variablesReference})
        const matrix=variables.find(x=>x.name==='A').variablesReference
        assert.ok(matrix)
        assert.equal((await request('setVariable',{variablesReference,name:'gain',value:'10'})).value,'10')
        assert.equal((await request('setVariable',{variablesReference:matrix,name:'(2,1)',value:'-4.5'})).value,'-4.5')
        await request('next')
        await wait(()=>stops===3)
        assert.equal((await request('evaluate',{expression:'result',frameId:frame.id,context:'watch'})).result,'5.5')
        await request('continue')
        await wait(()=>ended&&closed)
        console.log('DAP 0.57 edited scalar + cell, result 5.5 PASS')
    }finally{
        end.dispose()
        tracker.dispose()
        v.debug.removeBreakpoints([bp])
        if(session&&!ended)await v.debug.stopDebugging(session)
    }
}
