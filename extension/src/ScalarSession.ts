import { Core } from './Core'

// Admission only. Rust still parses and executes every expression. The host
// never evaluates user-defined code, constructs an array or resolves a name.
const reserved = /^(?:if|else|elseif|for|switch|case|otherwise|while|end|return|try|catch|clear|clc|break|continue|function|classdef|global|persistent|disp|ans|tic|toc|pi|eps|inf|nan|i|j|true|false)$/i
const term = /(?:\d+(?:\.\d+)?|[A-Za-z]\w{0,62})/y
function simple(expr:string, names:Set<string>) {
    let pos=0
    while(pos<expr.length) {
        while(expr[pos]===' ')pos++
        if(expr[pos]==='-'||expr[pos]==='+')pos++
        term.lastIndex=pos
        const part=term.exec(expr)
        if(!part || (/[A-Za-z]/.test(part[0][0]) && !names.has(part[0])))return false
        pos=term.lastIndex
        while(expr[pos]===' ')pos++
        if(pos===expr.length)return true
        if(!'+-*/^'.includes(expr[pos++]))return false
    }
    return false
}

export function acceptsScalars(source:string,known?:Set<string>){
    if(source.length>192 || !/^[a-zA-Z0-9_ .()+*/^;=\-]+$/.test(source))return false
    const parts=source.split(';')
    if(parts.length>6)return false
    const names=new Set(known)
    for(const stmt of parts){
        const line=stmt.trim()
        if(!line)continue
        const print=/^disp\(([^()]+)\)$/.exec(line)
        if(print){
            if(!simple(print[1],names))return false
            continue
        }
        const assignment=/^([A-Za-z]\w{0,62}) *= *(.+)$/.exec(line)
        if(!assignment || reserved.test(assignment[1]) || !simple(assignment[2],names))return false
        names.add(assignment[1])
    }
    return names.size>0 && names.size<=16
}

export class ScalarSession {
    private readonly engine=new Core()
    readonly names=new Set<string>()
    run(source:string) {
        const reply=this.engine.call('run',source)
        this.names.clear()
        for(const v of reply.vars)this.names.add(v.name)
        return reply
    }
    save(){return this.engine.call('save') as Uint8Array}
    matrix(name:string){return this.engine.call('getMatrix',name)}
}
