// Conservative lexical checks only. No interpreter, resolver I/O or evaluation here.
export interface Scope {
    onCall?: (name:string)=>void
    names: ReadonlySet<string>
    binaries: ReadonlyMap<string,string>
    compiled?: (name:string)=>string|undefined
}
export type Finding = {
    start:number
    length:number
    code:'MFV_UNKNOWN'|'MFV_DYNAMIC'|'MFV_BINARY'|'MFV_UNSUPPORTED'|'MFV_SHAPE'
    message:string
}
export const warning=(f:Finding)=>f.code!=='MFV_UNKNOWN' && f.code!=='MFV_DYNAMIC'

/** Mask quoted text and comments without shifting UTF-16 offsets. Preserve transposes. */
export function mask(source:string) {
    const lines=source.split(/(\r\n?|\n)/)
    let blocks=0
    for(let i=0;i<lines.length;i+=2){
        const line=lines[i], trim=line.trim()
        if(trim==='%{')blocks++
        if(blocks){
            if(trim==='%}')blocks--
            lines[i]=' '.repeat(line.length)
            continue
        }
        let start=0, result=''
        for(let j=0;j<line.length;j++){
            const quote=line[j]
            const more=line.startsWith('...',j)
            if(quote==='%' || more){
                result+=line.slice(start,j)+' '.repeat(line.length-j)
                start=line.length
                if(more && i+1<lines.length)lines[i+1]=' '.repeat(lines[i+1].length)
                break
            }
            if(quote!=='"' && quote!=="'")continue
            if(quote==="'" && j && /[\w)\]}'.]/.test(line[j-1]))continue
            result+=line.slice(start,j)
            const a=j++
            while(j<line.length){
                if(line[j]!==quote)j++
                else if(line[j+1]===quote)j+=2
                else break
            }
            start=Math.min(j+1,line.length)
            // Placeholder prevents strings from becoming numeric literals or blank arguments.
            result+='?'.repeat(start-a)
        }
        lines[i]=result+line.slice(start)
    }
    return lines.join('')
}

export function* statements(text:string){
    let start=0,depth=0
    for(let i=0;i<=text.length;i++){
        const c=text[i]
        if(c==='('||c==='['||c==='{')depth++
        if(c===')'||c===']'||c==='}')depth=Math.max(0,depth-1)
        if(i===text.length||(!depth&&(c===';'||c===','||c==='\n'||c==='\r'))){
            const raw=text.slice(start,i)
            const s=raw.trim()
            if(s)yield {s,offset:start+raw.length-raw.trimStart().length}
            start=i+1
        }
    }
}

type Shape=[number,number]
function shape(expr:string,known:Map<string,Shape>,variables:Set<string>,local:Set<string>):Shape|undefined{
    const ctor=/^(zeros|ones|eye)\s*\(\s*(\d+)\s*(?:,\s*(\d+)\s*)?\)$/.exec(expr)
    if(ctor&&!variables.has(ctor[1])&&!local.has(ctor[1])){
        const r=Number(ctor[2]), c=Number(ctor[3]??ctor[2])
        if(r>0&&c>0&&Number.isSafeInteger(r)&&Number.isSafeInteger(c))return [r,c]
    }
    if(expr.startsWith('[')&&expr.endsWith(']')){
        const rows=expr.slice(1,-1).trim().split(/;|\r\n?|\n/)
        let cols=0
        for(const row of rows){
            const values=row.trim().split(/,|\s+/).filter(Boolean)
            if(!values.length||cols&&cols!==values.length)return
            if(values.some(v=>!/^[-+]?(?:\d+\.?\d*|\.\d+)(?:[eE][+-]?\d+)?$/.test(v)))return
            cols=values.length
        }
        return [rows.length,cols]
    }
    return known.get(expr)
}

const declaration=/^function\s+(?:(?:\[[^\]]*\]|\w+)\s*=\s*)?([a-zA-Z]\w*)(?:\s*\(([^)]*)\))?/
const flow=/^(?:if|else|elseif|for|while|parfor|switch|case|otherwise|try|catch|end|classdef|clear|clearvars|load|global|persistent|eval|evalin|assignin)\b/
const unsupported=new Set(('mex mexext loadlibrary calllib javaObject javaMethod actxserver parpool gpuArray '+
    'simulink open_system new_system close_system load_system save_system add_block add_line find_system set_param get_param sim').split(' '))
const dynamic=new Set(['eval','evalin','assignin','str2func','run'])
const language=new Set(('if elseif for while switch case catch parfor function properties methods events arguments enumeration '+
    'true false ischar strcmp ctranspose exist narginchk nargoutchk clear clearvars clc close return break continue').split(' '))

