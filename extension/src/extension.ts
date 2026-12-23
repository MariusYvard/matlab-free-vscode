import { promises as fs } from 'node:fs'
import { randomUUID } from 'node:crypto'
import { join } from 'node:path'
import { registerScriptTests } from './ScriptTests'
import { registerDebugger } from './Debugger'
import { registerCompatibility } from './Compatibility'
import { BlockEditor,createDiagram,importDiagram,editorType } from './BlockEditor'
import * as vscode from 'vscode'
import { activatePackage, browse, unload, extensionApi } from './Addons'
import { registerLanguageTools } from './LanguageTools'
import { RustSession } from './RustSession'
import { RustTools,file } from './RustTools'

const { window, commands } = vscode

// Keep at most one small section per live document. A cursor movement
// within its bounds does not require re-reading the entire source.
const sections=new WeakMap<vscode.TextDocument,{version:number,start:number,end:number,text:string}>()
function currentSection(editor:vscode.TextEditor){
    const doc=editor.document,line=editor.selection.active.line
    const saved=sections.get(doc)
    if(saved&&saved.version===doc.version&&line>=saved.start&&line<saved.end)return saved.text
    const marker=/^\s*%%/
    let start=line,end=start+1
    while(start>0&&!marker.test(doc.lineAt(start).text))start--
    while(end<doc.lineCount&&!marker.test(doc.lineAt(end).text))end++
    const text=doc.getText(new vscode.Range(start,0,end-1,doc.lineAt(end-1).text.length)).replace(/\r\n?/g,'\n')
    if(text.length<=65536)sections.set(doc,{version:doc.version,start,end,text})
    return text
}

