// Launch in a fresh extension test host on a copy of the fixtures.
const vscode=require('vscode'),assert=require('node:assert/strict'),path=require('node:path')
exports.run=async function(){
    const {window,workspace,commands,debug,Uri}=vscode
    const ext=vscode.extensions.getExtension('MariusYvard.matlab-free-vscode')
    assert.equal(ext.packageJSON.version,require('../package.json').version)
    await ext.activate()
    const root=workspace.workspaceFolders[0].uri
    const sample=Uri.joinPath(root,'debug046.m')
    const invalid=Uri.joinPath(root,'check046.m')
    const doc=await workspace.openTextDocument(sample)
    const ed=await window.showTextDocument(doc)
    const scan=await commands.executeCommand('matlab-free.analyzeFile',invalid)
    console.log('file',scan)
    assert.equal(scan.files,1)
    assert.ok(scan.warnings>=1&&scan.unresolved>=1)
    const folder=await commands.executeCommand('matlab-free.analyzeFolder',root)
    assert.ok(folder.files>=2)
    const codes=vscode.languages.getDiagnostics(invalid).map(d=>d.code)
    console.log('diagnostics',codes)
    assert.ok(codes.includes('MFV_SHAPE')&&codes.includes('MFV_UNKNOWN'))
    const events=[]
    const tracker=debug.registerDebugAdapterTrackerFactory('matlab-free',{createDebugAdapterTracker:s=>({
        onDidSendMessage(e){if(e.type==='event')events.push(e)}
    })})
    const pause=new vscode.SourceBreakpoint(new vscode.Location(sample,new vscode.Position(4,0)))
    debug.addBreakpoints([pause])
    const wait=async(kind,count=1)=>{
        for(let i=0;i<200;i++){
            const result=events.filter(e=>e.event===kind)
            if(result.length>=count)return result[count-1].body
            await new Promise(r=>setTimeout(r,50))
        }
        throw Error('Missing '+kind+' '+JSON.stringify(events).slice(0,700))
    }
    try{
        await window.showTextDocument(doc)
        assert.ok(await commands.executeCommand('matlab-free.debugFile'))
        assert.equal((await wait('stopped')).reason,'entry')
        const s=debug.activeDebugSession
        const send=(cmd,a={})=>s.customRequest(cmd,{threadId:1,...a})
        const line=async()=>(await send('stackTrace')).stackFrames[0].line
        assert.equal(await line(),2)
        await send('continue')
        assert.equal((await wait('stopped',2)).reason,'breakpoint')
        assert.equal(await line(),5)
        assert.equal((await send('evaluate',{expression:'frequency',context:'watch',frameId:1})).result,'3')
        await send('next')
        await wait('stopped',3)
        assert.equal(await line(),6)
        const vars=await send('variables',{variablesReference:1})
        assert.ok(vars.variables.some(v=>v.name==='peak'&&v.value==='1'))
        await send('continue')
        await wait('terminated')
        assert.ok(events.some(e=>e.event==='output'&&e.body.output.trim()==='201'))
        console.log('MATLAB Free',ext.packageJSON.version,'extension host OK',vscode.env.language,ext.extensionPath)
    }finally{
        tracker.dispose()
        debug.removeBreakpoints([pause])
        if(debug.activeDebugSession)await debug.stopDebugging()
    }
}
