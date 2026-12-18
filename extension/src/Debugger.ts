import { packPlots, readFigures, isFigureFrame } from './PlotFrame'
import * as vscode from 'vscode'
import { basename, isAbsolute, resolve } from 'node:path'
import { RustSession } from './RustSession'
import { scanLine } from './MatlabFormat'
import type { WorkspaceVar } from './VariableExplorerPanel'
import { projectResolver, showFigures } from './RustTools'

type Step = {line:number, code:string}
type Request = {seq:number,command:string,arguments?:any}
const local=(fr:string,en:string)=>vscode.env.language.startsWith('fr')?fr:en

// The Rust interpreter owns control flow. Only pause at complete script
// boundaries. Never execute a prefix twice to reconstruct a workspace.
export function plan(source:string):{steps:Step[],functions:string}{
    if(source.length>1024*1024)throw Error(local('Script trop volumineux','Script too large'))
    const lines=source.replace(/^\uFEFF/,'').split(/\r?\n/)
    const steps:Step[]=[], nesting:string[]=[]
    let blocks=0, comment=0, more=false, start=-1
    let functions=-1
    for(let i=0;i<lines.length;i++){
        const s=lines[i].trim()
        if(s==='%{'){comment++;continue}
        if(comment){if(s==='%}')comment--;continue}
        if(!s||s.startsWith('%'))continue
        const part=scanLine(s,nesting,more)
        more=part.more
        const bad=()=>Error(local('Débogage de script non pris en charge à la ligne ','Unsupported script debugging at line ')+(i+1))
        if(part.invalid||s.startsWith('!'))throw bad()
        if(start===-1)start=i
        // Keep trailing local functions together and pass their definitions
        // to Rust with each step. No body is replayed unless the script calls it.
        for(const [index,word] of part.statements.entries()){
            if(word==='function'){
                if(blocks||index||start!==i)throw bad()
                if(functions<0)functions=i
                blocks++
                continue
            }
            if(functions>=0&&!blocks)throw bad()
            if(['classdef','parfor','spmd'].includes(word)||(word==='return'&&functions<0))throw bad()
            if(['if','switch','try','for','while'].includes(word))blocks++
            if(word==='end'&&--blocks<0)throw bad()
        }
        if(!more&&!nesting.length&&!blocks){
            if(functions<0)steps.push({line:start+1,code:lines.slice(start,i+1).join('\n')})
            start=-1
        }
    }
    if(start>=0||comment||!steps.length)throw Error(local('Script vide ou incomplet','Empty or incomplete script'))
    return {steps,functions:functions<0?'':'\n'+lines.slice(functions).join('\n')}
}

export class ScriptDebugger implements vscode.DebugAdapter {
    private readonly messages=new vscode.EventEmitter<vscode.DebugProtocolMessage>()
    readonly onDidSendMessage=this.messages.event
    private readonly engine=new RustSession(true)
    private seq=0
    private steps:Step[]=[]
    private definitions=''
    private pc=0
    private file?:vscode.TextDocument
    private version=0
    private state:'starting'|'stopped'|'running'|'ended'='starting'
    private lines=new Set<number>()
    private configured=false
    private stopOnEntry=true
    private pause=false
    private failed=false
    private vars:WorkspaceVar[]=[]
    private previews=new Map<string,Promise<string>>()
    private panel?:vscode.WebviewPanel
    private send(data:object){this.messages.fire({seq:++this.seq,...data})}
    private event(event:string,body?:object){this.send({type:'event',event,body})}
    private get location(){
        return {source:{name:basename(this.file!.fileName),path:this.file!.fileName},
            line:this.steps[this.pc]?.line??1,column:1}
    }
    private stop(reason:string,description?:string){
        this.state='stopped'
        this.event('stopped',{reason,description,threadId:1,allThreadsStopped:true})
    }
    private finish(){
        if(this.state==='ended')return
        this.state='ended'
        this.engine.dispose()
        this.event('terminated')
    }
    dispose(){this.finish();this.messages.dispose()}

