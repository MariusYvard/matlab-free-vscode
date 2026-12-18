import {mask,statements} from './CompatibilityScan'

export type FunctionTest={
    name:string
    line:number
    code?:string
    error?:string
}
type Statement={s:string,text:string,line:number}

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
const reserved=/^(?:assert|ndims|size|numel|isnumeric|islogical|isfinite|isreal|all|abs|true|false|mfvActual|mfvExpected)$/
const scalarChecks:Record<string,string>={GreaterThan:'>',LessThan:'<',GreaterThanOrEqual:'>=',LessThanOrEqual:'<='}
function check(statement:Statement,receiver:string){
    const {s,text}=statement
    const call=/^(?:([A-Za-z]\w*)\s*\.\s*)?((?:verify|assert)(Equal|True|False|Size|(?:Greater|Less)Than(?:OrEqual)?))\s*\((.*)\)$/.exec(s)
    if(!call)return
    const start=s.indexOf('(')+1
    const args=argumentsOf(text.slice(start,-1),call[4])
    if(!args||(call[1]??args.shift())!==receiver)return
    const [, ,name,kind]=call
    const diagnostic=/^'(?:[^']|'')*'$/
    const defaultMessage="'"+name+"'"
    if(kind==='True'||kind==='False'){
        if(args.length!==1&&!(args.length===2&&diagnostic.test(args[1])))return
        return 'mfvActual=('+args[0]+'); assert(islogical(mfvActual)); assert(mfvActual=='+
            (kind==='True'?'true':'false')+','+(args[1]??defaultMessage)+');'
    }
    let tolerance:string|undefined
    if(args.length>3){
        if(kind!=='Equal'||!/^(['"])AbsTol\1$/.test(args[2])||!/^(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][+-]?\d+)?$/.test(args[3])||
            !Number.isFinite(Number(args[3])))return
        tolerance=args[3]
        args.splice(2,2)
    }
    if(args.length!==2&&!(args.length===3&&diagnostic.test(args[2])))return
    const message=args[2]??defaultMessage
    if(kind==='Size')args[0]='size('+args[0]+')'
    const parts=['mfvActual=('+args[0]+')','mfvExpected=('+args[1]+')']
    const op=scalarChecks[kind]
    for(const n of ['mfvActual','mfvExpected']){
        parts.push('assert(ndims('+n+')==2)','assert(numel('+n+')>0)')
        if(op)parts.push('assert(numel('+n+')==1)')
        if(tolerance||op)parts.push('assert(isnumeric('+n+'))')
        else parts.push('assert(isnumeric('+n+') || islogical('+n+'))')
        parts.push('assert(isreal('+n+'))',"assert(all(isfinite("+n+"),'all'))")
    }
    parts.push('assert(islogical(mfvActual)==islogical(mfvExpected),'+message+')',
        "assert(all(size(mfvActual)==size(mfvExpected),'all'),"+message+')')
    const compare=tolerance?'abs(mfvActual-mfvExpected)<='+tolerance:'mfvActual'+(op??'==')+'mfvExpected'
    parts.push("assert(all("+compare+",'all'),"+message+')')
    return parts.join('; ')+';'
}

/** Recognise the standard functiontests(localfunctions) entry point without
 * running it. Do not silently drop fixtures, class methods or unsupported cases.
 * Statements stay on their original source lines for clickable Rust errors.
 */
export function functionTests(source:string,filename:string,fr:boolean):FunctionTest[]|undefined{
    const code=mask(source)
    if(!/^\s*function\b/.test(code)||!/\bfunctiontests\s*\(/.test(code))return
    const loc=(a:string,b:string)=>fr?a:b
    const invalid=loc('Suite functiontests non prise en charge','Unsupported functiontests suite')
    const problem=(line:number,reason:string):FunctionTest[]=>[{line,name:'functiontests',error:invalid+' · '+reason}]
    const groups:Statement[][]=[]
    let cursor=0,line=0,count=0
    for(const {s,offset} of statements(code)){
        if(++count>1024)return problem(line,loc('Plus de 1 024 instructions','Over 1,024 statements'))
        for(;cursor<offset;cursor++){
            if(source[cursor]==='\n'||source[cursor]==='\r'&&source[cursor+1]!=='\n')line++
        }
        const text=source.slice(offset,offset+s.length)
        if(/[\r\n]/.test(text))return problem(line,loc('Instruction multiligne','Multiline statement'))
        if(/^function\b/.test(s)){
            if(groups.length>128)return problem(line,loc('Plus de 128 cas','Over 128 cases'))
            groups.push([])
        }
        if(!groups.length)return problem(line,'function')
        groups[groups.length-1].push({s,text,line})
    }
    const root=groups.shift()
    if(!root)return problem(0,'function')
    const explicit=root[root.length-1].s==='end'
    const main=/^function\s+([A-Za-z]\w*)\s*=\s*([A-Za-z]\w*)\s*(?:\(\s*\))?$/.exec(root[0].s)
    const binding=/^([A-Za-z]\w*)\s*=\s*functiontests\s*\(\s*localfunctions\s*(?:\(\s*\))?\s*\)$/.exec(root[1]?.s??'')
    if(!main||main[2]!==filename||!binding||binding[1]!==main[1]||root.length!==(explicit?3:2)||!groups.length)
        return problem(root[0].line,loc('Fonction principale ou cas manquant','Invalid main function or missing cases'))
    const seen=new Set<string>()
    const cases:FunctionTest[]=[]
    for(const group of groups){
        const header=group[0]
        const decl=/^function\s+([A-Za-z]\w{0,62})\s*\(\s*([A-Za-z]\w{0,62})\s*\)$/.exec(header.s)
        if(!decl||!/^(?:test\w*|\w*test)$/i.test(decl[1])||seen.has(decl[1])||reserved.test(decl[2]))
            return problem(header.line,loc('Préparation, auxiliaire ou déclaration','Fixture, helper or declaration')+' · '+header.text)
        if((group[group.length-1].s==='end')!==explicit)
            return problem(header.line,loc('Délimiteurs end incohérents','Inconsistent end delimiters'))
        const [,name,receiver]=decl
        seen.add(name)
        const receiverAccess=new RegExp('\\b'+receiver+'\\b')
        const lines:string[]=[]
        const item:FunctionTest={line:header.line,name}
        let checks=0
        for(const row of group.slice(1,explicit?-1:undefined)){
            const assignment=/^([A-Za-z]\w*)\s*=(?!=)\s*\S/.exec(row.s)
            const translated=check(row,receiver)
            let instruction:string|undefined
            if(translated){checks++;instruction=translated}
            else if(assignment&&!reserved.test(assignment[1])&&assignment[1]!==receiver)instruction=row.text+';'
            // Reject testCase access inside operands, synthetic references and
            // control flow rather than accidentally skipping a verification.
            if(!instruction||/\b(?:mfvActual|mfvExpected|return|break|continue|function|eval|evalin|assignin)\b/.test(row.s)||
                receiverAccess.test(mask(instruction))){
                item.error=loc('Instruction de test non prise en charge','Unsupported test statement')+' · '+row.text
                item.line=row.line
                break
            }
            lines[row.line-header.line]=(lines[row.line-header.line]??'')+instruction
        }
        if(!item.error&&!checks)item.error=loc('Aucune vérification prise en charge','No supported verification')
        if(!item.error)item.code=lines.join('\n')
        cases.push(item)
    }
    return cases
}
