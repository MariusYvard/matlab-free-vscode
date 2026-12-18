// Launch in a fresh trusted VS Code test host with a copy of examples/project047,
// debug046.m, debug047.m, testSignal.m and the check046.m diagnostic fixture.
const vscode=require('vscode'),assert=require('node:assert/strict')
exports.run=async function(){
    await require('./host046.cjs').run()
    const {window,workspace,commands,debug,Uri,Position}=vscode
    const root=workspace.workspaceFolders[0].uri
    assert.ok(workspace.isTrusted)
    const open=async name=>{
        const doc=await workspace.openTextDocument(Uri.joinPath(root,name))
        await window.showTextDocument(doc)
        return doc
    }
    const source=await open('main047.m')
    const call=source.getText().indexOf('calibrate047')
    assert.ok(call>=0)
    const invoke=(name,at)=>commands.executeCommand('vscode.execute'+name+'Provider',source.uri,source.positionAt(at))
    const scan=()=>commands.executeCommand('matlab-free.analyzeFolder',root)
    const issues=()=>vscode.languages.getDiagnostics(source.uri)
    await scan()
    assert.ok(issues().some(d=>d.code==='MFV_UNKNOWN'&&d.message.includes('calibrate047.m')))
    await workspace.getConfiguration('matlabFree',source.uri).update('sourceFolders',['lib'],vscode.ConfigurationTarget.Workspace)
    await scan()
    assert.ok(!issues().some(d=>d.code==='MFV_UNKNOWN'))
    const defs=await invoke('Definition',call+1)
    assert.ok(defs.some(d=>d.uri.path.endsWith('/lib/calibrate047.m')&&d.range.start.line===0))
    const help=await invoke('SignatureHelp',source.getText().indexOf(',',call)+1)
    assert.equal(help.activeParameter,1)
    assert.match(help.signatures[0].label,/calibrate047/)
    const completions=await invoke('CompletionItem',call+3)
    assert.ok(completions.items.some(i=>i.label==='calibrate047'))
    const refs=await invoke('Reference',call+2)
    // VS Code can return a different drive-letter case for a directory walk.
    assert.ok(refs.some(d=>d.uri.toString()===source.uri.toString()&&d.range.start.isEqual(source.positionAt(call))))
    console.log('Navigation, paths and diagnostics OK')
    const events=[]
    const tracker=debug.registerDebugAdapterTrackerFactory('matlab-free',{createDebugAdapterTracker:()=>({
        onDidSendMessage(e){if(e.type==='event')events.push(e)}
    })})
    const wait=async(kind,count=1)=>{
        for(let i=0;i<300;i++){
            const result=events.filter(e=>e.event===kind)
            if(result.length>=count)return result[count-1].body
            await new Promise(r=>setTimeout(r,50))
        }
        throw Error('Missing '+kind+' '+JSON.stringify(events).slice(-600))
    }
    const loop=await open('debug047.m')
    const bp=new vscode.SourceBreakpoint(new vscode.Location(loop.uri,new Position(5,0)))
    debug.addBreakpoints([bp])
    try{
        assert.ok(await commands.executeCommand('matlab-free.debugFile'))
        await wait('stopped')
        const s=debug.activeDebugSession
        let n=1
        for(const [k,total] of [[1,0],[3,1],[4,4]]){
            await s.customRequest('continue',{threadId:1})
            assert.equal((await wait('stopped',++n)).reason,'breakpoint')
            const stack=await s.customRequest('stackTrace',{threadId:1})
            assert.equal(stack.stackFrames[0].line,6)
            for(const [expression,value] of Object.entries({k,total})){
                const v=await s.customRequest('evaluate',{expression,context:'watch',frameId:1})
                assert.equal(v.result,String(value))
            }
        }
        await s.customRequest('continue',{threadId:1})
        await wait('terminated')
        assert.ok(events.some(e=>e.event==='output'&&e.body.output.trim()==='8'))
        await window.showTextDocument(source)
        assert.ok(await commands.executeCommand('matlab-free.debugFile'))
        await wait('stopped',++n)
        await debug.activeDebugSession.customRequest('continue',{threadId:1})
        await wait('terminated',2)
        assert.ok(events.some(e=>e.event==='output'&&e.body.output.trim()==='42'))
        console.log('MATLAB Free 0.47.0 loop and dependency OK',vscode.env.language)
    }finally{
        tracker.dispose()
        debug.removeBreakpoints([bp])
        if(debug.activeDebugSession)await debug.stopDebugging()
    }
}
