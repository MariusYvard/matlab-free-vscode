// Pass as --extensionTestsPath, with a separate user-data-dir and extensions-dir.
const vscode = require('vscode')
const assert = require('node:assert/strict')

exports.run = async function () {
    const { workspace, window, commands } = vscode
    const doc = await workspace.openTextDocument({language:'matlab', content:
        '%% Test\nA = [3 1;1 2]; b = [9;8]; x = A\\b\n%% Deux\nr = norm(A*x-b)\nplot(x)'})
    const editor = await window.showTextDocument(doc)
    const result = await commands.executeCommand('matlab-free.runSection')
    assert.equal(result.text,'x =\n2\n3\n')
    editor.selection = new vscode.Selection(3,0,3,0)
    const second = await commands.executeCommand('matlab-free.runSelection')
    assert.equal(second.text,'r =\n0\n')
    const file = await commands.executeCommand('matlab-free.runFile')
    assert.deepEqual(file.plots[0].y,[2,3])
    const completion = await commands.executeCommand('vscode.executeCompletionItemProvider',doc.uri,new vscode.Position(0,0))
    assert.ok(completion.items.some(i=>i.label==='ode45'))
    assert.ok(completion.items.some(i=>i.label==='ode23tb'))
    const outline=await commands.executeCommand('vscode.executeDocumentSymbolProvider',doc.uri)
    assert.deepEqual(outline.map(s=>s.name),['Test','Deux'])
    await commands.executeCommand('matlab-free.clearWorkspace')

    await commands.executeCommand('workbench.action.revertAndCloseActiveEditor')
    const root = require('node:path').resolve(__dirname, '../../examples')
    for (const [file,expected] of [['science.m',/area =/],['filter.m',/power =\n100\n/],['measure.m',/^2\n/],['spectrum.m',/peak =\n5\n/],['mimo.m',/.*/],['calibration.m',/.*/],['raide.m',/.*/],['filtre.m',/.*/]]) {
        const sample = await workspace.openTextDocument(vscode.Uri.file(root + '/' + file))
        await window.showTextDocument(sample)
        const result = await commands.executeCommand('matlab-free.runRust')
        assert.match(result.text,expected)
        if (file==='mimo.m') assert.deepEqual(result.plots[3].layout,[2,2,4])
        if (file==='calibration.m') assert.equal(result.plots[0].intervals.lower.length,13)
        if (file==='science.m') {
            assert.deepEqual(result.plots.map(p=>p.kind),['plot','scatter','surf','mesh'])
            const panel = label=>window.tabGroups.all.flatMap(group=>group.tabs).some(tab=>tab.label===label)
            const expectPanel = async label=>{
                for(let i=0;i<50 && !panel(label);i++) await new Promise(resolve=>setTimeout(resolve,100))
                assert.ok(panel(label),'Missing panel '+label)
            }
            await expectPanel('Figures · Rust')
            await commands.executeCommand('matlab-free.showVariableExplorer')
            await expectPanel('Variables MATLAB')
        }
    }
    const api=await vscode.extensions.getExtension('MariusYvard.matlab-free-vscode').activate()
    assert.equal(api.apiVersion,1)
    assert.match((await api.evaluate('a=twice(3)',{twice:'function y=twice(x)\ny=2*x;\nend'})).text,/a =\n6/)
    await assert.rejects(api.evaluate('b=twice(3)'))
    const bytes=await workspace.fs.readFile(vscode.Uri.file(root+'/diagramme.mdl'))
    assert.ok((await api.readDiagram(bytes)).systems.length)
    assert.ok((await api.simulate(bytes,1,0.01)).traces.length)
    if(process.env.MFV_COMPANION){
        const companion=vscode.extensions.getExtension('local.matlab-probe')
        assert.ok(companion)
        assert.match((await companion.activate()).text,/answer =\n42/)
        console.log('VS Code extension host: companion OK')
    }
    const model = vscode.Uri.file(root + '/../examples/feedback.mdl')
    await commands.executeCommand('vscode.openWith',model,'matlab-free.files')
    assert.ok((await commands.getCommands()).includes('matlab-free.importDiagram'))
    const custom=()=>window.tabGroups.all.flatMap(g=>g.tabs).some(t=>t.input?.viewType==='matlab-free.files')
    for(let i=0;i<50 && !custom();i++) await new Promise(resolve=>setTimeout(resolve,100))
    assert.ok(custom(),'missing diagram editor')
    await commands.executeCommand('vscode.openWith',vscode.Uri.file(root+'/assembly.mdl'),'matlab-free.files')
    await commands.executeCommand('matlab-free.editDiagram',vscode.Uri.file(root+'/diagramme.mdl'))
    const builder=()=>window.tabGroups.all.flatMap(g=>g.tabs).some(t=>t.input?.viewType==='matlab-free.blocks')
    for(let i=0;i<50&&!builder();i++)await new Promise(resolve=>setTimeout(resolve,100))
    assert.ok(builder(),'missing block editor')
    const broken = await workspace.openTextDocument({language:'matlab', content:'if true\nx=(1;'})
    await window.showTextDocument(broken)
    const hasError=()=>vscode.languages.getDiagnostics(broken.uri).some(d=>d.source==='MATLAB Free' && /sans end/.test(d.message))
    for (let i=0;i<60 && !hasError();i++) await new Promise(resolve=>setTimeout(resolve,100))
    assert.ok(hasError(),'missing block diagnostic')
    await commands.executeCommand('workbench.action.revertAndCloseActiveEditor')
    console.log('VS Code extension host: section, selection, figure, local and sibling functions, FFT, masks and anonymous functions, science, MIMO, classes, custom block editor, diagnostics and completion OK')
}
