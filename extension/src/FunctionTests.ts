import {mask} from './CompatibilityScan'
import {parseSuite,type Statement,type Method} from './TestSuite'

export type TestStep={line:number,code:string,expectedId?:string}
export type SharedSteps={before:TestStep[],restore:TestStep,after:TestStep[]}
export type FunctionTest={
    name:string
    line:number
    steps?:TestStep[]
    setup?:TestStep[]
    teardown?:TestStep[]
    shared?:SharedSteps
    error?:string
}

// Commas inside a quoted diagnostic, an array or a nested call are not
// argument separators. Only one physical line per command is accepted.
function argumentsOf(text:string,code:string){
    const stack:string[]=[],args:string[]=[]
    let start=0
    for(let i=0;i<code.length;i++){
        const c=code[i]
        const opening='([{'.indexOf(c)
        if(opening>=0)stack.push(')]}'[opening])
        else if(')]}'.includes(c)){
            if(stack.pop()!==c)return
        }else if(c===','&&!stack.length){
            args.push(text.slice(start,i).trim())
            start=i+1
        }
    }
    args.push(text.slice(start).trim())
    if(!stack.length&&args.every(a=>a.length))return args
}

// Reserve names used by the generated checks. Each operand is evaluated once.
// Shape guards must precede equality to avoid MATLAB implicit expansion.
const reserved=/^(?:assert|class|strcmp|ndims|size|numel|length|isnumeric|islogical|isfinite|isreal|all|abs|true|false|mfvActual|mfvExpected)$/
const scalarChecks:Record<string,string>={GreaterThan:'>',LessThan:'<',GreaterThanOrEqual:'>=',LessThanOrEqual:'<='}
function check(statement:Statement,receiver:string){
    const {s,text}=statement
    const call=/^(?:([A-Za-z]\w*)\s*\.\s*)?((?:verify|assert)(Equal|Class|NotEqual|True|False|Size|Length|NumElements|Empty|NotEmpty|Error|(?:Greater|Less)Than(?:OrEqual)?))\s*\((.*)\)$/.exec(s)
    if(!call)return
    const start=s.indexOf('(')+1
    const args=argumentsOf(text.slice(start,-1),call[4])
    if(!args||(call[1]??args.shift())!==receiver)return
    const [, ,name,kind]=call
    const diagnostic=/^'(?:[^']|'')*'$/
    const defaultMessage="'"+name+"'"
    if(kind==='Error'){
        // The engine reports an explicit identifier for assert(cond,id,msg).
        // General MATLAB exceptions have no equivalent identifier yet.
        const id=/^'([A-Za-z]\w*(?::[A-Za-z]\w*)+)'$/
        if(args.length!==2||!id.test(args[1]))return
        const body=args[0].replace(/^@\s*\(\s*\)\s*/,'')
        if(body===args[0]||!/^assert\s*\(.*\)$/.test(mask(body)))return
        const operands=body.slice(body.indexOf('(')+1,-1)
        const inner=argumentsOf(operands,mask(operands))
        if(!inner||inner.length!==3||!id.test(inner[1])||!diagnostic.test(inner[2]))return
        return {code:body+';',expectedId:args[1].slice(1,-1)}
    }
    if(kind==='Empty'||kind==='NotEmpty'){
        if(args.length!==1&&!(args.length===2&&diagnostic.test(args[1])))return
        return 'mfvActual=('+args[0]+'); assert(numel(mfvActual)'+(kind==='Empty'?'==0':'>0')+','+
            (args[1]??defaultMessage)+');'
    }
    if(kind==='True'||kind==='False'){
        if(args.length!==1&&!(args.length===2&&diagnostic.test(args[1])))return
        return 'mfvActual=('+args[0]+'); assert(islogical(mfvActual)); assert(numel(mfvActual)==1); assert(mfvActual=='+
            (kind==='True'?'true':'false')+','+(args[1]??defaultMessage)+');'
    }
    let absolute:string|undefined,relative:string|undefined
    while(args.length>3){
        if(kind!=='Equal'||!/^(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][+-]?\d+)?$/.test(args[3])||
            !Number.isFinite(Number(args[3])))return
        if(!absolute&&/^(['"])AbsTol\1$/.test(args[2]))absolute=args[3]
        else if(!relative&&/^(['"])RelTol\1$/.test(args[2]))relative=args[3]
        else return
        args.splice(2,2)
    }
    if(args.length!==2&&!(args.length===3&&diagnostic.test(args[2])))return
    const message=args[2]??defaultMessage
    if(kind==='Class'){
        if(!/^'(?:double|logical|char|string|struct|cell)'$/.test(args[1]))return
        return 'mfvActual=('+args[0]+'); assert(strcmp(class(mfvActual),'+args[1]+'),'+message+');'
    }
    if(kind==='Size')args[0]='size('+args[0]+')'
    if(kind==='Length'){
        // MATLAB length is zero for empty arrays even with nonzero extents.
        return 'mfvActual=('+args[0]+'); mfvExpected=('+args[1]+'); '+
            'assert(isnumeric(mfvExpected)); assert(numel(mfvExpected)==1); assert(isreal(mfvExpected)); '+
            'assert(length(mfvActual)*(numel(mfvActual)>0)==mfvExpected,'+message+');'
    }
    if(kind==='NumElements')args[0]='numel('+args[0]+')'
    const parts=['mfvActual=('+args[0]+')','mfvExpected=('+args[1]+')']
    const op=scalarChecks[kind]
    for(const n of ['mfvActual','mfvExpected']){
        parts.push('assert(ndims('+n+')==2)','assert(numel('+n+')>0)')
        if(op)parts.push('assert(numel('+n+')==1)')
        if(absolute||relative||op)parts.push('assert(isnumeric('+n+'))')
        else parts.push('assert(isnumeric('+n+') || islogical('+n+'))')
        parts.push('assert(isreal('+n+'))',"assert(all(isfinite("+n+"),'all'))")
    }
    parts.push('assert(islogical(mfvActual)==islogical(mfvExpected),'+message+')',
        "assert(all(size(mfvActual)==size(mfvExpected),'all'),"+message+')')
    const within:string[]=[]
    if(absolute)within.push('(abs(mfvActual-mfvExpected)<='+absolute+')')
    if(relative)within.push('(abs(mfvActual-mfvExpected)<=abs(mfvExpected).*'+relative+')')
    const compare=within.length?within.join(' | '):'mfvActual'+(op??'==')+'mfvExpected'
    if(kind==='NotEqual'){
        parts.push("assert(~all(mfvActual==mfvExpected,'all'),"+message+')')
        return parts.join('; ')+';'
    }
    parts.push("assert(all("+compare+",'all'),"+message+')')
    return parts.join('; ')+';'
}

// Replace only unquoted direct property references. A private variable for each
// field survives clearvars between stages. User variables never cross scopes.
function bindFields(row:Statement,receiver:string,properties:Set<string>|undefined,fields:Map<string,string>){
    const access=new RegExp('\\b'+receiver+'\\s*\\.\\s*'+(properties?'':'TestData\\s*\\.\\s*')+'([A-Za-z]\\w{0,62})\\b','g')
    let cursor=0,text=''
    for(const match of row.s.matchAll(access)){
        const key=match[1]
        if(properties&&!properties.has(key))continue
        if(!fields.has(key)){
            if(fields.size>=128)return
            fields.set(key,'mfvFixture'+fields.size)
        }
        text+=row.text.slice(cursor,match.index)+fields.get(key)
        cursor=match.index!+match[0].length
    }
    if(!cursor)return row
    text+=row.text.slice(cursor)
    return {line:row.line,text,s:mask(text)}
}

function compile(method:Method,fixture:boolean,fields:Map<string,string>,properties:Set<string>|undefined,fr:boolean):FunctionTest{
    const {name,receiver,line}=method
    const invalid=(row:Statement):FunctionTest=>({line:row.line,name,error:
        (fr?'Instruction de test non prise en charge':'Unsupported test statement')+' · '+row.text})
    if(reserved.test(receiver)||/^mfvFixture/.test(receiver))
        return {name,line,error:fr?'Récepteur réservé':'Reserved receiver'}
    const receiverAccess=new RegExp('\\b'+receiver+'\\b')
    const steps:TestStep[]=[]
    let checks=0
    for(const original of method.body){
        if(/\b(?:mfvActual|mfvExpected|mfvFixture\w*|return|break|continue|function|eval|evalin|assignin)\b/.test(original.s))
            return invalid(original)
        const row=bindFields(original,receiver,properties,fields)
        if(!row)return invalid(original)
        const assignment=/^([A-Za-z]\w*)\s*=(?!=)\s*\S/.exec(row.s)
        let code=check(row,receiver)
        if(code)checks++
        else if(assignment&&!reserved.test(assignment[1])&&assignment[1]!==receiver)code=row.text+';'
        if(!code||receiverAccess.test(mask(typeof code==='string'?code:code.code)))return invalid(original)
        steps.push({line:row.line,...(typeof code==='string'?{code}:code)})
    }
    if(!fixture&&!checks)return {name,line,error:fr?'Aucune vérification prise en charge':'No supported verification'}
    return {name,line,steps}
}

export function functionTests(source:string,filename:string,fr:boolean):FunctionTest[]|undefined{
    const suite=parseSuite(source,filename,fr)
    if(!suite)return
    if('reason' in suite)return [{line:suite.line,name:filename,error:suite.reason}]
    const fields=new Map<string,string>()
    const program=(method:Method,fixture:boolean)=>compile(method,fixture,fields,suite.properties,fr)
    // Keep an immutable suite snapshot in Rust. Only fields assigned by the
    // suite fixture are copied into a case. Never reuse the previous case.
    const once=suite.setupOnce&&program(suite.setupOnce,true)
    if(once?.error)return [once]
    const initial=[...fields.values()].filter(n=>once?.steps?.some(step=>new RegExp('^'+n+'\\s*=(?!=)').test(step.code)))
    const finish=suite.teardownOnce&&program(suite.teardownOnce,true)
    if(finish?.error)return [finish]
    const sharedName=(name:string)=>name.replace('mfvFixture','mfvFixtureShared')
    const keep=(names:string[])=>'clearvars'+(names.length?' -except '+names.join(' '):'')+';'
    let shared:SharedSteps|undefined
    if(once||finish){
        const line=once?.line??finish!.line
        const copy=(save:boolean)=>initial.map(n=>save?sharedName(n)+'='+n+';':n+'='+sharedName(n)+';').join('')
        const reset={line,code:keep(initial.map(sharedName))+copy(false)}
        shared={
            before:[...(once?.steps??[]),...(initial.length?[{line,code:copy(true)}]:[])],
            restore:reset,
            after:finish?[reset,...finish.steps!]:[]
        }
    }
    const setup=suite.setup&&program(suite.setup,true)
    const teardown=suite.teardown&&program(suite.teardown,true)
    if(setup?.error)return [setup]
    if(teardown?.error)return [teardown]
    const cases=suite.cases.map(item=>program(item,false))
    const reset=keep([...fields.values(),...initial.map(sharedName)])
    for(const item of cases){
        if(!item.steps)continue
        item.shared=shared
        if(!setup&&!teardown&&!item.steps.some(step=>step.expectedId)){
            // Preserve a single worker request for ordinary tests.
            const lines:string[]=[]
            for(const step of item.steps){
                const i=step.line-item.line
                lines[i]=(lines[i]??'')+step.code
            }
            item.steps=[{line:item.line,code:lines.join('\n')}]
        }else{
            // The engine rolls back a failed request. Commit one statement at
            // a time so teardown sees all prior successful property writes.
            if(setup)item.setup=[...setup.steps!,{line:setup.line,code:reset}]
            if(teardown)item.teardown=[{line:teardown.line,code:reset},...teardown.steps!]
        }
    }
    return cases
}
