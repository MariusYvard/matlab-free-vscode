// Run in a fresh test host. The extra source lives only in an untitled editor.
const v=require('vscode'),assert=require('node:assert/strict')
exports.run=async function(){
    await require('./host049.cjs').run()
    const {workspace,window,commands}=v
    const doc=await workspace.openTextDocument({language:'matlab',content:'x=7;\n  disp(x*6)\n\n%% next\ndisp(x+2)\n%% last\ndisp(99)'})
    const editor=await window.showTextDocument(doc)
    const advance=()=>commands.executeCommand('matlab-free.runAndAdvance')
    await advance()
    assert.equal(editor.selection.active.line,1)
    assert.equal(editor.selection.active.character,2)
    assert.equal((await advance()).text.trim(),'42')
    await advance()
    assert.equal(editor.selection.active.line,3)
    assert.equal((await commands.executeCommand('matlab-free.runSection')).text.trim(),'9')
    editor.selection=new v.Selection(0,0,2,0)
    assert.equal((await advance()).text.trim(),'42')
    assert.equal(editor.selection.active.line,2)
    // Flush the preceding selection change through the workbench before
    // issuing another navigation. Direct property writes can be acknowledged
    // by the renderer while the last command is still awaiting the worker.
    await commands.executeCommand('cursorBottom')
    for(let i=0;i<100&&editor.selection.active.line!==6;i++){
        await new Promise(resolve=>setTimeout(resolve,20))
    }
    assert.equal(editor.selection.active.line,6)
    assert.equal((await advance()).text.trim(),'99')
    assert.equal(editor.selection.active.line,6)
    console.log('0.50.0 untitled editor, selection, advance, session, section and EOF OK')
}
