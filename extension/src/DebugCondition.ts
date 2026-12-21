// Conditions never reach a JavaScript evaluator, MATLAB parser or file resolver.
// Only named doubles or their elements may be read from a paused Rust session.
export type Read = {
    (name:string,row?:number,col?:number):Promise<number>
    shape:(name:string)=>[number,number]
    has:(name:string)=>boolean
}
type Expression = (read:Read)=>Promise<number>
export type Breakpoint = {test?:Expression,warned?:boolean,hit?:()=>boolean,log?:(read:Read)=>Promise<string>}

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
export function breakpoint(condition:unknown,count?:unknown,message?:unknown):Breakpoint|undefined{
    const point=predicate(condition)
    if(!point)return
    if(count!==undefined&&count!==''){
        if(typeof count!=='string'||count.length>32)return
        const match=/^\s*(>=|==|%)?\s*([1-9]\d{0,8})\s*$/.exec(count)
        if(!match)return
        const [,op,value]=match,n=Number(value)
        let hits=0
        point.hit=()=>op==='%'?++hits%n===0:op==='>='?++hits>=n:++hits===n
    }
    if(message!==undefined){
        if(typeof message!=='string'||!message||message.length>512||/[\x00-\x1f]/.test(message))return
        const parts=message.split(/(\{[^{}]*\})/)
        if(parts.length>17)return
        const fields:Expression[]=[]
        for(const [i,p] of parts.entries()){
            if(i%2===0){if(/[{}]/.test(p))return;continue}
            const expr=predicate(p.slice(1,-1))?.test
            if(!expr)return
            fields.push(expr)
        }
        point.log=async read=>{
            let result=parts[0]
            for(const [i,expr] of fields.entries())result+=String(await expr(read))+parts[2*i+2]
            return result
        }
    }
    return point
}

function predicate(condition:unknown):Breakpoint|undefined{
    if(condition===undefined||condition==='')return {}
    if(typeof condition!=='string'||condition.length>256)return
    const token=/[ \t]*([A-Za-z]\w{0,62}|(?:\d+\.?\d*|\.\d+)(?:[eE][+-]?\d+)?|&&|\|\||~=|==|<=|>=|[(),+*/~<>-])/y
    const text=condition.trimEnd(),tokens:string[]=[]
    while(token.lastIndex<text.length){
        const next=token.exec(text)
        if(!next||tokens.length>=64)return
        tokens.push(next[1])
    }
    let at=0
    function parse(min:number,limit?:Expression):Expression|undefined{
        const first=tokens[at++]
        if(!first)return
        let left:Expression
        if(first==='('){
            const sub=parse(1,limit)
            if(!sub||tokens[at++]!==')')return
            left=sub
        }else if(first==='~'||first==='-'||first==='+'){
            const sub=parse(6,limit)
            if(!sub)return
            left=async read=>{
                const x=await sub(read)
                return first==='~'?Number(!x):first==='-'?-x:x
            }
        }else if(first==='end'){
            if(!limit)return
            left=limit
        }else if(/^[A-Za-z]/.test(first)){
            if(tokens[at]==='('){
                if(/^(system|eval|evalin|assignin|feval|run|delete|load|save)$/.test(first))return
                at++
                const start=at
                // Bind end to the innermost matrix. The selected axis becomes
                // known after parsing an optional second subscript.
                let col:Expression|undefined
                const row=parse(1,async read=>{
                    const [rows,cols]=read.shape(first)
                    return col?rows:rows*cols
                })
                if(!row)return
                if(tokens[at]===','){
                    at++
                    col=parse(1,async read=>read.shape(first)[1])
                    if(!col)return
                }
                if(tokens[at++]!==')')return
                // Metadata queries accept a single bare variable and, for
                // size, an explicit axis. A variable named size still indexes.
                const name=tokens[start],axis=tokens[start+2]
                const metadata=/^[A-Za-z]\w*$/.test(name)&&
                    (first==='size'?at===start+4&&tokens[start+1]===','&&/^[12]$/.test(axis):
                        at===start+2&&(first==='numel'||first==='length'))
                left=async read=>{
                    if(!read.has(first)){
                        if(metadata){
                            const [rows,cols]=read.shape(name)
                            if(first==='size')return axis==='1'?rows:cols
                            return first==='numel'?rows*cols:rows*cols?Math.max(rows,cols):0
                        }
                        if(first==='abs'&&!col)return Math.abs(await row(read))
                        if(first==='mod'&&col){
                            const x=await row(read),y=await col(read)
                            if(!Number.isSafeInteger(x)||!Number.isSafeInteger(y))throw Error('Integer operands required')
                            const r=y===0?x:x%y
                            return r&&Math.sign(r)!==Math.sign(y)?r+y:r
                        }
                    }
                    return read(first,await row(read),await col?.(read))
                }
            }else left=read=>read(first)
        }else{
            const n=Number(first)
            if(!Number.isFinite(n))return
            left=async()=>n
        }
        for(;;){
            const op=tokens[at],entry=operators.get(op)
            if(!entry||entry[0]<min)return left
            at++
            const prior:Expression=left,right=parse(entry[0]+1,limit)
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
