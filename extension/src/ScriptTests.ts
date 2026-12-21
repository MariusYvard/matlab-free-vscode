import * as vscode from 'vscode'
import { promises as fs } from 'node:fs'
import { basename, isAbsolute, join, relative, sep } from 'node:path'
import { RustSession } from './RustSession'
import { projectResolver } from './RustTools'
import { mask, statements } from './CompatibilityScan'
import { functionTests, type TestStep, type FunctionTest } from './FunctionTests'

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
                let remaining=maxBytes
                const groups=new Map<string,vscode.TestItem[]>()
                for(const item of selected){
                    const key=item.uri!.toString()
                    if(!groups.has(key))groups.set(key,[])
                    groups.get(key)!.push(item)
                }
                for(const [key,items] of groups){
                    if(cancelled()){for(const item of items)run.skipped(item);continue}
                    const uri=items[0].uri!
                    const test=await readTest(uri,remaining).catch(()=>undefined)
                    if(test)remaining-=test.bytes
                    const safe=()=>workspace.isTrusted&&!workspace.textDocuments.some(doc=>doc.uri.toString()===key&&doc.isDirty)
                    type Failure={line:number,text:string}
                    type Case={item:vscode.TestItem,entry:FunctionTest,start:number,duration:number,errors:Failure[],budget:number}
                    const ready:Case[]=[]
                    for(const item of items){
                        if(cancelled()){run.skipped(item);continue}
                        const entry=test?.suite?.find(c=>item.id===key+'::'+c.name)??
                            (test?.line!==undefined&&item.id===key?{line:test.line,name:'',steps:[{line:0,code:test.source}]}:undefined)
                        if(!entry||!safe()){
                            run.errored(item,new vscode.TestMessage(local(
                                'Vérifiez le script enregistré et actualisez les tests.',
                                'Check the saved script and refresh tests.')))
                        }else if(entry.error){
                            const message=new vscode.TestMessage(entry.error)
                            message.location=new vscode.Location(uri,new vscode.Position(entry.line,0))
                            run.errored(item,message)
                        }else ready.push({item,entry,start:0,duration:0,errors:[],budget:16384})
                    }
                    if(!ready.length||!test)continue
                    const lineCount=test.source.split(/\r\n?|\n/).length
                    const shared=ready[0].entry.shared
                    // A normal case owns its engine. Only shared fixtures need
                    // one engine across the selection, with a reset per case.
                    for(const batch of shared?[ready]:ready.map(c=>[c])){
                        if(cancelled()||!safe()){for(const c of batch)run.skipped(c.item);continue}
                        const engine=new RustSession()
                        active.add(engine)
                        const stop=()=>engine.dispose()
                        const listeners=[token.onCancellationRequested(stop),run.token.onCancellationRequested(stop)]
                        const execute=async(c:Case,steps:TestStep[],phase:string):Promise<Failure|undefined>=>{
                            for(const {line,code,expectedId} of steps){
                                if(cancelled()||!safe())return
                                try{
                                    const report=await engine.project(code,projectResolver(uri))
                                    if(expectedId)return {line,text:phase+local('Erreur attendue absente','Expected error not thrown')+' · '+expectedId}
                                    if(report.text&&c.budget&&!cancelled()){
                                        const text=String(report.text).slice(0,c.budget).replace(/[\x00-\x08\x0b\x0c\x0e-\x1f\x7f-\x9f]/g,'')
                                        c.budget-=text.length
                                        run.appendOutput(text.replace(/\r\n?|\n/g,'\r\n')+'\r\n',undefined,c.item)
                                    }
                                }catch(error){
                                    if(expectedId&&(error as Error).message.startsWith('Ligne 1 — '+expectedId+' — '))continue
                                    const text=(error as Error).message.replace(/^Ligne (\d+) —/,(_,n)=>
                                        'Ligne '+(Number(n)+line)+' —')
                                    const location=/^Ligne (\d+) —/.exec(text)
                                    return {line:location?Number(location[1])-1:line,text:phase+text}
                                }
                            }
                        }
                        try{
                            let suiteFailure:Failure|undefined
                            for(const c of batch){
                                if(cancelled()||!safe())break
                                run.started(c.item)
                                c.start=Date.now()
                                if(shared&&c===batch[0])suiteFailure=await execute(c,shared.before,local('Préparation de suite','Suite setup')+' · ')
                                if(suiteFailure)c.errors.push(suiteFailure)
                                else{
                                    const stage=async(steps:TestStep[],phase:string)=>{
                                        const failure=await execute(c,steps,phase)
                                        if(failure)c.errors.push(failure)
                                    }
                                    if(shared)await stage([shared.restore],local('Restauration','Restore')+' · ')
                                    if(!c.errors.length){
                                        if(c.entry.setup)await stage(c.entry.setup,local('Préparation','Setup')+' · ')
                                        if(!c.errors.length)await stage(c.entry.steps!,'')
                                        if(c.entry.teardown)await stage(c.entry.teardown,local('Nettoyage','Teardown')+' · ')
                                    }
                                }
                                c.duration=Date.now()-c.start
                            }
                            if(shared&&!suiteFailure){
                                const last=batch[batch.length-1]
                                const failure=await execute(last,shared.after,local('Nettoyage de suite','Suite teardown')+' · ')
                                if(failure)for(const c of batch)c.errors.push(failure)
                                last.duration=Date.now()-last.start
                            }
                            for(const {item,errors,duration} of batch){
                                if(cancelled()||!safe()){run.skipped(item);continue}
                                if(!errors.length)run.passed(item,duration)
                                else{
                                    const message=new vscode.TestMessage(errors.map(f=>f.text).join('\n'))
                                    const firstLine=errors[0].line
                                    if(firstLine>=0&&firstLine<lineCount)
                                        message.location=new vscode.Location(uri,new vscode.Position(firstLine,0))
                                    run.failed(item,message,duration)
                                }
                            }
                        }finally{
                            for(const listener of listeners)listener.dispose()
                            engine.dispose()
                            active.delete(engine)
                        }
                    }
                }
            }finally{run.end()}
        },true)
}
