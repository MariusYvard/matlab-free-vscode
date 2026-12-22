import { packPlots, readFigures, isFigureFrame } from './PlotFrame'
import * as vscode from 'vscode'
import { basename, isAbsolute, resolve } from 'node:path'
import { randomUUID } from 'node:crypto'
import { RustSession } from './RustSession'
import { scanLine } from './MatlabFormat'
import { lower, type Step, type Unit } from './DebugFlow'
import type { WorkspaceVar } from './VariableExplorerPanel'
import { projectResolver, showFigures } from './RustTools'
import { assignment, directCall, localFunction, type Procedure } from './DebugFunctions'
import { mask } from './CompatibilityScan'
import { projectIdentifier, readSource } from './ProjectPath'
import { breakpoint, type Breakpoint, type Read } from './DebugCondition'
import { maxEditCells, parseCellNumber } from './MatrixWindow'

const inspectionBudget=4*1024*1024
const expandable=(v:WorkspaceVar)=>['double','complex double'].includes(v.class)&&
    /^\d+ × \d+$/.test(v.size)&&v.size!=='1 × 1'&&v.bytes>0&&v.bytes<=inspectionBudget

type Range = {real:Float64Array,imag?:Float64Array,index:number}
type Request = {seq:number,command:string,arguments?:any}
const local=(fr:string,en:string)=>vscode.env.language.startsWith('fr')?fr:en

// Find complete Rust units first. The debugger may then expose more stops
// within a supported unit, without replaying a previously executed prefix.
export function plan(source:string, locals?:Map<string,Procedure>):{steps:Step[],functions:string}{
    if(source.length>1024*1024)throw Error(local('Script trop volumineux','Script too large'))
    const lines=source.replace(/^\uFEFF/,'').split(/\r?\n/)
    const steps:Step[]=[], nesting:string[]=[]
    let units:Unit[]=[], words:string[]=[], first=-1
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
        if(first===-1)first=i
        words.push(...part.statements)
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
        if(!more&&!nesting.length){
            if(functions<0)units.push({line:first+1,code:lines.slice(first,i+1).join('\n'),words})
            first=-1
            words=[]
            if(blocks)continue
            if(functions<0){
                const code=lines.slice(start,i+1).join('\n')
                const split=units.length>1&&lower(units,steps.length,code)
                if(split)for(const step of split)steps.push(step)
                else steps.push({line:start+1,code})
                units=[]
            }else if(locals){
                const fn=localFunction(lines,start,i,plan)
                if(fn)locals.set(fn.name,fn)
            }
            start=-1
        }
    }
    if(start>=0||comment||!steps.length)throw Error(local('Script vide ou incomplet','Empty or incomplete script'))
    return {steps,functions:functions<0?'':'\n'+lines.slice(functions).join('\n')}
}

type Sibling={doc:vscode.TextDocument,version:number,fn:Procedure}
// A paused caller retains its own Rust workspace, loop state and previews.
class Frame {
    readonly engine=new RustSession(true)
    vars:WorkspaceVar[]=[]
    previews=new Map<string,Promise<string>>()
    pc=0
    ranges=new Map<number,Range>()
    turns=new Map<number,number>()
    constructor(readonly id:number,public steps:Step[]=[],readonly fn?:Procedure,readonly targets?:string[],
        readonly sibling?:Sibling){}
}

