const vscode = require('vscode')
exports.activate = async () => {
    const api = await vscode.extensions.getExtension('MariusYvard.matlab-free-vscode').activate()
    return api.evaluate('answer=6*7')
}
