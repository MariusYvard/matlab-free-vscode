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
    await commands.executeCommand('matlab-free.clearWorkspace')
    console.log('VS Code extension host: section, persistent selection, file and figure OK')
    await commands.executeCommand('workbench.action.revertAndCloseActiveEditor')
}