export class ScriptDebugger implements vscode.DebugAdapter {
    private readonly messages=new vscode.EventEmitter<vscode.DebugProtocolMessage>()
    readonly onDidSendMessage=this.messages.event
    private seq=0
    private readonly frames=[new Frame(1)]
    private lastFrame=1
    private readonly locals=new Map<string,Procedure>()
    private readonly innerLines=new Set<number>()
    private innerBreak=false
    private readonly siblingLines=new Map<string,Map<number,Breakpoint>>()
    private get inside(){return this.innerBreak||this.siblingLines.size>0}
    private get breakpoints(){
        return this.current.sibling?this.siblingLines.get(resolve(this.current.sibling.doc.fileName)):this.lines
    }
    private get current(){return this.frames[this.frames.length-1]}
    private get engine(){return this.current.engine}
    private get steps(){return this.current.steps}
    private get pc(){return this.current.pc}
    private set pc(value:number){this.current.pc=value}
    private get ranges(){return this.current.ranges}
    private get turns(){return this.current.turns}
    private definitions=''
    private executed=0
    private file?:vscode.TextDocument
    private version=0
    private state:'starting'|'stopped'|'running'|'ended'='starting'
    private lines=new Map<number,Breakpoint>()
    private configured=false
    private stopOnEntry=true
    private pause=false
    private failed=false
    private exception?:string
    private reference=1000000
    private editing=false
    private revision=0
    private invalidation=false
    private readonly children=new Map<number,{frame:Frame,v:WorkspaceVar}>()
    private readonly references=new Map<WorkspaceVar,number>()
    private panel?:vscode.WebviewPanel
    private disposed=false
    private send(data:object){if(!this.disposed)this.messages.fire({seq:++this.seq,...data})}
    private event(event:string,body?:object){this.send({type:'event',event,body})}
    private where(frame:Frame){
        const doc=frame.sibling?.doc??this.file!
        return {source:{name:basename(doc.fileName),path:doc.fileName},
            line:frame.steps[Math.min(frame.pc,frame.steps.length-1)]?.line??1,column:1}
    }
    private get location(){return this.where(this.current)}
    private referenceFor(frame:Frame,v:WorkspaceVar,revision:number){
        if(this.revision!==revision||this.state!=='stopped')return {variablesReference:0}
        if(!expandable(v))return {variablesReference:0}
        let ref=this.references.get(v)
        if(!ref){
            ref=++this.reference
            this.references.set(v,ref)
            this.children.set(ref,{frame,v})
        }
        const [rows,cols]=v.size.split(' × ').map(Number)
        return {variablesReference:ref,indexedVariables:rows*cols}
    }
    // DAP variable values are literals, never MATLAB source. Writes go through
    // the same guarded binary transaction as edits in the Variables panel.
    private async setVariable(ref:number,name:string,text:string){
        const value=parseCellNumber(text)
        const frame=this.current
        const child=this.children.get(ref)
        const cell=child&&typeof name==='string'&&/^\(([1-9]\d{0,7}),([1-9]\d{0,7})\)$/.exec(name)
        const v=child?.v??frame.vars.find(item=>item.name===name)
        const active=()=>this.state==='stopped'&&!this.failed&&vscode.workspace.isTrusted&&
            this.current===frame&&!this.changed()
        if(!active()||this.editing||value===undefined||!v||v.class!=='double'||v.bytes>maxEditCells*8||
            (child?child.frame!==frame||!cell:ref!==frame.id||v.size!=='1 × 1')){
            throw Error(local('Sélectionnez un double réel dans la trame active et saisissez un nombre fini.',
                'Select a real double in the active frame and enter a finite number.'))
        }
        this.editing=true
        try{
            const before=await frame.engine.getMatrix(v.name)
            await frame.engine.editCell(v.name,before,cell?Number(cell[1])-1:0,cell?Number(cell[2])-1:0,value,active)
            this.revision++
            frame.previews.delete(v.name)
            return {value:Object.is(value,-0)?'-0':String(value),type:'double',variablesReference:0}
        }finally{this.editing=false}
    }

    // One binary read per matrix per expression, even inside a log template.
    private reader(frame:Frame):Read{
        const values=new Map<string,Awaited<ReturnType<RustSession['getMatrix']>>>()
        let budget=inspectionBudget
        const get=async(name:string,row?:number,col?:number)=>{
            let m=values.get(name)
            if(!m){
                const v=frame.vars.find(item=>item.name===name)
                if(v?.class!=='double'||!v.bytes||(row===undefined?v.size!=='1 × 1':
                    !/^\d+ × \d+$/.test(v.size))||(budget-=v.bytes)<0)throw Error('Not a readable double')
                m=await frame.engine.getMatrix(name)
                values.set(name,m)
            }
            const r=row??1,c=col??1
            if(m.imag||row===undefined&&m.real.length!==1||!Number.isSafeInteger(r)||!Number.isSafeInteger(c)||
                r<1||c<1||c>m.cols||r>(col===undefined?m.real.length:m.rows))throw Error('Invalid index')
            const value=m.real[(c-1)*m.rows+r-1]
            if(!Number.isFinite(value))throw Error('Non-finite value')
            return value
        }
        return Object.assign(get,{
            has:(name:string)=>frame.vars.some(v=>v.name===name),
            shape:(name:string):[number,number]=>{
                const v=frame.vars.find(v=>v.name===name)
                if(!v||!['double','complex double'].includes(v.class)||!/^\d+ × \d+$/.test(v.size))
                    throw Error('Expected a numeric matrix')
                const [rows,cols]=v.size.split(' × ').map(Number)
                return [rows,cols]
            }
        })
    }

