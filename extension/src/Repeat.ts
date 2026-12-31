// The first execution always goes through Rust (including syntax validation).
export function constantSettings(source:string){
    if(source.length>512)return false
    source=source.trimEnd()
    if(!source.endsWith(';')||source.includes('...'))return false
    const lines=source.slice(0,-1).split(';')
    return lines.every(line=>/^\s*[a-zA-Z]\w{0,62}\s*=\s*[\d.+*/^()\s-]+$/.test(line) ||
        /^\s*[a-zA-Z]\w{0,62}\s*=\s*[+-]?(?:\d+(?:\.\d*)?|\.\d+)[eE][+-]?\d+\s*$/.test(line))
}

// Only straight-line assignments with no free inputs. Each identifier must
// have been assigned earlier here, or be an unshadowed numeric builtin.
// Check eligibility lazily so a changing script never pays for tokenization.
const pureCalls=new Set(['reshape','sin','cos','sqrt','abs','svd','rank','norm',
    'cond','sum','mean','prod','zeros','ones','eye','linspace','transpose','diag',
    'single','double','logical','complex','real','imag','conj','exp','log','tan',
    'floor','ceil','round','fix','min','max','mtimes'])

// For eligibility checks only. Keep the exact, already validated source
// as the cache key. A row separator in a matrix is not a new statement.
function assignments(body:string){
    if(!body.includes('['))return body.split(';')
    const stack:string[]=[]
    let start=0
    const lines:string[]=[]
    for(let i=0;i<body.length;i++){
        const c=body[i]
        if(c==='('||c==='[')stack.push(c)
        else if(c===')'||c===']'){
            if(stack.pop()!==(c===')'?'(':'['))return
        }else if(c===';'){
            if(!stack.length){
                lines.push(body.slice(start,i))
                start=i+1
            }else if(stack[stack.length-1]!=='[')return
        }
    }
    if(stack.length)return
    lines.push(body.slice(start))
    return lines
}
export function closedAssignments(source:string,vars:{name:string}[]){
    const body=source.trimEnd()
    if(source.length>512||!body.endsWith(';')||body.includes('...'))return false
    const lines=assignments(body.slice(0,-1))
    if(!lines)return false
    const written=new Set<string>()
    for(const line of lines){
        const parts=/^([A-Za-z]\w{0,62})[ \t]*=([ \t\w.+*/^():,;\[\]-]+)$/.exec(line.trim())
        if(!parts||pureCalls.has(parts[1]))return false
        let depth=0
        for(const c of parts[2]){
            if(c==='('||c==='[')depth++
            if((c===')'||c===']')&&--depth<0)return false
            if(c===','&&!depth)return false
        }
        if(depth)return false
        for(const token of parts[2].matchAll(/[A-Za-z_]\w*/g)){
            const name=token[0]
            if(written.has(name))continue
            if(!pureCalls.has(name)||!parts[2].slice(token.index+name.length).trimStart().startsWith('(')
                ||vars.some(v=>v.name===name))return false
        }
        written.add(parts[1])
    }
    return [...written].every(name=>vars.some(v=>v.name===name))
}

// Only replay a final read of a local value or one element. All assignments
// must be closed, including the value displayed. The host still writes the
// complete text for every invocation. No project lookup or free input.
export function closedDisplay(source:string,vars:{name:string}[]){
    if(source.length>512||vars.some(v=>v.name==='disp'))return false
    const end=source.trimEnd().replace(/;$/,'').trimEnd()
    const cut=end.lastIndexOf(';')+1
    if(!cut)return false
    const last=end.slice(cut).trim()
    const prefix=end.slice(0,cut)
    if(/^disp[ \t]*\([ \t]*'[^'\r\n]*'[ \t]*\)$/.test(last))
        return closedAssignments(prefix,vars)
    const match=/^disp\s*\(\s*([A-Za-z]\w{0,62})(?:\s*\(\s*\d+(?:\s*,\s*\d+)?\s*\))?\s*\)$/.exec(last)
    if(!match)return false
    return closedAssignments(prefix,vars)&&prefix.split(';').some(line=>line.split('=',1)[0].trim()===match[1])
}