export async function activate(context: vscode.ExtensionContext) {
    RustSession.preferWasm = () => !vscode.workspace.isTrusted ||
        vscode.workspace.getConfiguration('matlabFree').get('engine') === 'wasm'
    RustSession.automatic = () => vscode.workspace.getConfiguration('matlabFree').get<string>('engine','auto') === 'auto'
    registerLanguageTools(context)
    registerCompatibility(context)
    registerDebugger(context)
    registerScriptTests(context)
    const rust = new RustTools()
    context.subscriptions.push(rust, window.registerCustomEditorProvider('matlab-free.files',rust))
    const status = window.createStatusBarItem(vscode.StatusBarAlignment.Right, 30)
    context.subscriptions.push(status)
    status.command = 'matlab-free.showOutput'
    const updateStatus = () => {
        status.text = '$(symbol-operator) MATLAB · Rust'
        if (window.activeTextEditor?.document.languageId === 'matlab') status.show()
        else status.hide()
    }
    context.subscriptions.push(window.onDidChangeActiveTextEditor(updateStatus))

    function register(name: string, handler: (uri?: vscode.Uri) => unknown) {
        context.subscriptions.push(commands.registerCommand('matlab-free.'+name, async uri => {
            try { return await handler(uri instanceof vscode.Uri ? uri : undefined) }
            catch (e) { void window.showErrorMessage('MATLAB Free · '+(e as Error).message) }
        }))
    }

    register('openFile', async uri => {
        const formats = ['m','ssc','mat','mlx','mdl','slx','fig','mlapp','mlappinstall','mltbx','p','mex','mexw64','mexa64','mexmaci64','mexmaca64']
        uri ??= (await window.showOpenDialog({canSelectMany:false, title:'Ouvrir dans MATLAB Free',
            filters:{'MATLAB, Simulink et Simscape':formats}}))?.[0]
        if(!uri)return
        const ext=uri.path.split('.').pop()!.toLowerCase()
        if(!formats.includes(ext))throw Error('Format non reconnu')
        if(ext==='m'||ext==='ssc'){
            // Resolve conflicting associations for this document only, on explicit request.
            const language=ext==='m'?'matlab':'simscape'
            let doc=await vscode.workspace.openTextDocument(uri)
            if(doc.languageId!==language)doc=await vscode.languages.setTextDocumentLanguage(doc,language)
            await window.showTextDocument(doc,{preview:false})
        }else if(ext==='p')await rust.showLibraryModel(vscode.workspace.asRelativePath(uri,false),new Uint8Array())
        else await commands.executeCommand('vscode.openWith',uri,'matlab-free.files')
    })

    register('runtime', async () => {
        const info = await rust.runtime()
        const label = info.engine === 'native' ? 'Rust natif' : info.engine === 'idle' ? 'Rust' : 'Rust WebAssembly'
        void window.showInformationMessage('MATLAB Free · ' + label + (info.reason ? ' · ' + info.reason : ''))
        return info
    })

    register('sequenceSections',()=>{
        const doc=window.activeTextEditor?.document
        if(doc?.languageId==='matlab')return rust.sequenceSections(doc.getText(),doc.uri)
    })

    register('parallelSections',()=>{
        const doc=window.activeTextEditor?.document
        if(doc?.languageId==='matlab')return rust.parallelSections(doc.getText())
    })

    // Keep the user's selection when execution fails or they edit or navigate
    // while the engine is busy. Rapid repeats must not execute a line twice.
    const advancing=new WeakSet<vscode.TextEditor>()
    register('runAndAdvance',async()=>{
        const editor=window.activeTextEditor
        if(!editor||editor.document.languageId!=='matlab'||advancing.has(editor)||editor.selections.length!==1)return
        const doc=editor.document,version=doc.version,selection=editor.selection
        const source=selection.isEmpty?doc.lineAt(selection.active.line).text:doc.getText(selection)
        const next=selection.end.line+Number(selection.isEmpty||selection.end.character!==0)
        advancing.add(editor)
        try{
            const result=source.trim()?await rust.run(source,doc.uri):undefined
            if(window.activeTextEditor===editor&&!doc.isClosed&&doc.version===version&&
                editor.selections.length===1&&editor.selection.anchor.isEqual(selection.anchor)&&
                editor.selection.active.isEqual(selection.active)&&next<doc.lineCount){
                const line=doc.lineAt(next)
                const cursor=new vscode.Position(next,line.firstNonWhitespaceCharacterIndex)
                editor.selection=new vscode.Selection(cursor,cursor)
                editor.revealRange(editor.selection,vscode.TextEditorRevealType.InCenterIfOutsideViewport)
            }
            return result
        }finally{advancing.delete(editor)}
    })
    register('functionHelp',()=>commands.executeCommand('editor.action.showHover'))

    for (const name of ['runFile','runSelection','runSection','runRust']) {
        register(name, async () => {
            const editor = window.activeTextEditor
            if (!editor || editor.document.languageId !== 'matlab') return
            const doc = editor.document
            const code = name === 'runSection' ? currentSection(editor) :
                name === 'runSelection' ? (editor.selection.isEmpty ?
                    doc.lineAt(editor.selection.active.line).text : doc.getText(editor.selection)) : doc.getText()
            if (!code.trim()) return
            return rust.run(code, doc.uri)
        })
    }

    context.subscriptions.push(window.registerCustomEditorProvider(editorType,new BlockEditor(),{webviewOptions:{retainContextWhenHidden:true}}))
    register('inspectBinary',async uri=>{
        uri??=(await window.showOpenDialog({canSelectMany:false,filters:{MATLAB:['p','mexw64','mexa64','mexmaci64','mexmaca64']}}))?.[0]
        if(uri)await rust.showLibraryModel(vscode.workspace.asRelativePath(uri,false),new Uint8Array())
    })
    register('previewApp',async uri=>{
        uri??=(await window.showOpenDialog({canSelectMany:false,filters:{Application:['m','mlapp']}}))?.[0]
        if(uri)await rust.showLibraryModel(vscode.workspace.asRelativePath(uri,false),await file(uri))
    })
    register('loadToolbox',()=>activatePackage())
    register('loadLibrary',()=>activatePackage(true))
    register('browseToolbox',async()=>{
        const model=await browse()
        if(model)await rust.showLibraryModel(model.name,model.data)
    })
    register('unloadToolbox',()=>{unload();window.setStatusBarMessage('Bibliothèque désactivée',4000)})
    register('newDiagram',()=>createDiagram())
    register('importDiagram',importDiagram)
    register('editDiagram',async uri=>{
        uri??=(await window.showOpenDialog({canSelectMany:false,filters:{'Diagramme MATLAB Free':['mdl']}}))?.[0]
        if(uri)await commands.executeCommand('vscode.openWith',uri,editorType)
    })
    register('importTable', uri => rust.importTable(uri))
    register('exportTable', () => rust.exportTable())
    register('openMat', uri => rust.load(uri))
    register('browseMat',async uri=>{
        uri??=(await window.showOpenDialog({canSelectMany:false,filters:{MAT:['mat']}}))?.[0]
        if(uri)await rust.browseMat(uri)
    })
    register('saveMat', () => rust.save())
    let saving=false
    for(const action of ['checkpoint','restoreCheckpoint','forgetCheckpoint']){
        register(action,async()=>{
            const tr=(en:string,fr:string)=>vscode.env.language.startsWith('fr')?fr:en
            const dir=context.storageUri
            if(!vscode.workspace.isTrusted||dir?.scheme!=='file')
                throw Error(tr('Open a trusted local workspace.','Ouvrez un espace de travail local approuvé.'))
            if(saving)throw Error(tr('Session storage in use.','Enregistrement de session en cours.'))
            const legacy=join(dir.fsPath,'numeric-session-v1.mat')
            const target=join(dir.fsPath,'session-v2.mfv')
            saving=true
            try{
                if(action==='checkpoint'){
                    const bytes=await rust.snapshot()
                    if(bytes.length<12||bytes.length>2097152)
                        throw Error(tr('Save 1–128 supported variables, including project objects, within the session limits.','Enregistrez de 1 à 128 variables prises en charge, objets du projet compris, dans les limites de session.'))
                    await fs.mkdir(dir.fsPath,{recursive:true})
                    const tmp=target+'.'+randomUUID()
                    try{
                        await fs.writeFile(tmp,bytes,{flag:'wx',mode:0o600})
                        await fs.rename(tmp,target)
                    }finally{await fs.unlink(tmp).catch(()=>{})}
                    window.setStatusBarMessage(tr('Session saved','Session enregistrée'),4000)
                }else if(action==='restoreCheckpoint'){
                    const handle=await fs.open(target,'r').catch(e=>{
                        if(e.code!=='ENOENT')throw e
                        return fs.open(legacy,'r')
                    })
                    try{
                        const bytes=Buffer.alloc(2097153)
                        let bytesRead=0
                        while(bytesRead<bytes.length){
                            const read=await handle.read(bytes,bytesRead,bytes.length-bytesRead,null)
                            if(!read.bytesRead)break
                            bytesRead+=read.bytesRead
                        }
                        if(bytesRead>2097152)throw Error('MFV_INVALID_CHECKPOINT')
                        await rust.restoreSnapshot(bytes.subarray(0,bytesRead))
                    }finally{await handle.close()}
                    window.setStatusBarMessage(tr('Session restored','Session restaurée'),4000)
                }else{
                    const yes=tr('Delete','Supprimer')
                    if(await window.showWarningMessage(tr('Delete all saved sessions for this workspace, including the legacy copy?','Supprimer les sessions enregistrées de cet espace, ancienne copie comprise ?'),{modal:true},yes)===yes)
                        await Promise.all([target,legacy].map(file=>fs.rm(file,{force:true})))
                }
            }catch(e){
                if((e as NodeJS.ErrnoException).code==='ENOENT')throw Error(tr('No saved session.','Aucune session enregistrée.'))
                if(String(e).includes('MFV_NOT_EMPTY'))throw Error(tr('Restore requires an empty session.','La restauration exige une session vide.'))
                throw e
            }finally{saving=false}
        })
    }
    register('extractMlx', uri => rust.extract(uri))
    register('rustVariables', () => rust.showVariables())
    register('showVariableExplorer', () => rust.showVariables())
    register('showOutput', () => rust.output.show())
    register('clearWorkspace', () => rust.run('clear'))
    register('interrupt', () => {
        const stopped=rust.interrupt()
        const fr=vscode.env.language.startsWith('fr')
        window.setStatusBarMessage(stopped
            ? (fr?'MATLAB · Interrompu, reprise au prochain calcul':'MATLAB · Interrupted, resume on next request')
            : (fr?'MATLAB · Aucun calcul interruptible':'MATLAB · No interruptible calculation'),3500)
        return stopped
    })
    register('restart', () => rust.restart())
    updateStatus()
    return extensionApi(context.subscriptions)
}