    // A watch may show a rectangular cut of a binary matrix. Resolve bounds
    // before requesting any data, without executing MATLAB or a project file.
    private async section(frame:Frame,text:string){
        if(text.length>256||!text.includes(':'))return
        const match=/^([A-Za-z]\w{0,62})\(\s*([\d :]+)\s*,\s*([\d :]+)\s*\)$/.exec(text)
        if(!match)return
        const v=frame.vars.find(item=>item.name===match[1])
        if(!v||!expandable(v))return
        const [rows,cols]=this.reader(frame).shape(v.name)
        const bounds=(selector:string,length:number)=>{
            const part=selector.trim()
            if(part===':')return [1,length]
            const pair=/^(\d+)(?:\s*:\s*(\d+))?$/.exec(part)
            if(!pair)return
            const lo=Number(pair[1]),hi=Number(pair[2]??pair[1])
            if(lo>0&&lo<=hi&&hi<=length)return [lo,hi]
        }
        const r=bounds(match[2],rows),c=bounds(match[3],cols)
        if(!r||!c||(r[1]-r[0]+1)*(c[1]-c[0]+1)>128)return
        const matrix=await frame.engine.getMatrix(v.name)
        const lines:string[]=[]
        for(let i=r[0];i<=r[1];i++){
            const cells:string[]=[]
            for(let j=c[0];j<=c[1];j++){
                const k=(j-1)*rows+i-1
                const im=matrix.imag?.[k]
                cells.push(String(matrix.real[k])+(im===undefined?'':(im<0?'':'+')+im+'i'))
            }
            lines.push(cells.join(' '))
        }
        return {result:'['+lines.join('; ')+']',type:v.class,variablesReference:0}
    }
    private async shouldStop(point:Breakpoint){
        if(point.hit&&!point.hit())return false
        const read=this.reader(this.current)
        try{
            if(point.test&&!await point.test(read))return false
            if(!point.log)return true
            const output=await point.log(read)
            if(!this.ended())this.event('output',{category:'console',...this.location,output:output+'\n'})
            return false
        }catch{
            if(!point.warned&&!this.ended()){
                point.warned=true
                this.event('output',{category:'console',...this.location,output:local(
                    'Expression ignorée. Vérifiez les noms, indices et valeurs double réelles finies (4 Mio maximum).\n',
                    'Expression skipped. Check names, indices and finite real doubles (4 MiB maximum).\n')})
            }
            return false
        }
    }
    private stop(reason:string,description?:string){
        this.state='stopped'
        this.event('stopped',{reason,description,threadId:1,allThreadsStopped:true})
    }
    private finish(){
        if(this.state==='ended')return
        this.state='ended'
        this.revision++
        this.children.clear()
        this.references.clear()
        for(const frame of this.frames)frame.engine.dispose()
        this.event('terminated')
    }
    dispose(){
        if(this.disposed)return
        this.finish()
        this.disposed=true
        this.messages.dispose()
    }

    private async launch(program:string){
        if(!vscode.workspace.isTrusted||!isAbsolute(program)||!(/\.m$/i.test(program)))
            throw Error(local('Ouvrez un script .m local dans un dossier de confiance','Open a local .m script in a trusted folder'))
        const uri=vscode.Uri.file(program)
        this.file=await vscode.workspace.openTextDocument(uri)
        this.version=this.file.version
        const {steps,functions}=plan(this.file.getText(),this.locals)
        this.current.steps=steps
        for(const fn of this.locals.values()){
            for(const step of fn.steps)if(step.line)this.innerLines.add(step.line)
        }
        this.definitions=functions
    }

