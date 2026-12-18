// Only horizontal whitespace is edited. The stack is computed from the start
// of the file even when the editor requests a selection.
type Frame = { name:string; branch:boolean; line:number }
type Result = { line:number; text:string }
type Options = { tabSize:number; insertSpaces:boolean }
const openers = new Set(['function','classdef','if','for','parfor','while','switch','try','spmd'])
const sections = new Set(['properties','methods','events','enumeration'])
const branches = new Set(['else','elseif','catch','case','otherwise'])
const words = new Set([...openers,...sections,...branches,'end','arguments','return','break','continue'])
const atom = /(?:0[xX][0-9a-fA-F]+|0[bB][01]+)(?:[su]\d+)?|(?:\d+(?:\.(?![.*^'/\\])\d*)?|\.\d+)(?:[eEdD][+-]?\d+)?[ij]?|[\p{L}_][\p{L}\p{N}_]*|\.[*/^'\\]|[=~<>]=|&&|\|\||./uy
const binary = /^(?:[=+*/\\^&|<>-]|[=~<>]=|&&|\|\||\.[*/^\\])$/
const close:Record<string,string> = {')':'(',']':'[','}':'{'}
const isCloser = (s:string) => s===')'||s===']'||s==='}'
const isSeparator = (s:string) => s===',' || s===';'

export function scanLine(source:string, nesting:string[], continued:boolean) {
    // At statement boundaries a MATLAB command may contain file names,
    // shell syntax and arguments whose spacing is part of their meaning.
    let command=false
    const statement=!continued && !nesting.length
    let atStart=statement, operand=continued, unary=false, afterHandle=false
    let prev='', result='', i=0, more=false, invalid=false
    const statements:string[]=[]
    while(i<source.length) {
        const begin=i
        while(source[i]===' '||source[i]==='\t')i++
        if(i===source.length)break
        const gap=source.slice(begin,i)
        const c=source[i]
        if(c==='%'||source.startsWith('...',i)){
            more=c==='.'
            result+=(result?(command?gap:' '):'')+source.slice(i)
            break
        }
        if(atStart&&c==='!'){
            result+=gap+source.slice(i)
            break
        }
        let value:string, literal=false
        if(c==='"'||(c==="'"&&(!operand||gap.length>0||!prev))){
            const from=i++
            let ended=false
            while(i<source.length){
                if(source[i++]!==c)continue
                if(source[i]===c)i++
                else{ended=true;break}
            }
            if(!ended)invalid=true
            value=source.slice(from,i)
            literal=true
        }else{
            atom.lastIndex=i
            const match=atom.exec(source)
            if(!match){invalid=true;break}
            value=match[0]
            i=atom.lastIndex
        }
        if(atStart&&!isSeparator(value)){
            const rest=source.slice(i)
            // Block words used as variables or in object expressions are not declarations.
            const keyword=words.has(value)&&!/^[ \t]*=(?!=)/.test(rest)
            statements.push(keyword?value:'')
            command=!keyword && /^[\p{L}_]/u.test(value) && /^[ \t]+[^\s=(,;%]/.test(rest)
            atStart=false
        }
        const outer=nesting[nesting.length-1]
        const inArray=outer==='['||outer==='{'
        const prefix=(value==='-'||value==='+')&&(!operand||afterHandle)
        const standalone=prev==='@'&&value==='('
        let space=gap
        if(!command&&prev){
            // Preserve element boundaries, particularly [a -b] vs [a - b].
            if(isSeparator(value))space=''
            else if(isSeparator(prev))space=isCloser(value)?'':' '
            else if(inArray){
                if(prev===outer||value===']'||value==='}')space=''
            }else if(value===')'||prev==='(')space=''
            else if(prefix)space=prev===':'||unary?'':' '
            else if(unary)space=''
            else if(binary.test(prev)||binary.test(value))space=' '
            else if(prev===':'||value===':')space=''
            else if(afterHandle)space=' '
            else if(words.has(prev)&&value==='(')space=' '
            else if(space)space=' '
        }
        result+=space+value
        if(value==='('||value==='['||value==='{')nesting.push(standalone?'@(':value)
        afterHandle=value===')'&&outer==='@('
        if(isCloser(value)){
            if(afterHandle||outer===close[value])nesting.pop()
            else invalid=true
        }
        if(!nesting.length&&isSeparator(value)){
            atStart=true
            command=false
        }
        unary=prefix||value==='~'
        operand=literal||isCloser(value)||value==="'"||value===".'"||
            (/^[\p{L}\p{N}_.]/u.test(value)&&!binary.test(value)&&!words.has(value))||value==='end'
        prev=value
    }
    return {text:invalid?source:result,statements,more,invalid}
}

export function formatMatlab(lines:readonly string[], options:Options, first=0, last=lines.length-1,
    cancelled:()=>boolean=()=>false):Result[] {
    const unit=options.insertSpaces?' '.repeat(Math.min(32,Math.max(1,options.tabSize))):'\t'
    const blocks:Frame[]=[], nesting:string[]=[], edits:Result[]=[]
    let comment=0, more=false, depth=0
    const widths:number[]=[]
    const bodies:string[]=[]
    for(let n=0;n<lines.length;n++){
        if((n&127)===0&&cancelled())return []
        const original=lines[n]
        const trimmed=original.trim()
        if(trimmed==='%{'){comment++;continue}
        if(comment){if(trimmed==='%}')comment--;continue}
        if(!trimmed){bodies[n]='';widths[n]=0;continue}
        const source=original.trimStart()
        const continued:boolean=more||nesting.length>0
        let indent=depth+(continued&&!/^[\])}]/.test(source)?1:0)
        const line:ReturnType<typeof scanLine>=!continued && (trimmed==='end'||trimmed==='else'||trimmed==='otherwise'||trimmed==='try')
            ? {text:trimmed,statements:[trimmed],more:false,invalid:false}
            : scanLine(source,nesting,more)
        if(!source.startsWith('%'))more=line.more
        for(let j=0;j<line.statements.length;j++){
            const word=line.statements[j], top=blocks[blocks.length-1]
            if(word==='end'&&top){
                blocks.pop()
                depth-=top.branch?2:1
                if(!j)indent=depth
            }else if((word==='case'||word==='otherwise')&&top?.name==='switch'){
                if(!top.branch){depth++;top.branch=true}
                if(!j)indent=depth-1
            }else if((word==='catch'&&top?.name==='try')||
                    ((word==='else'||word==='elseif')&&top?.name==='if')){
                if(!j)indent=depth-1
            }else if(openers.has(word)||(sections.has(word)&&top?.name==='classdef')||
                    (word==='arguments'&&top?.name==='function')){
                blocks.push({name:word,branch:false,line:n})
                depth++
            }
        }
        // Refuse malformed inputs with pathological depth instead of allocating
        // a quadratic amount of indentation in the extension host.
        if(depth>256||nesting.length>256)return []
        widths[n]=indent
        bodies[n]=line.text
    }
    // Multiple functions with implicit file boundaries have no matching end.
    // Avoid accumulating indentation between such sibling declarations.
    const implicit=blocks.filter(b=>b.name==='function')
    let sibling=0
    for(let n=0;n<=Math.min(last,lines.length-1);n++){
        while(sibling+1<implicit.length&&n>=implicit[sibling+1].line)sibling++
        if(n<first||bodies[n]===undefined)continue
        const text=unit.repeat(Math.max(0,widths[n]-sibling))+bodies[n]
        if(text!==lines[n])edits.push({line:n,text})
    }
    return edits
}
