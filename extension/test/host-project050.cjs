// Only run on a disposable copy of examples/project049 with a marker file.
const v=require('vscode'),assert=require('node:assert/strict')
exports.run=async function(){
    await v.extensions.getExtension('MariusYvard.matlab-free-vscode').activate()
    const {workspace,window,commands,Uri}=v
    const root=workspace.workspaceFolders[0].uri
    const file=(...parts)=>Uri.joinPath(root,...parts)
    await workspace.fs.stat(file('.mfv-test-copy'))
    const caller=file('main049.m'),original=file('+lab049','+signal049','apply049.m')
    const renamed=file('+lab049','+signal049','multiply050.m')
    const read=async uri=>Buffer.from(await workspace.fs.readFile(uri))
    const before=[await read(caller),await read(original)]
    await assert.rejects(read(renamed),e=>e.code==='FileNotFound')
    const doc=await workspace.openTextDocument(caller)
    await window.showTextDocument(doc)
    const pos=doc.positionAt(doc.getText().indexOf('apply049')+2)
    const refs=await commands.executeCommand('vscode.executeReferenceProvider',caller,pos)
    assert.ok(refs.some(r=>r.uri.toString()===original.toString()))
    const edit=await commands.executeCommand('vscode.executeDocumentRenameProvider',caller,pos,'multiply050')
    assert.ok(edit.get(renamed)?.some(e=>e.newText==='multiply050'))
    assert.equal(edit.get(original),undefined)
    assert.ok(await workspace.applyEdit(edit))
    assert.ok(await workspace.saveAll(false))
    await assert.rejects(read(original),e=>e.code==='FileNotFound')
    assert.match((await read(caller)).toString(),/lab049\.signal049\.multiply050\(6\)/)
    assert.match((await read(renamed)).toString(),/multiply050\(x\)/)
    console.log('F2 saved on disk')
    await commands.executeCommand('undo')
    assert.ok(await workspace.saveAll(false))
    assert.deepEqual([await read(caller),await read(original)],before)
    await assert.rejects(read(renamed),e=>e.code==='FileNotFound')
    console.log('Package references, workspace rename and undo verified on disk')
}
