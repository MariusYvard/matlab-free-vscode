import {mask,statements} from './CompatibilityScan'

export type Statement={s:string,text:string,line:number}
export type Method={name:string,receiver:string,line:number,body:Statement[],parameters:string[]}
export type TestSuite={
    cases:Method[]
    setup?:Method
    teardown?:Method
    setupOnce?:Method
    teardownOnce?:Method
    properties?:Set<string>
}
export type Issue={line:number,reason:string}
const method=/^function\s+([A-Za-z]\w{0,62})\s*\(\s*([A-Za-z]\w{0,62})\s*(?:,\s*([A-Za-z]\w{0,62})\s*(?:,\s*([A-Za-z]\w{0,62})\s*)?)?\)$/

// A restricted grammar, never load a class or call user code at discovery.
export function parseSuite(source:string,filename:string,fr:boolean):TestSuite|Issue|undefined{
    const code=mask(source)
    const isClass=/^\s*classdef\b/.test(code)&&/\bmatlab\.unittest\.TestCase\b/.test(code)
    if(!isClass&&(!/^\s*function\b/.test(code)||!/\bfunctiontests\s*\(/.test(code)))return
    const loc=(a:string,b:string)=>fr?a:b
    const bad=(row?:Statement):Issue=>({line:row?.line??0,reason:loc('Déclaration ou structure non prise en charge','Unsupported declaration or structure')+(row?' · '+row.text:'')})
    // mask() normally hides the text following an ellipsis. Reject continuations
    // in code, including ones that might otherwise conceal a whole assertion.
    const visible=source.includes('...')?mask(source.replace(/\.\.\./g,'###')):code
    let cursor=0,line=0
    const rows:Statement[]=[]
    for(const {s,offset} of statements(visible)){
        if(rows.length===1024)return {line,reason:loc('Plus de 1 024 instructions','Over 1,024 statements')}
        for(;cursor<offset;cursor++){
            if(source[cursor]==='\n'||source[cursor]==='\r'&&source[cursor+1]!=='\n')line++
        }
        const text=source.slice(offset,offset+s.length)
        if(/[\r\n]/.test(text)||s.includes('###'))return {line,reason:loc('Instruction multiligne','Multiline statement')}
        rows.push({s,text,line})
    }

    const suite:TestSuite={cases:[]}
    const seen=new Set<string>()
    let index=0
    const peek=()=>rows[index]?.s
    const parameters=new Map<string,string[]>()
    function add(role:'setup'|'teardown'|'setupOnce'|'teardownOnce'|'test'|'function',explicit:boolean):Issue|undefined{
        const header=rows[index++]
        const match=method.exec(header.s)
        if(!match||seen.has(match[1])||seen.size>=128)return bad(header)
        const [,name,receiver]=match
        const inputs=match.slice(3).filter(Boolean)
        if(inputs.length&&(!isClass||role!=='test'||inputs.includes(receiver)||new Set(inputs).size!==inputs.length))return bad(header)
        seen.add(name)
        if(role==='function'){
            if(name==='setup'||name==='teardown'||name==='setupOnce'||name==='teardownOnce')role=name
            else if(/^(?:test\w*|\w*test)$/i.test(name))role='test'
            else return bad(header)
        }
        const body:Statement[]=[]
        // Unsupported control flow belongs to this case. Keep its closing
        // end distinct so it cannot hide or invalidate unrelated cases.
        let depth=0
        while(index<rows.length&&!/^function\b/.test(peek())){
            if(peek()==='end'){
                if(!depth)break
                depth--
            }else if(/^(?:if|for|while|parfor|switch|try|spmd)\b/.test(peek()))depth++
            body.push(rows[index++])
        }
        if(depth)return bad(header)
        if((peek()==='end')!==explicit)return bad(header)
        if(explicit)index++
        const item={name,receiver,line:header.line,body,parameters:inputs}
        if(role==='test')suite.cases.push(item)
        else if(suite[role])return bad(header)
        else suite[role]=item
    }
    const root=rows[index++]
    if(isClass){
        const cls=/^classdef\s+([A-Za-z]\w*)\s*<\s*matlab\.unittest\.TestCase$/.exec(root.s)
        if(!cls||cls[1]!==filename)return bad(root)
        suite.properties=new Set()
        while(index<rows.length&&peek()!=='end'){
            const block=rows[index++]
            if(/^properties\s*\(\s*TestParameter\s*\)$/.test(block.s)){
                while(index<rows.length&&peek()!=='end'){
                    const prop=rows[index++]
                    const p=/^([A-Za-z]\w{0,62})\s*=\s*\{([^{}]+)\}$/.exec(prop.s)
                    if(!p||parameters.has(p[1])||parameters.size>=32)return bad(prop)
                    const values=p[2].split(',').map(s=>s.trim())
                    if(values.length>32||values.some(v=>v.length>48||!/^[-+]?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][+-]?\d+)?$/.test(v)||!Number.isFinite(Number(v))))return bad(prop)
                    parameters.set(p[1],values)
                }
            }else if(block.s==='properties'){
                while(index<rows.length&&peek()!=='end'){
                    const prop=rows[index++]
                    if(!/^[A-Za-z]\w{0,62}$/.test(prop.s)||suite.properties.has(prop.s)||
                        suite.properties.size>=128||/^(?:verify|assert|assume|fatalAssert)/.test(prop.s))return bad(prop)
                    suite.properties.add(prop.s)
                }
            }else{
                const match=/^methods\s*\(\s*(Test|TestMethodSetup|TestMethodTeardown|TestClassSetup|TestClassTeardown)\s*\)$/.exec(block.s)
                if(!match)return bad(block)
                const role=match[1]==='Test'?'test':match[1]==='TestMethodSetup'?'setup':
                    match[1]==='TestMethodTeardown'?'teardown':match[1]==='TestClassSetup'?'setupOnce':'teardownOnce'
                while(index<rows.length&&peek()!=='end'){
                    const issue=add(role,true)
                    if(issue)return issue
                }
            }
            if(peek()!=='end')return bad(block)
            index++
        }
        if(peek()!=='end'||index!==rows.length-1)return bad(rows[index+1]??root)
        for(const name of seen)if(suite.properties.has(name)||parameters.has(name))return bad(root)
        for(const name of parameters.keys())if(suite.properties.has(name))return bad(root)
        // Expand only data literals. Keep declarations order-independent and
        // bound the total translated input, not just the number of methods.
        const expanded:Method[]=[]
        let statementsLeft=4096,bytesLeft=1024*1024
        for(const item of suite.cases){
            const keys=item.parameters
            if(!keys.length){expanded.push(item);continue}
            const sets:string[][]=[]
            for(const key of keys){
                const values=parameters.get(key)
                if(!values)return bad({s:'',line:item.line,text:key})
                sets.push(values)
            }
            const count=sets.reduce((n,set)=>n*set.length,1)
            statementsLeft-=count*(item.body.length+keys.length)
            bytesLeft-=count*(item.body.reduce((n,row)=>n+row.text.length,0)+keys.length*112)
            if(expanded.length+count>128||statementsLeft<0||bytesLeft<0)return bad(root)
            // Default TestParameter combination is exhaustive. Bind only the
            // validated numeric literals, retaining source lines for failures.
            for(let i=0;i<count;i++){
                const labels:string[]=[]
                const bindings=keys.map((key,j)=>{
                    const set=sets[j],k=j===0?Math.floor(i/(sets[1]?.length??1)):i%set.length
                    const text=key+'='+set[k]
                    labels.push(text+' #'+(k+1))
                    return {s:text,text,line:item.line}
                })
                expanded.push({...item,name:item.name+' ['+labels.join(', ')+']',body:[...bindings,...item.body]})
            }
        }
        if(expanded.length>128)return bad(root)
        suite.cases=expanded
    }else{
        const main=/^function\s+([A-Za-z]\w*)\s*=\s*([A-Za-z]\w*)\s*(?:\(\s*\))?$/.exec(root.s)
        const binding=/^([A-Za-z]\w*)\s*=\s*functiontests\s*\(\s*localfunctions\s*(?:\(\s*\))?\s*\)$/.exec(peek()??'')
        if(!main||main[2]!==filename||!binding||binding[1]!==main[1])return bad(root)
        index++
        const explicit=peek()==='end'
        if(explicit)index++
        while(index<rows.length){
            if(method.exec(peek())?.[1]===filename)return bad(rows[index])
            const issue=add('function',explicit)
            if(issue)return issue
        }
    }
    return suite.cases.length?suite:bad(root)
}
