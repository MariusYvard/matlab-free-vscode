import * as vscode from 'vscode'
import { promises as fs } from 'node:fs'
import { basename, isAbsolute, join, relative, sep } from 'node:path'
import { RustSession } from './RustSession'
import { projectResolver } from './RustTools'
import { mask, statements } from './CompatibilityScan'
import { functionTests } from './FunctionTests'

const {workspace}=vscode
const local=(fr:string,en:string)=>vscode.env.language.startsWith('fr')?fr:en
const glob='**/{[Tt]est*,*[Tt]est}.[mM]'
const exclude='**/{.git,.hg,.svn,node_modules,target,slprj,codegen}/**'
const maxFiles=256, maxFile=256*1024, maxBytes=8*1024*1024

// A script is one test. Require a top-level assertion before any possible
// early return. Never treat a helper, class or function-based suite as a test.
export function assertionLine(source:string){
    let depth=0
    for(const {s,offset} of statements(mask(source))){
        if(/^(?:classdef|function|return)\b|^assert\s*=/.test(s))return
        if(/^(?:if|for|parfor|while|switch|try|spmd)\b/.test(s))depth++
        if(/^end\b/.test(s))depth=Math.max(0,depth-1)
        if(!depth && /^assert\s*\(/.test(s))return source.slice(0,offset).split(/\r\n?|\n/).length-1
    }
}

// Recheck the file and its parents at execution time as well as discovery.
// A stale TestItem must never be able to launch a file outside the workspace.
async function readTest(uri:vscode.Uri,budget:number){
    const root=workspace.getWorkspaceFolder(uri)?.uri
    if(!workspace.isTrusted||uri.scheme!=='file'||uri.authority||root?.scheme!=='file'||
        !/^(?:test.*|.*test)\.m$/i.test(basename(uri.fsPath)))return
    const name=relative(root.fsPath,uri.fsPath)
    if(!name||isAbsolute(name)||name.split(sep).includes('..'))return
    const expected=join(await fs.realpath(root.fsPath),name)
    if(relative(expected,await fs.realpath(uri.fsPath))!=='')return
    const stat=await fs.lstat(uri.fsPath)
    if(!stat.isFile()||stat.size>maxFile||stat.size>budget)return
    const bytes=await fs.readFile(uri.fsPath)
    if(bytes.length>maxFile||bytes.length>budget||bytes.includes(0))return
    const source=new TextDecoder('utf-8',{fatal:true}).decode(bytes)
    const suite=functionTests(source,basename(name).slice(0,-2),vscode.env.language.startsWith('fr'))
    return {source,bytes:bytes.length,line:suite?undefined:assertionLine(source),suite}
}

export function registerScriptTests(context:vscode.ExtensionContext){
    if(!workspace.isTrusted){
        context.subscriptions.push(workspace.onDidGrantWorkspaceTrust(()=>registerScriptTests(context)))
        return
    }
    const controller=vscode.tests.createTestController('matlab-free.scripts','MATLAB Free')
    const active=new Set<RustSession>()
    let generation=0,loaded=false,disposed=false
    context.subscriptions.push(controller,{dispose(){
        disposed=true
        for(const engine of active)engine.dispose()
    }})
    async function refresh(token?:vscode.CancellationToken){
        const id=++generation
        const stopped=()=>disposed||id!==generation||token?.isCancellationRequested||!workspace.isTrusted
        const found=await workspace.findFiles(glob,exclude,maxFiles+1,token)
        const items:vscode.TestItem[]=[]
        let remaining=maxBytes, partial=found.length>maxFiles
        files: for(const uri of found.slice(0,maxFiles)){
            if(stopped())return
            const test=await readTest(uri,remaining).catch(()=>undefined)
            if(!test){partial=true;continue}
            remaining-=test.bytes
            const cases=test.suite??(test.line===undefined?[]:[{line:test.line,name:''}])
            for(const entry of cases){
                if(items.length>=1024){partial=true;break files}
                const id=uri.toString()+(entry.name?'::'+entry.name:'')
                const label=workspace.asRelativePath(uri,true)+(entry.name?' › '+entry.name:'')
                const item=controller.createTestItem(id,label,uri)
                item.range=new vscode.Range(entry.line,0,entry.line,0)
                items.push(item)
            }
        }
        if(stopped())return
        controller.items.replace(items)
        loaded=true
        if(partial)vscode.window.setStatusBarMessage(local(
            'MATLAB Free · Découverte partielle, certains fichiers ont été ignorés.',
            'MATLAB Free · Partial test discovery, some files were skipped.'),7000)
    }
    controller.resolveHandler=item=>item?undefined:refresh()
    controller.refreshHandler=refresh
    context.subscriptions.push(workspace.onDidSaveTextDocument(doc=>{
        if(doc.languageId==='matlab')controller.invalidateTestResults()
    }),workspace.onDidChangeWorkspaceFolders(()=>{
        generation++
        loaded=false
        controller.items.replace([])
    }))
    controller.createRunProfile(local('Exécuter les scripts MATLAB','Run MATLAB scripts'),
        vscode.TestRunProfileKind.Run,async(request,token)=>{
            if(disposed||!workspace.isTrusted||token.isCancellationRequested)return
            if(!loaded)await refresh(token)
            if(disposed||!loaded||token.isCancellationRequested)return
            const include=request.include&&new Set(request.include.map(t=>t.id))
            const omit=new Set(request.exclude?.map(t=>t.id))
            const selected:vscode.TestItem[]=[]
            controller.items.forEach(item=>{
                if((!include||include.has(item.id))&&!omit.has(item.id))selected.push(item)
            })
            const run=controller.createTestRun(request)
            const cancelled=()=>disposed||token.isCancellationRequested||run.token.isCancellationRequested
            try{
                for(const item of selected)run.enqueued(item)
                let remaining=maxBytes,previous=''
                let test:Awaited<ReturnType<typeof readTest>>|undefined
                for(const item of selected){
                    if(cancelled()){run.skipped(item);continue}
                    const uri=item.uri!
                    run.started(item)
                    const start=Date.now()
                    const key=uri.toString()
                    if(previous!==key){
                        test=await readTest(uri,remaining).catch(()=>undefined)
                        if(test)remaining-=test.bytes
                        previous=key
                    }
                    if(cancelled()){run.skipped(item);continue}
                    const entry=test?.suite?.find(c=>item.id===key+'::'+c.name)
                    if(!test||(!entry&&(test.line===undefined||item.id!==key))||!workspace.isTrusted||
                        workspace.textDocuments.some(doc=>doc.uri.toString()===key&&doc.isDirty)){
                        run.errored(item,new vscode.TestMessage(local(
                            'Vérifiez le script enregistré et actualisez les tests.',
                            'Check the saved script and refresh tests.')))
                        continue
                    }
                    if(entry?.error){
                        const message=new vscode.TestMessage(entry.error)
                        message.location=new vscode.Location(uri,new vscode.Position(entry.line,0))
                        run.errored(item,message)
                        continue
                    }
                    const engine=new RustSession()
                    active.add(engine)
                    const stop=()=>engine.dispose()
                    const listeners=[token.onCancellationRequested(stop),run.token.onCancellationRequested(stop)]
                    const failures:string[]=[]
                    let firstLine:number|undefined,outputBudget=16384
                    const execute=async(steps:{line:number,code:string}[],phase:string)=>{
                        for(const {line,code} of steps){
                            if(cancelled()||!workspace.isTrusted)return
                            try{
                                const report=await engine.project(code,projectResolver(uri))
                                if(report.text&&outputBudget&&!cancelled()){
                                    const text=String(report.text).slice(0,outputBudget).replace(/[\x00-\x08\x0b\x0c\x0e-\x1f\x7f-\x9f]/g,'')
                                    outputBudget-=text.length
                                    run.appendOutput(text.replace(/\r\n?|\n/g,'\r\n')+'\r\n',undefined,item)
                                }
                            }catch(error){
                                const text=(error as Error).message.replace(/^Ligne (\d+) —/,(_,n)=>
                                    'Ligne '+(Number(n)+line)+' —')
                                const location=/^Ligne (\d+) —/.exec(text)
                                firstLine??=location?Number(location[1])-1:line
                                failures.push(phase+text)
                                return
                            }
                        }
                    }
                    try{
                        if(entry?.setup)await execute(entry.setup,local('Préparation','Setup')+' · ')
                        if(!failures.length)await execute(entry?.steps??[{line:0,code:test.source}],'')
                        if(entry?.teardown)await execute(entry.teardown,local('Nettoyage','Teardown')+' · ')
                        if(cancelled()||!workspace.isTrusted){run.skipped(item);continue}
                        if(!failures.length)run.passed(item,Date.now()-start)
                        else{
                            const message=new vscode.TestMessage(failures.join('\n'))
                            if(firstLine!==undefined&&firstLine>=0&&firstLine<test.source.split(/\r\n?|\n/).length)
                                message.location=new vscode.Location(uri,new vscode.Position(firstLine,0))
                            run.failed(item,message,Date.now()-start)
                        }
                    }finally{
                        for(const listener of listeners)listener.dispose()
                        engine.dispose()
                        active.delete(engine)
                    }
                }
            }finally{run.end()}
        },true)
}
