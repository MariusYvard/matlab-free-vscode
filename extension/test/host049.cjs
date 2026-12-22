// Use a disposable workspace containing the 0.48 fixtures, project049 and debug049.m.
const v=require('vscode'),assert=require('node:assert/strict')
exports.run=async function(){
    await require('./host048.cjs').run()
    const {workspace,window,commands,debug,Uri}=v
    const root=workspace.workspaceFolders[0].uri
    const script=await workspace.openTextDocument(Uri.joinPath(root,'project049','main049.m'))
    await window.showTextDocument(script)
    for(const [name,target] of [['apply049','/+lab049/+signal049/apply049.m'],['gain049','/private/gain049.m']]){
        const position=script.positionAt(script.getText().lastIndexOf(name)+1)
        const found=await commands.executeCommand('vscode.executeDefinitionProvider',script.uri,position)
        assert.ok(found.some(x=>x.uri.path.endsWith(target)),target)
    }
    console.log('Package and private definitions OK')
    const doc=await workspace.openTextDocument(Uri.joinPath(root,'debug049.m'))
    await window.showTextDocument(doc)
    const bp=new v.SourceBreakpoint(new v.Location(doc.uri,new v.Position(2,0)),true,'k == 2')
    debug.addBreakpoints([bp])
    const events=[]
    let session
    const tracker=debug.registerDebugAdapterTrackerFactory('matlab-free',{createDebugAdapterTracker:target=>{
        session=target
        return {
        onDidSendMessage(e){
                if(e.type==='event')events.push(e)
                if(e.type==='response')console.log('DAP',e.request_seq,e.command,e.success)
            }
        }
    }})
    const wait=async(kind,n=1)=>{
        for(let i=0;i<500;i++){
            const result=events.filter(e=>e.event===kind)
            if(result.length>=n)return result[n-1]
            await new Promise(r=>setTimeout(r,50))
        }
        throw Error('Missing '+kind+' '+JSON.stringify(events).slice(-600))
    }
    try{
        assert.ok(await commands.executeCommand('matlab-free.debugFile'))
        await wait('stopped')
        const s=session
        assert.ok(s)
        let n=1
        async function go(action,line,depth){
            await s.customRequest(action,{threadId:1})
            await wait('stopped',++n)
            const {stackFrames}=await s.customRequest('stackTrace',{threadId:1})
            assert.equal(stackFrames.length,depth)
            assert.equal(stackFrames[0].line,line)
            return stackFrames[0].id
        }
        const loop=await go('continue',3,1)
        const read=async(frameId,expression)=>(await s.customRequest('evaluate',{frameId,expression,context:'watch'})).result
        assert.equal(await read(loop,'k'),'2')
        assert.equal(await read(await go('stepIn',9,2),'y'),'2')
        const parent=await go('stepOut',4,1)
        assert.equal(await read(parent,'total'),'12')
        assert.equal(await read(parent,'gap'),'8')
        await s.customRequest('continue',{threadId:1})
        await wait('terminated')
        console.log('0.49.0 conditional breakpoint and outputs OK',v.env.language)
    }finally{
        debug.removeBreakpoints([bp])
        tracker.dispose()
        if(debug.activeDebugSession)await debug.stopDebugging()
    }
}
