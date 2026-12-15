const vscode = require('vscode')
exports.activate = async () => {
    const api = await vscode.extensions.getExtension('MariusYvard.matlab-free-vscode').activate()
    const session=api.createSession()
    try {
        await session.evaluate('value=6;')
        return await session.evaluate('answer=value*7')
    } finally {session.dispose()}
}
