// Run only on a temporary copy of project047 with the 0.46/0.47/0.48 fixtures.
// Rename edits are inspected without applying them to disk.
const v=require('vscode'),assert=require('node:assert/strict')
exports.run=async function(){
    await require('./host047.cjs').run()
    const {workspace,window,commands,debug,Uri}=v
    const root=workspace.workspaceFolders[0].uri
    const main=await workspace.openTextDocument(Uri.joinPath(root,'main047.m'))
    const other=Uri.joinPath(root,'other048.m')
    assert.ok(!workspace.textDocuments.some(doc=>doc.uri.toString()===other.toString()))
    const pos=main.positionAt(main.getText().indexOf('calibrate047')+1)
    const refs=await commands.executeCommand('vscode.executeReferenceProvider',main.uri,pos)
    assert.ok(refs.some(r=>r.uri.toString()===other.toString()&&r.range.start.line===0))
    assert.ok(!refs.some(r=>r.uri.toString()===other.toString()&&r.range.start.line===1))
    const edit=await commands.executeCommand('vscode.executeDocumentRenameProvider',main.uri,pos,'multiply048')
    assert.equal(edit.get(Uri.joinPath(root,'lib','calibrate047.m')).length,0)
    for(const uri of [main.uri,other,Uri.joinPath(root,'lib','multiply048.m')]){
        assert.ok(edit.get(uri)?.some(e=>e.newText==='multiply048'),uri.path)
    }
    console.log('Closed-file references and rename OK')
    const doc=await workspace.openTextDocument(Uri.joinPath(root,'debug048.m'))
    await window.showTextDocument(doc)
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
        await go('next',2,1)
        const read=async(frameId,expression)=>(await s.customRequest('evaluate',{frameId,expression,context:'watch'})).result
        assert.equal(await read(await go('stepIn',6,2),'gain'),'7')
        assert.equal(await read(await go('next',7,2),'product'),'42')
        assert.equal(await read(await go('stepOut',3,1),'y'),'42')
        await s.customRequest('continue',{threadId:1})
        await wait('terminated')
        console.log('0.48.0 F11 and stepOut OK',v.env.language)
    }finally{
        tracker.dispose()
        if(debug.activeDebugSession)await debug.stopDebugging()
    }
}