    private async launch(program:string){
        if(!vscode.workspace.isTrusted||!isAbsolute(program)||!(/\.m$/i.test(program)))
            throw Error(local('Ouvrez un script .m local dans un dossier de confiance','Open a local .m script in a trusted folder'))
        const uri=vscode.Uri.file(program)
        this.file=await vscode.workspace.openTextDocument(uri)
        this.version=this.file.version
        const {steps,functions}=plan(this.file.getText())
        this.steps=steps
        this.definitions=functions
    }

    private async preview(v:WorkspaceVar):Promise<string>{
        const label=v.size+' '+v.class
        if(!['double','complex double'].includes(v.class)||v.bytes>4096||!v.bytes)return label
        if(!this.previews.has(v.name)){
            this.previews.set(v.name,this.engine.getMatrix(v.name).then(m=>{
                const cell=(i:number)=>String(m.real[i])+(m.imag?((m.imag[i]<0?'':'+')+m.imag[i]+'i'):'')
                if(m.real.length===1)return cell(0)
                const rows=[]
                for(let r=0;r<Math.min(4,m.rows);r++){
                    const row=[]
                    for(let c=0;c<Math.min(6,m.cols);c++)row.push(cell(r+m.rows*c))
                    rows.push(row.join(' ')+(m.cols>6?' …':''))
                }
                return '['+rows.join('; ')+(m.rows>4?'; …':'')+']  '+label
            }).catch(()=>label))
        }
        return this.previews.get(v.name)!
    }