    private async preview(v:WorkspaceVar,frame:Frame):Promise<string>{
        const label=v.size+' '+v.class
        if(!['double','complex double'].includes(v.class)||v.bytes>4096||!v.bytes)return label
        if(!frame.previews.has(v.name)){
            frame.previews.set(v.name,frame.engine.getMatrix(v.name).then(m=>{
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
        return frame.previews.get(v.name)!
    }

    private get owner(){return this.current.sibling?.doc.uri??this.file!.uri}
    private get visibleDefinitions(){return this.current.sibling?'':this.definitions}
    private project(code:string){
        return this.engine.project(code+this.visibleDefinitions,projectResolver(this.owner),true)
    }

    // The target URI always comes from project resolution or a validated
    // identifier beside the caller, never directly from a DAP file argument.
    private async sibling(name:string,uri:vscode.Uri,expected?:string):Promise<Sibling|undefined>{
        if(!projectIdentifier.test(name))return
        const source=await readSource(uri)
        if(!source||expected!==undefined&&expected!==source)return
        const lines=source.split(/\r?\n/)
        const code=mask(source).split(/\r?\n/)
        // Offsets on a continued line are deliberately not inferred.
        if(lines.length!==code.length)return
        const first=code.findIndex(line=>line.trim().length>0)
        let last=code.length-1
        while(last>=0&&!code[last].trim())last--
        if(first<0||last<=first||code.slice(first+1).some(line=>/^\s*function\b/.test(line)))return
        const fn=localFunction(lines,first,last,plan)
        if(!fn||fn.name!==name.split('.').pop())return
        fn.name=name
        const doc=await vscode.workspace.openTextDocument(uri)
        if(doc.getText()!==source)return
        return {doc,version:doc.version,fn}
    }

    private async breakpointSource(file:string){
        const parts=resolve(file).split(/[\\/]/)
        const leaf=parts.pop()!
        if(!leaf.endsWith('.m'))return
        let name=leaf.slice(0,-2)
        while(parts.length&&parts[parts.length-1].startsWith('+'))name=parts.pop()!.slice(1)+'.'+name
        if(!projectIdentifier.test(name)||this.locals.has(name))return
        const resolver=projectResolver(this.file!.uri)
        if('scoped' in resolver){
            const found=await resolver.scoped(name)
            const target=found&&resolver.locations.get(found.key)
            if(target&&resolve(target.fsPath)===resolve(file))return this.sibling(name,target,found!.body)
        }else if(!name.includes('.')){
            const target=vscode.Uri.joinPath(this.file!.uri,'..',leaf)
            if(target.fsPath&&resolve(target.fsPath)===resolve(file))return this.sibling(name,target)
        }
    }

    private changed(){
        return this.file!.isClosed||this.version!==this.file!.version||
            this.frames.some(f=>f.sibling&&(f.sibling.doc.isClosed||f.sibling.version!==f.sibling.doc.version))
    }

    // Rust evaluates the range once. Keep its binary values outside the
    // script so clearvars and reassignment in the body cannot change it.
    private async range(step:Step):Promise<Range>{
        const key='mfvDebug'+randomUUID().replace(/-/g,'')
        const result=await this.project(key+'='+step.code+';')
        const report=isFigureFrame(result)?readFigures(result).report:result
        const value=report.vars.find((v:WorkspaceVar)=>v.name===key)
        try{
            if(value?.class==='logical')await this.project(key+'=1.*'+key+';')
            const m=await this.engine.getMatrix(key)
            if(m.rows!==1||m.cols>10000)throw Error(local(
                'Vecteur ligne de 10 000 valeurs maximum attendu','Expected a row vector of at most 10,000 values'))
            // A comment can swallow the trailing semicolon. Suppress only
            // the temporary assignment, not output of a called function.
            const output=report.text.split(key+' =\n')[0]
            if(output)this.event('output',{category:'stdout',output,...this.location})
            return {...m,index:0}
        }finally{
            if(!this.ended())await this.project('clear '+key)
        }
    }

    private async executeStep(step:Step,once:boolean,into:boolean){
        let next=this.pc+1, code=step.code, test=false
        const atomic=step.atomic
        if(atomic&&!once&&!this.inside&&!this.ranges.has(this.pc)&&!this.turns.has(this.pc)&&
            !this.steps.slice(this.pc,atomic.after).some(s=>this.breakpoints?.has(s.line))){
            // Preserve full-speed execution when continuing past a block.
            code=atomic.code
            next=atomic.after
        }else if(step.op==='break'||step.op==='continue'){
            const loop=step.target!
            if(step.op==='continue')return loop
            this.turns.delete(loop)
            this.ranges.delete(loop)
            return this.steps[loop].target!
        }else if(step.op==='for'){
            const range=this.ranges.get(this.pc)??await this.range(step)
            this.ranges.set(this.pc,range)
            const i=range.index++
            await this.engine.setMatrix(step.iterator!,1,1,range.real.subarray(i,i+1),range.imag?.subarray(i,i+1))
            code='% workspace'
        }else if(step.op==='if'||step.op==='while'){
            if(step.op==='while'){
                const count=this.turns.get(this.pc)??0
                if(count>=10000)throw Error(local('Limite de 10 000 tours de boucle atteinte','Loop limit of 10,000 reached'))
                this.turns.set(this.pc,count+1)
            }
            // Rust applies its normal scalar condition semantics exactly once.
            code+='\ndisp(1)\nelse\ndisp(0)\nend'
            test=true
        }
        let result
        const requested=(into||this.siblingLines.size)&&assignment(step)?.[2]
        if(requested&&this.frames.length<8){
            // Rust takes precedence for built-ins, indexing and local definitions.
            // Suspend only when the engine actually asks for this missing name.
            // Do not call getMatrix inside project()'s serialized resolver.
            const lookup=projectResolver(this.owner)
            let external:Sibling|undefined
            const suspend=Symbol()
            try{
                const check=async(name:string,target?:vscode.Uri,source?:string)=>{
                    if(!source||name!==requested||!target?.fsPath||
                        !into&&!this.siblingLines.has(resolve(target.fsPath)))return
                    external=await this.sibling(name,target,source)
                    if(external)throw suspend
                }
                const resolver='scoped' in lookup?Object.assign((name:string)=>lookup(name),{
                    scoped:async(name:string)=>{
                        const found=await lookup.scoped(name)
                        if(found)await check(name,lookup.locations.get(found.key),found.body)
                        return found
                    }
                }):async(name:string)=>{
                    const source=await lookup(name)
                    if(source&&/^[A-Za-z]\w{0,62}$/.test(name))
                        await check(name,vscode.Uri.joinPath(this.owner,'..',name+'.m'),source)
                    return source
                }
                result=await this.engine.project(code+this.visibleDefinitions,resolver,true)
            }catch(e){
                if(e!==suspend||!external)throw e
                if(await this.enter(step,external))return 0
                result=await this.project(code)
            }
        }else result=await this.project(code)
        if(this.ended())return next
        const {report,packet}=isFigureFrame(result)?readFigures(result):{report:result,packet:undefined}
        if(test){
            const flag=report.text.slice(-2)
            if(flag!=='1\n'&&flag!=='0\n')throw Error(local('Condition illisible','Invalid condition result'))
            report.text=report.text.slice(0,-2)
            if(flag==='0\n'){
                this.turns.delete(this.pc)
                next=step.target!
            }
        }
        this.current.previews.clear()
        this.current.vars=report.vars
        if(report.text)this.event('output',{category:'stdout',output:report.text,...this.location})
        if(packet||report.plots?.length){
            if(!this.panel){
                this.panel=vscode.window.createWebviewPanel('mfvRustPlot','MATLAB Free · Debug',
                    {viewColumn:vscode.ViewColumn.Beside,preserveFocus:true},{localResourceRoots:[]})
                this.panel.onDidDispose(()=>{this.panel=undefined})
            }
            showFigures(this.panel,packet??packPlots(report.plots),basename(this.file!.fileName))
        }
        return next
    }

    private async enter(step:Step,external?:Sibling){
        if((!external&&(this.current.sibling||!this.locals.size))||this.frames.length>=8)return false
        const call=directCall(step,external?new Map([[external.fn.name,external.fn]]):this.locals,this.current.vars)
        if(!call)return false
        const {fn,targets,copies,init}=call
        const frame=new Frame(++this.lastFrame,fn.steps,fn,targets,external)
        try{
            for(const {from,to} of copies){
                if(this.ended())return false
                const m=await this.engine.getMatrix(from)
                await frame.engine.setMatrix(to,m.rows,m.cols,m.real,m.imag)
            }
            const result=await frame.engine.project((init||'% inputs')+(external?'':this.definitions),
                projectResolver(external?.doc.uri??this.owner),true)
            frame.vars=(isFigureFrame(result)?readFigures(result).report:result).vars
            if(this.ended())return false
            this.frames.push(frame)
            return true
        }catch{
            // Only reads and an isolated argument copy have occurred so far.
            // The ordinary Rust call is still safe if a value cannot transfer.
            return false
        }finally{
            if(this.current!==frame)frame.engine.dispose()
        }
    }

    private async leave(){
        const frame=this.current, caller=this.frames[this.frames.length-2]
        const outputs=frame.targets!.map((target,index)=>{
            const name=frame.fn!.outputs[index]
            const value=frame.vars.find(v=>v.name===name)
            if(!value||target!=='~'&&(!value.bytes||!['double','complex double'].includes(value.class)||
                !/^\d+ × \d+$/.test(value.size)))throw Error(local(
                    'Sortie numérique double attendue. Relancez sans entrer dans la fonction.',
                    'Expected a double output. Restart without stepping into the function.'))
            return {target,name}
        }).filter(o=>o.target!=='~')
        // A single binary put is atomic. For multiple outputs, stage binary
        // values under private names then commit all destinations in one Rust
        // transaction. Never replay a body, even if a later transfer fails.
        const staged:string[]=[],assignments:string[]=[]
        let result
        try{
            for(const {target,name} of outputs){
                const m=await frame.engine.getMatrix(name)
                const key=outputs.length===1?target:'mfvDebug'+randomUUID().replace(/-/g,'')
                await caller.engine.setMatrix(key,m.rows,m.cols,m.real,m.imag)
                if(key!==target){
                    staged.push(key)
                    assignments.push(target+'='+key+';','clear '+key)
                }
            }
            result=await caller.engine.call('run',assignments.join('\n')||'% workspace')
        }catch(error){
            if(staged.length&&!this.ended())await caller.engine.call('run',staged.map(k=>'clear '+k).join('\n'))
            throw error
        }
        caller.vars=(isFigureFrame(result)?readFigures(result).report:result).vars
        caller.previews.clear()
        caller.pc++
        this.frames.pop()
        frame.engine.dispose()
    }

    private async run(mode:string,checkEntry=false){
        this.revision++
        this.children.clear()
        this.references.clear()
        const depth=this.frames.length
        const once=mode==='next'||mode==='stepIn'
        this.state='running'
        this.pause=false
        try{
            if(checkEntry){
                const point=this.lines.get(this.steps[0].line)
                if(point&&await this.shouldStop(point)&&!this.ended())return this.stop('breakpoint')
                if(this.ended())return
            }
            while(this.pc<this.steps.length){
                if(this.changed())
                    throw Error(local('Script modifié ou fermé. Relancez le débogage.','Script edited or closed. Restart debugging.'))
                if(++this.executed>100000)throw Error(local('Limite de 100 000 étapes atteinte','Step limit of 100,000 reached'))
                const step=this.steps[this.pc]
                const entered=(mode==='stepIn'||this.inside)&&await this.enter(step)
                if(this.ended())return
                if(!entered)this.pc=await this.executeStep(step,once&&this.frames.length<=depth,mode==='stepIn')
                if(this.ended())return
                // Skip branch joins and completed iterators before announcing
                // the next source location. No stop on a synthetic instruction.
                for(;;){
                    const step=this.steps[this.pc], range=this.ranges.get(this.pc)
                    if(!step&&this.frames.length>1){
                        await this.leave()
                        if(this.ended())return
                    }else if(step?.op==='jump')this.pc=step.target!
                    else if(range&&range.index===range.real.length){
                        this.ranges.delete(this.pc)
                        this.pc=step.target!
                    }else break
                }
                if(this.pc===this.steps.length)break
                const point=this.breakpoints?.get(this.steps[this.pc].line)
                if(point&&await this.shouldStop(point)&&!this.ended())return this.stop('breakpoint')
                if(this.ended())return
                if(this.pause)return this.stop('pause')
                if(mode==='stepIn'||mode==='next'&&this.frames.length<=depth||
                    mode==='stepOut'&&this.frames.length<depth)return this.stop('step')
                if(this.executed%16===0)await new Promise<void>(r=>setImmediate(r))
                if(this.ended())return
            }
            this.finish()
        }catch(e){
            if(this.ended())return
            this.failed=true
            const message=(e as Error).message
            this.exception=message
            this.event('output',{category:'stderr',output:message+'\n',...this.location})
            this.stop('exception',message)
        }
    }
    private ended(){return this.state==='ended'}
    async handleMessage(req:Request) {
        if(this.disposed)return
        const a=req.arguments??{}
        const revision=this.revision
        const reply=(body:object={},message?:string)=>this.send({type:'response',request_seq:req.seq,
            command:req.command,success:!message,message,body})
        try{
            switch(req.command){
                case 'initialize':
                    this.invalidation=a.supportsInvalidatedEvent===true
                    return reply({supportsConfigurationDoneRequest:true,supportsTerminateRequest:true,
                        supportsSetVariable:true,
                        supportsEvaluateForHovers:true,supportsConditionalBreakpoints:true,
                        supportsHitConditionalBreakpoints:true,supportsLogPoints:true,supportsExceptionInfoRequest:true,
                        supportsBreakpointLocationsRequest:true})
                case 'launch':
                    await this.launch(a.program)
                    if(this.ended())return
                    this.stopOnEntry=a.stopOnEntry!==false
                    reply()
                    return this.event('initialized')
                case 'breakpointLocations':
                case 'setBreakpoints':{
                    const file=a.source?.path
                    const match=file&&this.file&&resolve(file)===resolve(this.file.fileName)
                    const available=new Set(match?[...this.frames[0].steps.map(s=>s.line).filter(Boolean),...this.innerLines]:[])
                    const name=file&&resolve(file)
                    const selected=new Map<number,Breakpoint>()
                    const query=req.command==='breakpointLocations'
                    if(match&&!query){this.lines.clear();this.innerBreak=false}
                    const sibling=!match&&this.file&&name&&isAbsolute(file)
                    if(sibling){
                        if(!query)this.siblingLines.delete(name)
                        if(query||a.breakpoints?.length&&this.siblingLines.size<16){
                            const source=await this.breakpointSource(file)
                            for(const step of source?.fn.steps??[])if(step.line)available.add(step.line)
                        }
                    }
                    if(query){
                        const end=a.endLine??a.line
                        return reply({breakpoints:[...available].filter(line=>line>=a.line&&line<=end)
                            .sort((x,y)=>x-y).map(line=>({line,column:1}))})
                    }
                    const breakpoints=(a.breakpoints??[]).map((b:any)=>{
                        const point=breakpoint(b.condition,b.hitCondition,b.logMessage)
                        const verified=available.has(b.line)&&!!point
                        if(verified&&point){
                            if(match)this.lines.set(b.line,point)
                            else selected.set(b.line,point)
                            if(match&&this.innerLines.has(b.line))this.innerBreak=true
                        }
                        return {line:b.line,verified,message:verified?undefined:!point?local(
                            'Vérifiez la condition, le compteur (3, >=3, %3) et le message ({A(1)}).',
                            'Check condition, hit count (3, >=3, %3) and log message ({A(1)}).'):local(
                            'Choisissez le début d’une instruction prise en charge.',
                            'Choose the start of a supported statement.')}
                    })
                    if(sibling&&selected.size)this.siblingLines.set(name,selected)
                    return reply({breakpoints})
                }
                case 'setExceptionBreakpoints':return reply({breakpoints:[]})
                case 'exceptionInfo':
                    if(!this.exception)throw Error(local('Aucune exception','No exception'))
                    return reply({exceptionId:'MATLAB Free',breakMode:'always',description:this.exception,
                        details:{message:this.exception,stackTrace:this.frames.slice().reverse().map(f=>{
                            const {source,line}=this.where(f)
                            return (f.fn?.name??source.name)+' ('+source.path+':'+line+')'
                        }).join('\n')}})
                case 'configurationDone':
                    reply()
                    if(!this.configured&&!this.ended()){
                        this.configured=true
                        if(this.stopOnEntry)this.stop('entry')
                        else return this.run('continue',true)
                    }
                    return
                case 'threads':return reply({threads:[{id:1,name:'MATLAB Free'}]})
                case 'stackTrace':{
                    const frames=this.state==='stopped'?this.frames.slice().reverse().map(f=>({
                        id:f.id,name:f.fn?.name??basename(this.file!.fileName),...this.where(f)
                    })):[]
                    const start=a.startFrame??0
                    return reply({stackFrames:frames.slice(start,a.levels?start+a.levels:undefined),totalFrames:frames.length})
                }
                case 'scopes':{
                    const frame=this.frames.find(f=>f.id===(a.frameId??this.current.id))
                    return reply({scopes:!frame||this.state!=='stopped'?[]:[{
                        name:frame.fn?local('Variables locales','Local variables'):local('Variables du script','Script variables'),
                        variablesReference:frame.id,expensive:false,namedVariables:frame.vars.length}]})
                }
                case 'setVariable':{
                    const changed=await this.setVariable(a.variablesReference,a.name,a.value)
                    reply(changed)
                    if(this.invalidation&&!this.ended())this.event('invalidated',{areas:['variables'],stackFrameId:this.current.id})
                    return
                }
                case 'variables':{
                    const child=this.children.get(a.variablesReference)
                    if(child&&this.state==='stopped'){
                        if(a.filter==='named')return reply({variables:[]})
                        const {frame,v}=child
                        const m=await frame.engine.getMatrix(v.name)
                        const start=Number.isSafeInteger(a.start)&&a.start>=0?a.start:0
                        const count=Number.isSafeInteger(a.count)&&a.count>0?Math.min(a.count,1024):1024
                        const variables=[]
                        for(let i=start;i<Math.min(m.real.length,start+count);i++){
                            const name='('+(i%m.rows+1)+','+(Math.floor(i/m.rows)+1)+')'
                            const value=String(m.real[i])+(m.imag?((m.imag[i]<0?'':'+')+m.imag[i]+'i'):'')
                            variables.push({name,value,type:v.class,variablesReference:0,evaluateName:v.name+name})
                        }
                        return reply({variables})
                    }
                    const frame=this.frames.find(f=>f.id===a.variablesReference)
                    if(this.state!=='stopped'||!frame)return reply({variables:[]})
                    const start=a.start??0, vars=frame.vars.slice(start,a.count?start+a.count:undefined)
                    const variables=await Promise.all(vars.map(async(v,i)=>({
                        name:v.name,type:v.class,value:i<64?await this.preview(v,frame):v.size+' '+v.class,
                        ...this.referenceFor(frame,v,revision),evaluateName:v.name
                    })))
                    return reply({variables})
                }
                case 'evaluate':{
                    const frame=this.frames.find(f=>f.id===(a.frameId??this.current.id))
                    if(!frame||this.state!=='stopped')throw Error(local('Aucun arrêt actif','Not paused'))
                    const v=frame.vars.find(v=>v.name===a.expression?.trim())
                    if(v)return reply({result:await this.preview(v,frame),type:v.class,...this.referenceFor(frame,v,revision)})
                    if(typeof a.expression==='string'){
                        const section=await this.section(frame,a.expression.trim())
                        if(section)return reply(section)
                    }
                    const expr=breakpoint(a.expression)?.test
                    if(expr)try{
                        return reply({result:String(await expr(this.reader(frame))),type:'double',variablesReference:0})
                    }catch{ /* no evaluation through the runtime */ }
                    throw Error(local('Variable ou expression scalaire en lecture seule attendue.',
                        'Expected a variable or read-only scalar expression.'))
                }
                case 'pause':this.pause=true;return reply()
                case 'next':case 'continue':case 'stepIn':case 'stepOut':
                    if(this.editing)throw Error(local('Modification en cours','Variable edit in progress'))
                    if(this.state!=='stopped')throw Error(local('Aucun arrêt actif','Not paused'))
                    reply({allThreadsContinued:true})
                    if(this.failed)return this.finish()
                    return this.run(req.command)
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
