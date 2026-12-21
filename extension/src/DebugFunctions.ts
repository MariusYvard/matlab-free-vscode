import type { Step } from './DebugFlow'
import type { WorkspaceVar } from './VariableExplorerPanel'
import { mask } from './CompatibilityScan'

export type Procedure={
    name:string
    inputs:string[]
    outputs:string[]
    steps:Step[]
}

const variable=/^[A-Za-z]\w{0,62}$/
const literal=/^[+-]?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][+-]?\d+)?$/
const special=/\b(?:nargin|nargout|narginchk|nargoutchk|varargin|varargout|global|persistent|return|evalin|assignin|arguments|function_handle)\b/

// Keep output positions, including discarded slots. Rust rejects duplicate
// names, dangling separators and malformed targets, so never step past them.
function outputList(text:string,allowIgnore=false){
    if(variable.test(text))return [text]
    if(!text.startsWith('[')||!text.endsWith(']'))return
    const names=text.slice(1,-1).trim().split(/\s*,\s*|\s+/)
    if(names.length>16)return
    const seen=new Set<string>()
    for(const name of names){
        if(allowIgnore&&name==='~')continue
        if(!variable.test(name)||seen.has(name))return
        seen.add(name)
    }
    return names
}

// Parsing the function body is optional. Rejecting a shape here must not reject
// otherwise runnable scripts. Rust still validates the original definitions.
export function localFunction(lines:string[],first:number,end:number,
    parse:(text:string)=>{steps:Step[]}):Procedure|undefined {
    const header=/^function\s+([A-Za-z]\w{0,62}|\[[^\]]+\])\s*=\s*([A-Za-z]\w{0,62})\s*\(([^()]*)\)\s*;?\s*(?:%.*)?$/.exec(lines[first].trim())
    if(!header||!/^end\s*;?\s*(?:%.*)?$/.test(lines[end].trim()))return
    const [,output,name,params]=header
    const outputs=outputList(output)
    if(!outputs)return
    const inputs=params.trim()?params.split(',').map(p=>p.trim()):[]
    if(inputs.length>16||inputs.some(p=>!variable.test(p))||new Set(inputs).size!==inputs.length)return
    const body=lines.slice(first+1,end).join('\n')
    const masked=mask(body)
    if(special.test(header[0])||special.test(masked))return
    // Computed output types cannot always be inferred. Decline obvious
    // text, cell, handle, logical and non-matrix results before executing.
    for(const stmt of masked.split(/[\n;]+/)){
        const assign=/^\s*(\w+)\s*=(?!=)(.*)/.exec(stmt)
        if(assign&&/[?@{}<>]|[~=]=|\b(?:true|false|logical|sparse|struct|cell|table)\b/.test(assign[2]))return
    }
    try{
        const {steps}=parse(body)
        for(const s of steps)if(s.line)s.line+=first+1
        return {name,inputs,outputs,steps}
    }catch{return}
}

// Keep all expressions and ambiguous indexing in Rust. Copy only plain double
// inputs via the binary matrix protocol. A literal is parsed by Rust as well.
export function assignment(step:Step){
    if(step.op||step.code.includes('\n'))return
    return /^\s*([A-Za-z]\w{0,62}|\[[^\]]+\])\s*=\s*([A-Za-z]\w{0,62}(?:\.[A-Za-z]\w{0,62}){0,4})\s*\(([^()]*)\)\s*;\s*(?:%.*)?$/.exec(step.code)
}
export function directCall(step:Step,locals:Map<string,Procedure>,vars:WorkspaceVar[]){
    const match=assignment(step)
    if(!match)return
    const [,target,name,params]=match
    const fn=locals.get(name)
    if(!fn||vars.some(v=>v.name===name.split('.')[0]))return
    const targets=outputList(target,true)
    if(!targets||targets.length>fn.outputs.length)return
    const args=params.trim()?params.split(',').map(p=>p.trim()):[]
    if(args.length!==fn.inputs.length)return
    const initializers:string[]=[],copies:{from:string,to:string}[]=[]
    let bytes=0
    for(let i=0;i<args.length;i++){
        const arg=args[i],input=fn.inputs[i]
        if(literal.test(arg)){
            initializers.push(input+'='+arg+';')
            continue
        }
        const v=vars.find(x=>x.name===arg)
        if(!v||!variable.test(arg)||!['double','complex double'].includes(v.class)||!v.bytes||
            !/^\d+ × \d+$/.test(v.size)||(bytes+=v.bytes)>4*1024*1024)return
        copies.push({from:arg,to:input})
    }
    return {fn,targets,copies,init:initializers.join('\n')}
}
