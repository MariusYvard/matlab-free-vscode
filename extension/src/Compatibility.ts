import {baseline} from './Baseline066'
import {Dependencies} from './Dependencies'
import * as vscode from 'vscode'
import {searchDirs} from './ProjectPath'
import {compiledFile,toolboxNames} from './Addons'
import {functions} from './LanguageTools'
import {analyzeCompatibility,warning} from './CompatibilityScan'

const {workspace,window,Uri,FileType}=vscode
const MB=1024*1024
const ignored=new Set(['.git','.hg','.svn','node_modules','target','slprj','codegen'])
const binary=/^([a-zA-Z]\w*)\.(?:p|mex(?:w64|a64|maci64|maca64)?)$/i
const script=/^(.+)\.m$/i

export function registerCompatibility(context:vscode.ExtensionContext){
    const diagnostics=vscode.languages.createDiagnosticCollection('matlab-free.compatibility')
    const fr=vscode.env.language.toLowerCase().startsWith('fr')
    const t=(a:string,b:string)=>fr?a:b
    const title='MATLAB Free · '+t('Compatibilité','Compatibility')
    let output:vscode.OutputChannel|undefined
    // C4 is attached to one archived call, never to a whole project or function.
    context.subscriptions.push(vscode.commands.registerCommand('matlab-free.signatures',async()=>{
        const items=baseline.map(([label,shape,kind,line])=>({
            label,description:kind+' · '+shape,detail:line+' · MATLAB R2025b · 0.65.0 R3'
        }))
        const pick=await window.showQuickPick(items,{
            title:t('Appels comparés à MATLAB · référence 0.65 R3','MATLAB comparisons · 0.65 R3 baseline'),
            placeHolder:t('Rechercher puis ouvrir un exemple sans l’exécuter','Search and open an example without running it'),
            matchOnDescription:true,matchOnDetail:true
        })
        if(!pick)return
        const doc=await workspace.openTextDocument({language:'matlab',
            content:['% '+pick.detail,'% '+pick.description,'% '+t('Seul cet appel a été comparé.','Only this call was compared.'),pick.label].join('\n')})
        await window.showTextDocument(doc,{preview:true})
    }))
    let generation=0
    const invalidate=(uri:vscode.Uri)=>{
        if(script.test(uri.path)||uri.scheme==='untitled')generation++
        diagnostics.delete(uri)
    }
    context.subscriptions.push(diagnostics,
        workspace.onDidChangeTextDocument(e=>{if(e.contentChanges.length)invalidate(e.document.uri)}),
        workspace.onDidDeleteFiles(e=>e.files.forEach(invalidate)),
        workspace.onDidRenameFiles(e=>e.files.forEach(f=>invalidate(f.oldUri))))

    async function run(folder:boolean,requested?:vscode.Uri){
        const id=++generation
        const active=window.activeTextEditor?.document
        const explicit=requested instanceof Uri?requested:undefined
        let target=explicit??active?.uri
        if(folder&&!explicit){
            target=(target&&workspace.getWorkspaceFolder(target)?.uri)??workspace.workspaceFolders?.[0]?.uri
            if(!target)target=(await window.showOpenDialog({canSelectFiles:false,canSelectFolders:true,canSelectMany:false}))?.[0]
            if(!target)return
        }
        if(!target||(!folder&&!script.test(target.path)&&!(target===active?.uri&&active.languageId==='matlab'))){
            void window.showWarningMessage(t('Sélectionnez un fichier MATLAB .m.','Choose a MATLAB .m file.'))
            return
        }
        const root=target
        if(folder&&explicit&&(await workspace.fs.stat(target)).type!==FileType.Directory){
            throw Error(t('Sélectionnez un dossier.','Select a folder.'))
        }
        const stats={files:0,warnings:0,unresolved:0,skipped:0,truncated:false}
        const lines:string[]=[]
        const dependencies=new Dependencies(fr)
        const label=(uri:vscode.Uri)=>workspace.asRelativePath(uri).replace(/[\r\n]/g,' ')
        const skip=(uri:vscode.Uri,why:string)=>{
            stats.skipped++
            lines.push(label(uri)+' · '+why)
        }
        return window.withProgress({location:vscode.ProgressLocation.Notification,title,cancellable:true},async(progress,token)=>{
            const stopped=()=>id!==generation||token.isCancellationRequested
            const batch:[vscode.Uri,vscode.Diagnostic[]][]=[]
            const paths=new Map<string,string[]>()
            const pending:{name:string,diag:vscode.Diagnostic,index:number}[]=[]
            const configured=new Map<string,string[]>()
            const queue=[folder||root.scheme==='untitled'?root:Uri.joinPath(root,'..')]
            let bytes=0, remaining=500, entries=0
            for(let d=0;d<queue.length;d++){
                if(stopped())return
                const dir=queue[d]
                const names=new Set([...functions,...toolboxNames()])
                const project=new Map<string,string>()
                const binaries=new Map<string,string>()
                const files:vscode.Uri[]=folder?[]:[root]
                if(root.scheme!=='untitled'){
                    try{
                        for(const [name,type] of await workspace.fs.readDirectory(dir)){
                            if(++entries>20000){stats.truncated=true;break}
                            if(type===FileType.Directory&&folder&&!ignored.has(name)){
                                if(queue.length<512)queue.push(Uri.joinPath(dir,name))
                                else stats.truncated=true
                            }
                            if(type!==FileType.File)continue // Never traverse symbolic links.
                            const m=script.exec(name),b=binary.exec(name)
                            if(m){
                                names.add(m[1])
                                project.set(m[1],label(Uri.joinPath(dir,name)))
                                if(folder){
                                    const path=Uri.joinPath(dir,name)
                                    files.push(path)
                                    const found=paths.get(m[1])??[]
                                    if(found.length<3)found.push(label(path))
                                    paths.set(m[1],found)
                                }
                            }else if(b)binaries.set(b[1],name)
                        }
                    }catch{
                        if(folder)skip(dir,t('Dossier inaccessible','Cannot read folder'))
                        else stats.truncated=true
                    }
                }
                if(files.length){
                    for(const extra of await searchDirs(files[0])){
                        if(stopped())return
                        const key=extra.toString()
                        if(!configured.has(key)){
                            try{
                                const entries=await workspace.fs.readDirectory(extra)
                                if(entries.length>4096)stats.truncated=true
                                configured.set(key,entries.slice(0,4096).flatMap(([name,type])=>
                                    type===FileType.File&&script.test(name)?[name.slice(0,-2)]:[]))
                            }catch{stats.truncated=true;configured.set(key,[])}
                        }
                        for(const name of configured.get(key)!){
                            names.add(name)
                            if(!project.has(name))project.set(name,label(Uri.joinPath(extra,name+'.m')))
                        }
                    }
                }
                for(const uri of files){
                    if(stopped())return
                    if(stats.files+stats.skipped>=256||bytes>=8*MB||!remaining){
                        stats.truncated=true
                        break
                    }
                    const key=uri.toString()
                    const doc=workspace.textDocuments.find(e=>e.uri.toString()===key)
                    let text:string
                    try{
                        if(doc)text=doc.getText()
                        else{
                            const stat=await workspace.fs.stat(uri)
                            if(stat.type!==FileType.File||stat.size>MB){
                                skip(uri,t('Plus de 1 Mio ou fichier spécial','Over 1 MiB or special file'))
                                continue
                            }
                            text=new TextDecoder('utf-8',{fatal:true}).decode(await workspace.fs.readFile(uri))
                        }
                    }catch{
                        skip(uri,t('Lecture UTF-8 impossible','Cannot read as UTF-8'))
                        continue
                    }
                    const size=Buffer.byteLength(text)
                    if(size>MB||text.includes('\0')){
                        skip(uri,t('Taille ou encodage non pris en charge','Unsupported size or encoding'))
                        continue
                    }
                    if(bytes+size>8*MB){stats.truncated=true;break}
                    bytes+=size
                    const n=++stats.files
                    progress.report({message:String(n)})
                    const limit=Math.min(100,remaining)
                    const from=label(uri)
                    const onCall=(name:string)=>dependencies.observe(from,name,names.has(name),project.get(name))
                    const results=analyzeCompatibility(text,{names,binaries,compiled:compiledFile,onCall},fr,limit+1)
                    if(results.length>limit){stats.truncated=true;results.length=limit}
                    remaining-=results.length
                    const messages:vscode.Diagnostic[]=[]
                    let line=0, start=0, cursor=0
                    for(const finding of results){
                        while(cursor<finding.start){
                            const c=text[cursor++]
                            if(c==='\r'&&text[cursor]==='\n')cursor++
                            if(c==='\n'||c==='\r'){line++;start=cursor}
                        }
                        const col=finding.start-start
                        const warn=warning(finding)
                        if(warn)stats.warnings++
                        else stats.unresolved++
                        const range=new vscode.Range(line,col,line,col+finding.length)
                        const diag=new vscode.Diagnostic(range,finding.message,
                            warn?vscode.DiagnosticSeverity.Warning:vscode.DiagnosticSeverity.Information)
                        diag.source='MATLAB Free · 0.48'
                        diag.code=finding.code
                        if(folder&&finding.code==='MFV_UNKNOWN'){
                            pending.push({name:text.slice(finding.start,finding.start+finding.length),diag,index:lines.length})
                        }
                        messages.push(diag)
                        lines.push(label(uri)+'('+ (line+1)+','+(col+1)+') · '+finding.code+' · '+finding.message)
                    }
                    batch.push([uri,messages])
                    if(n%8===0)await new Promise<void>(resolve=>setImmediate(resolve))
                }
                if(entries>20000||stats.files+stats.skipped>=256||bytes>=8*MB||!remaining){
                    if(d+1<queue.length)stats.truncated=true
                    break
                }
            }
            if(stopped())return
            for(const {name,diag,index} of pending){
                const found=paths.get(name)
                if(!found)continue
                const hint=t(' Fichiers possibles hors chemin, vérifiez matlabFree.sourceFolders. ',
                    ' Possible files outside search path, check matlabFree.sourceFolders. ')+found.join(' · ')
                diag.message+=hint
                lines[index]+=hint
            }
            diagnostics.clear()
            diagnostics.set(batch)
            if(!output){
                output=window.createOutputChannel(title)
                context.subscriptions.push(output)
            }
            if(dependencies.truncated)stats.truncated=true
            const {files,warnings,unresolved,skipped,truncated}=stats
            output.clear()
            output.appendLine(title+' · '+label(root))
            output.appendLine(t(
                files+' fichiers analysés · '+warnings+' avertissements · '+unresolved+' points à vérifier · '+skipped+' éléments ignorés',
                files+' files checked · '+warnings+' warnings · '+unresolved+' to review · '+skipped+' skipped'))
            if(truncated)output.appendLine(t('Analyse partielle. Réduisez le périmètre et relancez.',
                'Partial scan. Narrow the scope and rerun.'))
            output.appendLine(t('Analyse statique sans exécution. Consultez le panneau Problèmes pour accéder aux lignes. Aucun résultat ne garantit la compatibilité.',
                'Static scan only. Use Problems to navigate to a line. No result guarantees compatibility.'))
            if(lines.length)output.appendLine(lines.join('\n'))
            for(const line of dependencies.summary())output.appendLine(line)
            output.show(true)
            return stats
        })
    }
    for(const mode of ['File','Folder']){
        context.subscriptions.push(vscode.commands.registerCommand('matlab-free.analyze'+mode,async uri=>{
            try{return await run(mode==='Folder',uri)}
            catch(e){void window.showErrorMessage(title+' · '+(e as Error).message)}
        }))
    }
}
