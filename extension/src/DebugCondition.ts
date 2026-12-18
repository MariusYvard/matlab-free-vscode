// Conditions never reach a JavaScript evaluator, MATLAB parser or file resolver.
// The only operation on a paused Rust session is a read of a named scalar.
type Read = (name:string)=>Promise<number>
type Expression = (read:Read)=>Promise<number>
export type Breakpoint = {test?:Expression,warned?:boolean}

const operators=new Map<string,[number,(x:number,y:number)=>number]>([
    ['||',[1,(x,y)=>Number(!!x||!!y)]],
    ['&&',[2,(x,y)=>Number(!!x&&!!y)]],
    ['<',[3,(x,y)=>Number(x<y)]],['<=',[3,(x,y)=>Number(x<=y)]],
    ['>',[3,(x,y)=>Number(x>y)]],['>=',[3,(x,y)=>Number(x>=y)]],
    ['==',[3,(x,y)=>Number(x===y)]],['~=',[3,(x,y)=>Number(x!==y)]],
    ['+',[4,(x,y)=>x+y]],['-',[4,(x,y)=>x-y]],
    ['*',[5,(x,y)=>x*y]],['/',[5,(x,y)=>x/y]]
])

// Bound both parsing and work per stop. Invalid or incomplete input must not
// degrade to an unconditional breakpoint. Whitespace never joins tokens.
export function breakpoint(condition:unknown):Breakpoint|undefined{
    if(condition===undefined||condition==='')return {}
    if(typeof condition!=='string'||condition.length>256)return
    const token=/[ \t]*([A-Za-z]\w{0,62}|(?:\d+\.?\d*|\.\d+)(?:[eE][+-]?\d+)?|&&|\|\||~=|==|<=|>=|[()+*/~<>-])/y
    const text=condition.trimEnd(),tokens:string[]=[]
    while(token.lastIndex<text.length){
        const next=token.exec(text)
        if(!next||tokens.length>=64)return
        tokens.push(next[1])
    }
    let at=0
    function parse(min:number):Expression|undefined{
        const first=tokens[at++]
        if(!first)return
        let left:Expression
        if(first==='('){
            const sub=parse(1)
            if(!sub||tokens[at++]!==')')return
            left=sub
        }else if(first==='~'||first==='-'||first==='+'){
            const sub=parse(6)
            if(!sub)return
            left=async read=>{
                const x=await sub(read)
                return first==='~'?Number(!x):first==='-'?-x:x
            }
        }else if(/^[A-Za-z]/.test(first)){
            left=read=>read(first)
        }else{
            const n=Number(first)
            if(!Number.isFinite(n))return
            left=async()=>n
        }
        for(;;){
            const op=tokens[at],entry=operators.get(op)
            if(!entry||entry[0]<min)return left
            at++
            const prior:Expression=left,right=parse(entry[0]+1)
            if(!right)return
            left=async read=>{
                const x=await prior(read)
                if(op==='&&'&&!x)return 0
                if(op==='||'&&x)return 1
                const value=entry[1](x,await right(read))
                if(!Number.isFinite(value))throw Error('Non-finite result')
                return value
            }
        }
    }
    const test=parse(1)
    if(test&&at===tokens.length)return {test}
}