export function analyzeCompatibility(source:string,scope:Scope,fr:boolean,limit=100){
    const select=(a:string,b:string)=>fr?a:b
    const code=mask(source)
    const local=new Set<string>()
    for(const {s} of statements(code)){
        const decl=declaration.exec(s)
        if(decl)local.add(decl[1])
    }
    const findings:Finding[]=[]
    let section:''|'properties'|'arguments'=''
    // Only skip known declaration syntax. Keep checking calls in defaults.
    const bounds=new Set(['mustBeInRange','mustBeGreaterThan','mustBeGreaterThanOrEqual',
        'mustBeLessThan','mustBeLessThanOrEqual'])
    const variables=new Set<string>(), known=new Map<string,Shape>()
    const addVars=(s:string)=>{for(const n of s.match(/[a-zA-Z]\w*/g)??[]){variables.add(n);known.delete(n)}}
    for(const {s,offset} of statements(code)){
        if(findings.length>=limit)break
        const decl=declaration.exec(s)
        if(decl){
            variables.clear()
            known.clear()
            addVars(decl[2]??'')
            continue
        }
        if(/^arguments(?:\s*\([^)]*\))?$/.test(s)){
            section='arguments'
            if(!/^arguments(?:\s*\(\s*(?:Input(?:\s*,\s*Repeating)?|Repeating|Output)\s*\))?$/.test(s)){
                findings.push({start:offset,length:9,code:'MFV_UNSUPPORTED',message:select(
                    'Attributs arguments non pris en charge. Utilisez Input, Repeating ou Output.',
                    'Unsupported arguments attributes. Use Input, Repeating or Output.')})
            }
            continue
        }
        if(/^properties(?:\s*\([^)]*\))?$/.test(s)){section='properties';continue}
        if(section&&s==='end'){section='';continue}
        const field=section?/^([a-zA-Z]\w*)(\.[a-zA-Z]\w*)?/.exec(s):null
        if(section==='arguments'&&field?.[2]){
            findings.push({start:offset,length:field[0].length,code:'MFV_UNSUPPORTED',message:select(
                'Les arguments nom-valeur ne sont pas pris en charge. Utilisez une entrée positionnelle.',
                'Name-value declarations are unsupported. Use a positional input.')})
            if(findings.length>=limit)break
        }
        if(flow.test(s))known.clear()
        if(/^classdef\b/.test(s))continue
        const loop=/^(?:par)?for\s+([a-zA-Z]\w*)\s*=/.exec(s)
        if(loop)addVars(loop[1])
        const lhs=/^([a-zA-Z]\w*|\[[^\]]+\])\s*=(?!=)\s*/.exec(s)
        const rhs=lhs?s.slice(lhs[0].length):s
        const pos=offset+(lhs?.[0].length??0)
        // Indexed assignments may resize a matrix, invalidating a prior inference.
        if(!lhs){
            const write=/^([a-zA-Z]\w*)\s*[({.].*(?<![<>~=])=(?!=)/s.exec(s)
            if(write)addVars(write[1])
        }
        const star=rhs.indexOf('*')
        let inferred:Shape|undefined
        if(star>0&&rhs[star-1]!=='.'&&star===rhs.lastIndexOf('*')){
            const a=shape(rhs.slice(0,star).trim(),known,variables,local)
            const b=shape(rhs.slice(star+1).trim(),known,variables,local)
            if(a&&b&&a[0]*a[1]!==1&&b[0]*b[1]!==1){
                const sizes=a.join('×')+' * '+b.join('×')
                if(a[1]!==b[0]){
                    findings.push({start:pos+star,length:1,code:'MFV_SHAPE',message:
                        select('Produit matriciel incompatible, ','Incompatible matrix product, ')+sizes+
                        select('. Vérifiez les dimensions internes.','. Check the inner dimensions.')})
                }else inferred=[a[0],b[1]]
            }
        }else if(lhs)inferred=shape(rhs,known,variables,local)
        const params=new Set<string>()
        for(const m of rhs.matchAll(/@\s*\(([^)]*)\)/g))for(const n of m[1].match(/\w+/g)??[])params.add(n)
        if(scope.onCall){
            for(const q of rhs.matchAll(/\b(dsp|comm|Simulink|simscape)\.([A-Za-z]\w*)\s*\(/g)){
                if(!variables.has(q[1])&&rhs[q.index!-1]!=='.')scope.onCall(q[1]+'.'+q[2])
            }
        }
        for(const match of rhs.matchAll(/\b([a-zA-Z]\w*)\s*\(/g)){
            if(findings.length>=limit)break
            const name=match[1],idx=match.index!
            if(field&&!lhs&&(idx===0||bounds.has(name)&&rhs.slice(0,idx).includes('{')&&
                !rhs.slice(0,idx).includes('=')))continue
            if(name.length>256||language.has(name)||variables.has(name)||params.has(name)||local.has(name))continue
            if(idx>0&&rhs[idx-1]==='.')continue
            scope.onCall?.(name)
            if(scope.names.has(name))continue
            const hit={start:pos+idx,length:name.length}
            const binary=scope.binaries.get(name)??scope.compiled?.(name)
            if(binary)findings.push({...hit,code:'MFV_BINARY',message:binary+select(
                ' nécessite une source .m compatible. MEX et P-code ne sont pas exécutés.',
                ' needs a compatible .m source. MEX and P-code cannot be executed.')})
            else if(unsupported.has(name))findings.push({...hit,code:'MFV_UNSUPPORTED',message:name+
                select(' est absent du moteur intégré. Vérifiez la dépendance.',
                    ' is absent from the bundled engine. Check the dependency.')})
            else if(dynamic.has(name))findings.push({...hit,code:'MFV_DYNAMIC',message:name+
                select(' utilise une cible dynamique à vérifier manuellement.',
                    ' uses a dynamic target. Check it manually.')})
            else findings.push({...hit,code:'MFV_UNKNOWN',message:name+select(
                ' non résolu. Vérifiez la fonction .m, la bibliothèque active ou une variable indexée.',
                ' unresolved. Check for a .m function, an active library or an indexed variable.')})
        }
        if(lhs){
            addVars(lhs[1])
            if(inferred&&lhs[1][0]!=='[')known.set(lhs[1],inferred)
        }
    }
    return findings
}
