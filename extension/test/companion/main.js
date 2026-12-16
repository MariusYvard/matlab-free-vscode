const vscode = require('vscode')
exports.activate = async () => {
    const api = await vscode.extensions.getExtension('MariusYvard.matlab-free-vscode').activate()
    const session=api.createSession()
    try {
        await session.evaluate('value=6;')
        return {...await session.evaluate('answer=value*7'),createPanel:()=>
            vscode.window.createWebviewPanel('mfv.transport','MATLAB Free · test',vscode.ViewColumn.Active,
                {enableScripts:true,retainContextWhenHidden:true,localResourceRoots:[]})}
    } finally {session.dispose()}
}
