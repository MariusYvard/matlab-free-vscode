const vscode=require('vscode')
const path=require('node:path')
const fs=require('node:fs/promises')
const os=require('node:os')
const assert=require('node:assert/strict')
module.exports=async function(api,root){
    const {workspace,window,commands,Uri}=vscode
    // Use unique files in the OS temp directory. VS Code watches their parent while the host is active.
    const prefix='mfv-'+require('node:crypto').randomUUID()+'-'
    const text='%% Lecture\r\nsignalTest=1234;\r\ndisp(signalTest)\r\n'
    const session=api.createSession()
    const files=[]
    async function file(name,data){
        const full=path.join(os.tmpdir(),prefix+name)
        await fs.writeFile(full,data,{flag:'wx'})
        const uri=Uri.file(full)
        files.push([uri,Buffer.from(data)])
        return uri
    }
    const tabs=()=>window.tabGroups.all.flatMap(g=>g.tabs)
    try{
        const script=await file('mesures été.m',text)
        const comp=await file('boitier.ssc',await fs.readFile(path.join(root,'extensions/Insulation.ssc')))
        for(const [uri,id] of [[script,'matlab'],[comp,'simscape']]){
            await commands.executeCommand('vscode.open',uri)
            const doc=await workspace.openTextDocument(uri)
            assert.equal(doc.languageId,id)
            assert.equal(doc.isDirty,false)
            if(id==='matlab'){
                assert.equal(doc.getText(),text)
                await vscode.languages.setTextDocumentLanguage(doc,'plaintext')
                await commands.executeCommand('matlab-free.openFile',uri)
                assert.equal(window.activeTextEditor.document.languageId,'matlab')
                assert.equal(window.activeTextEditor.document.getText(),text)
                assert.equal((await commands.executeCommand('matlab-free.runFile')).text,'1234\n')
            }
        }
        await session.evaluate('samples=[1 2;3 4];')
        const mat=await file('essai.mat',await session.saveMat())
        const model=await file('boucle.mdl',await fs.readFile(path.join(root,'raide.mdl')))
        for(const uri of [mat,model]){
            await commands.executeCommand('vscode.open',uri)
            const opened=()=>tabs().some(t=>t.input?.viewType==='matlab-free.files'&&t.input.uri.toString()===uri.toString())
            for(let i=0;i<50&&!opened();i++)await new Promise(resolve=>setTimeout(resolve,100))
            assert.ok(opened(),uri.toString())
        }
        for(const [uri,bytes] of files)assert.deepEqual(await fs.readFile(uri.fsPath),bytes)
    }finally{
        session.dispose()
        for(const [uri] of files){
            for(const tab of tabs().filter(t=>t.input?.uri?.toString()===uri.toString()))await window.tabGroups.close(tab)
            await fs.unlink(uri.fsPath)
        }
    }
    console.log('MFV_FILES .m .ssc .mat .mdl automatic + explicit language override, execution and byte preservation OK')
}
