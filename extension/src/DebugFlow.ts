// Only split a complete top-level block if every control boundary is
// unambiguous. Compact/mixed control statements keep Rust's atomic execution.
export type Unit = {line:number, code:string, words:string[]}
export type Step = {
    line:number, code:string
    op?:'if'|'while'|'for'|'break'|'continue'|'jump'
    target?:number, iterator?:string
    atomic?:{code:string, after:number}
}
type Block = {kind:'if'|'while'|'for', start:number, guard?:number, exits:number[]}
const structural=new Set(['switch','case','otherwise','try','catch','if','elseif','else',
    'end','for','while','break','continue'])

export function lower(units:Unit[], base:number, original:string):Step[]|undefined {
    const steps:Step[]=[], stack:Block[]=[]
    const pc=()=>base+steps.length
    const at=(index:number)=>steps[index-base]
    for(const {line,code,words} of units){
        if(!words.some(w=>structural.has(w))){
            steps.push({line,code})
            continue
        }
        if(words.length!==1)return
        const word=words[0], text=code.trim(), top=stack[stack.length-1]
        if(!text.startsWith(word))return
        if(word==='if'||word==='while'||word==='for'){
            if(stack.length>=16)return
            stack.push({kind:word,start:pc(),guard:pc(),exits:[]})
            if(word==='for'){
                const match=/^for\s+([A-Za-z]\w{0,62})\s*=(?!=)\s*([\s\S]+)$/.exec(text)
                if(!match)return
                steps.push({line,code:match[2],op:word,iterator:match[1]})
            }else steps.push({line,code:'if'+text.slice(word.length),op:word})
            continue
        }
        if(word!=='elseif'&&!/^\s*[,;]?\s*(?:%.*)?$/.test(text.slice(word.length)))return
        if(word==='else'||word==='elseif'){
            if(top?.kind!=='if'||top.guard===undefined)return
            // A taken branch jumps past the remaining alternatives.
            top.exits.push(pc())
            steps.push({line:0,code:'',op:'jump'})
            at(top.guard).target=pc()
            top.guard=word==='else'?undefined:pc()
            if(word==='elseif')steps.push({line,code:'if'+text.slice(word.length),op:'if'})
        }else if(word==='end'){
            if(!top)return
            if(top.kind!=='if')steps.push({line:0,code:'',op:'jump',target:top.start})
            if(top.guard!==undefined)at(top.guard).target=pc()
            for(const exit of top.exits)at(exit).target=pc()
            stack.pop()
        }else if(word==='break'||word==='continue'){
            let i=stack.length-1
            while(i>=0&&stack[i].kind==='if')i--
            if(i<0)return
            steps.push({line,code,op:word,target:stack[i].start})
        }else return
    }
    if(stack.length||!steps.length||!steps[0].op)return
    steps[0].atomic={code:original,after:pc()}
    return steps
}