    private async run(once:boolean){
        this.state='running'
        this.pause=false
        try{
            while(this.pc<this.steps.length){
                if(this.file!.isClosed||this.version!==this.file!.version)
                    throw Error(local('Script modifié ou fermé. Relancez le débogage.','Script edited or closed. Restart debugging.'))
                const step=this.steps[this.pc]
                const result=await this.engine.project(step.code+this.definitions,projectResolver(this.file!.uri),true)
                if(this.ended())return
                const {report,packet}=isFigureFrame(result)?readFigures(result):{report:result,packet:undefined}
                this.previews.clear()
                this.vars=report.vars
                if(report.text)this.event('output',{category:'stdout',output:report.text,...this.location})
                if(packet||report.plots?.length){
                    if(!this.panel){
                        this.panel=vscode.window.createWebviewPanel('mfvRustPlot','MATLAB Free · Debug',
                            {viewColumn:vscode.ViewColumn.Beside,preserveFocus:true},{localResourceRoots:[]})
                        this.panel.onDidDispose(()=>{this.panel=undefined})
                    }
                    showFigures(this.panel,packet??packPlots(report.plots),basename(this.file!.fileName))
                }
                this.pc++
                if(this.pc===this.steps.length)break
                if(this.lines.has(this.steps[this.pc].line))return this.stop('breakpoint')
                if(once||this.pause)return this.stop(once?'step':'pause')
                if(this.pc%16===0)await new Promise<void>(r=>setImmediate(r))
                if(this.ended())return
            }
            this.finish()
        }catch(e){
            if(this.ended())return
            this.failed=true
            const message=(e as Error).message
            this.event('output',{category:'stderr',output:message+'\n',...this.location})
            this.stop('exception',message)
        }
    }
    private ended(){return this.state==='ended'}
    async handleMessage(req:Request) {
        const a=req.arguments??{}
        const reply=(body:object={},message?:string)=>this.send({type:'response',request_seq:req.seq,
            command:req.command,success:!message,message,body})
        try{
            switch(req.command){
                case 'initialize':
                    return reply({supportsConfigurationDoneRequest:true,supportsTerminateRequest:true,
                        supportsEvaluateForHovers:true})
                case 'launch':
                    await this.launch(a.program)
                    if(this.ended())return
                    this.stopOnEntry=a.stopOnEntry!==false
                    reply()
                    return this.event('initialized')
                case 'setBreakpoints':{
                    const file=a.source?.path
                    const match=file&&this.file&&resolve(file)===resolve(this.file.fileName)
                    const available=new Set(match?this.steps.map(s=>s.line):[])
                    if(match)this.lines.clear()
                    return reply({breakpoints:(a.breakpoints??[]).map((b:any)=>{
                        const verified=available.has(b.line)&&!b.condition&&!b.hitCondition&&!b.logMessage
                        if(verified)this.lines.add(b.line)
                        return {line:b.line,verified,message:verified?undefined:local(
                            'Choisissez le début d’une instruction du script, sans condition.',
                            'Choose the start of a script statement without a condition.')}
                    })})
                }
                case 'setExceptionBreakpoints':return reply({breakpoints:[]})
                case 'configurationDone':
                    reply()
                    if(!this.configured&&!this.ended()){
                        this.configured=true
                        if(this.stopOnEntry)this.stop('entry')
                        else if(this.lines.has(this.steps[0].line))this.stop('breakpoint')
                        else void this.run(false)
                    }
                    return
                case 'threads':return reply({threads:[{id:1,name:'MATLAB Free'}]})
                case 'stackTrace':{
                    const frames=this.state==='stopped'?[{id:1,name:basename(this.file!.fileName),...this.location}]:[]
                    return reply({stackFrames:frames.slice(a.startFrame??0),totalFrames:frames.length})
                }
                case 'scopes':return reply({scopes:[{name:local('Variables du script','Script variables'),
                    variablesReference:1,expensive:false,namedVariables:this.vars.length}]})
                case 'variables':{
                    if(this.state!=='stopped'||a.variablesReference!==1)return reply({variables:[]})
                    const start=a.start??0, vars=this.vars.slice(start,a.count?start+a.count:undefined)
                    const variables=await Promise.all(vars.map(async(v,i)=>({
                        name:v.name,type:v.class,value:i<64?await this.preview(v):v.size+' '+v.class,
                        variablesReference:0,evaluateName:v.name
                    })))
                    return reply({variables})
                }
                case 'evaluate':{
                    const v=this.vars.find(v=>v.name===a.expression?.trim())
                    if(!v||this.state!=='stopped')throw Error(local('Indiquez un nom de variable du script.','Enter a script variable name.'))
                    return reply({result:await this.preview(v),type:v.class,variablesReference:0})
                }
                case 'pause':this.pause=true;return reply()
                case 'next':case 'continue':case 'stepIn':case 'stepOut':
                    if(this.state!=='stopped')throw Error(local('Aucun arrêt actif','Not paused'))
                    reply({allThreadsContinued:true})
                    if(this.failed)return this.finish()
                    return this.run(req.command==='next'||req.command==='stepIn')
                case 'disconnect':case 'terminate':reply();return this.finish()
                default:throw Error(local('Commande non prise en charge','Unsupported request'))
            }
        }catch(e){
            reply({},(e as Error).message)
            if(req.command==='launch')this.finish()
        }
    }
}

export function registerDebugger(context:vscode.ExtensionContext){
    const type='matlab-free'
    const config=(program:string)=>({type,name:'MATLAB Free',request:'launch',program,stopOnEntry:true})
    context.subscriptions.push(
        vscode.debug.registerDebugAdapterDescriptorFactory(type,{
            createDebugAdapterDescriptor:()=>new vscode.DebugAdapterInlineImplementation(new ScriptDebugger())
        }),
        vscode.debug.registerDebugConfigurationProvider(type,{
            resolveDebugConfiguration(_folder,c){
                const doc=vscode.window.activeTextEditor?.document
                if(!c.type&&doc?.languageId==='matlab')return config(doc.fileName)
                return c
            }
        }),
        vscode.commands.registerCommand('matlab-free.debugFile',async()=>{
            const doc=vscode.window.activeTextEditor?.document
            if(!doc||doc.uri.scheme!=='file'||doc.languageId!=='matlab')
                return vscode.window.showWarningMessage(local('Ouvrez un fichier .m enregistré.','Open a saved .m file.'))
            if(doc.isDirty&&!await doc.save())return
            return vscode.debug.startDebugging(vscode.workspace.getWorkspaceFolder(doc.uri),config(doc.fileName))
        }))
}
