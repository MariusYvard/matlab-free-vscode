import * as vs from 'vscode'
import {mask} from './CompatibilityScan'
import {readSource, searchDirs, specialDirs, projectIdentifier, wildcardNames} from './ProjectPath'
import {checkRename,search} from './FunctionSearch'

type Decl={name:string, signature:string, start:number, help:string,property?:boolean,writable?:boolean,
    getter?:Decl,setter?:Decl}
export function declarations(text:string,code=mask(text)){
    const list:Decl[]=[]
    for(const m of code.matchAll(/^[ \t]*function\s+(?:(?:\[[^\]]*\]|\w+)\s*=\s*)?([a-zA-Z]\w*)(?:[ \t]*\([^)\n\r]*\))?/gm)){
        if((m[1]==='get'||m[1]==='set')&&code[m.index!+m[0].length]==='.')continue
        const signature=m[0].trim().slice(8).trim().replace(/\s+/g,' ')
        const start=m.index!+m[0].indexOf(m[1],m[0].indexOf('=')>=0?m[0].indexOf('=')+1:m[0].indexOf('function')+8)
        const help=text.slice(m.index!+m[0].length,m.index!+m[0].length+600).match(/^[ \t]*\r?\n\s*%[ \t]*([^\r\n]+)/)?.[1]??''
        list.push({name:m[1],signature,start,help})
    }
    return list
}

// Track delimiter nesting so that commas in matrix literals and inner calls
// never advance the active parameter of an outer call.
export function activeCall(code:string){
    const stack:{name?:string,index:number}[]=[]
    for(let i=0;i<code.length;i++){
        const c=code[i]
        if('([{'.includes(c)){
            let name:string|undefined
            if(c==='(')name=/(?:^|[^\w.])([a-zA-Z]\w*(?:\.[a-zA-Z]\w*){0,4})\s*$/.exec(code.slice(Math.max(0,i-340),i))?.[1]
            stack.push({name,index:0})
        }else if(')]}'.includes(c))stack.pop()
        else if(c===','&&stack.length)stack[stack.length-1].index++
        else if(c===';'&&!stack.length)stack.length=0
    }
    return stack[stack.length-1]
}

export function parameters(signature:string){
    const args=signature.slice(signature.indexOf('(')+1,signature.lastIndexOf(')'))
    if(!signature.includes('(')||!args.trim())return []
    const params:string[]=[]
    let start=0,depth=0
    for(let i=0;i<=args.length;i++){
        if(args[i]==='[')depth++
        if(args[i]===']')depth--
        if(i===args.length||(!depth&&args[i]===',')){
            params.push(args.slice(start,i).trim())
            start=i+1
        }
    }
    return params
}

function position(text:string,offset:number){
    const lines=text.slice(0,offset).split(/\r\n?|\n/)
    return new vs.Position(lines.length-1,lines[lines.length-1].length)
}
const identifier=/^[a-zA-Z]\w{0,255}$/
function word(doc:vs.TextDocument,pos:vs.Position,allowPackage=false,allowProperty=false){
    const range=doc.getWordRangeAtPosition(pos,/[a-zA-Z]\w*/g)
    if(!range)return
    let name=doc.getText(range)
    const offset=doc.offsetAt(range.start)
    const code=mask(doc.getText())
    if(!identifier.test(name)||code.slice(offset,offset+name.length)!==name)return
    let isCall=/^\s*\(/.test(code.slice(offset+name.length))||code[offset-1]==='@'
    if(code[offset-1]==='.'){
        if(!allowPackage)return
        const prefix=/(?:^|[^\w.])((?:[a-zA-Z]\w*\.){1,4})$/.exec(code.slice(Math.max(0,offset-258),offset))?.[1]
        if(!prefix||!projectIdentifier.test(prefix+name))return
        isCall=isCall||code[offset-prefix.length-1]==='@'
        name=prefix+name
    }
    if(!isCall&&!(allowProperty&&name.includes('.'))&&!declarations(doc.getText(),code).some(d=>d.start===offset))return
    return name
}
const bounded=(doc:vs.TextDocument)=>doc.lineCount<50000&&doc.getText().length<=1024*1024
async function dirs(uri:vs.Uri,qualifier?:string){
    if(!vs.workspace.isTrusted||uri.scheme!=='file'||uri.authority)return []
    const special=await specialDirs(uri,qualifier)
    if(qualifier)return special
    const here=vs.Uri.joinPath(uri,'..')
    return [...special.filter(dir=>dir.toString()!==here.toString()),here,...await searchDirs(uri)]
}
// Refuse possible object dispatch when the first package segment is also
// a local assignment, a loop variable or a function argument.
function shadowed(code:string,name:string){
    if(new RegExp('\\b'+name+'[ \\t]*(?:\\.[a-zA-Z]\\w*[ \\t]*)*=(?!=)').test(code))return true
    const word=new RegExp('\\b'+name+'\\b')
    for(const m of code.matchAll(/\[([^\[\]\r\n]*)\]\s*=(?!=)|(?:^[ \t]*function\b[^(;\r\n]*\(|@\s*\()([^()\r\n]*)|\b(?:global|persistent|catch)\s+([^;\r\n]*)/gm)){
        if(word.test(m[1]??m[2]??m[3]))return true
    }
    return new RegExp('\\b'+name+'[ \\t]*\\([^();\\n\\r]*\\)[ \\t]*=(?!=)').test(code)
}

// Only simple leading imports in scripts have a single unambiguous scope.
async function imports(file:vs.Uri,code:string,token:vs.CancellationToken){
    const aliases=new Map<string,string|undefined>()
    if(/^\s*(?:classdef|function)\b/m.test(code))return aliases
    const packages:string[]=[]
    let count=0
    for(const line of code.split(/\r?\n/)){
        if(!line.trim())continue
        if(!/^\s*import\s+/.test(line))break
        const name=/^\s*import\s+([\w.]+\*?)\s*;?\s*$/.exec(line)?.[1]
        if(!name||!name.includes('.')||++count>32)return
        if(name.endsWith('.*'))packages.push(name.slice(0,-2))
        else{
            const leaf=name.split('.').pop()!
            if(!projectIdentifier.test(name)||aliases.has(leaf))return
            aliases.set(leaf,name)
        }
    }
    if(packages.length){
        const explicit=new Set(aliases.keys())
        try{
            for(const full of await wildcardNames(file,packages,async(dir,name)=>{
                if(token.isCancellationRequested)throw Error('Cancelled')
                return visibleClassFolder(dir,name)
            })){
                const leaf=full.split('.').pop()!
                if(!explicit.has(leaf))aliases.set(leaf,aliases.has(leaf)?undefined:full)
            }
        }catch{return}
    }
    return aliases
}

type Member=Decl & {line:number,last:number,exposed:boolean,instance:boolean,constructorVisible:boolean,external?:boolean}

// Keep class navigation independent of execution and rename. Only
// public static methods are callable through a class name. Nested functions
// and code following the class must not be exposed as methods.
export function classOutline(text:string){
    if(text.length>1024*1024||!text.includes('classdef'))return
    const code=mask(text)
    if(!/^\s*classdef\b/.test(code))return
    const lines=code.split(/\r?\n/)
    if(lines.length>50000)return
    const first=lines.findIndex(s=>s.trim())
    const header=/^\s*classdef\s+(?:\([^)]*\)\s*)?([a-zA-Z]\w*)\b/.exec(lines[first])
    if(!header)return
    const name=header[1]
    // Multiple inheritance and continued headers need full MATLAB dispatch.
    const parent=/^\s*<\s*([A-Za-z]\w*(?:\.[A-Za-z]\w*){0,4})\s*$/.exec(lines[first].slice(header[0].length))?.[1]
    const start=code.indexOf(lines[first])+header[0].length-name.length
    const methods:Member[]=[]
    const properties:Member[]=[]
    const getters=new Map<string,Decl>(),setters=new Map<string,Decl>()
    const stack=['classdef']
    let writable=false,implicit=true
    let exposed=false,instance=false,offset=code.indexOf(lines[first])+lines[first].length+1
    for(let i=first+1;i<lines.length;i++){
        if(code[offset-1]==='\r')offset++
        const row=lines[i].trim()
        const at=offset
        offset+=lines[i].length+1
        if(!row)continue
        if(/^end\s*[;,]?\s*$/.test(row)){
            if(stack.length===3&&stack[2]==='function')methods[methods.length-1].last=i
            stack.pop()
            if(!stack.length){
                for(const property of properties){
                    property.getter=getters.get(property.name)
                    if(property.writable)property.setter=setters.get(property.name)
                }
                return {name,parent,start,line:first,last:i,methods,properties,implicit,hasHelpers:!!code.slice(offset).trim()}
            }
        }else if(stack.length===1){
            const block=/^(methods|events|properties|enumeration)\b(?:\s*\(([^()]*)\))?\s*$/.exec(row)
            if(!block)return
            const attributes=(block[2]??'').split(',').map(s=>s.trim())
            exposed=attributes.some(s=>/^Static(?:\s*=\s*true)?$/.test(s))&&
                attributes.every(s=>/^(?:Static(?:\s*=\s*true)?|Access\s*=\s*public|Sealed)$/.test(s))
            instance=attributes.every(s=>/^(?:Access\s*=\s*public|Sealed|Static\s*=\s*false)?$/.test(s))
            if(block[1]==='properties'){
                // Reading a property does not require public setter access.
                instance=attributes.every(s=>/^(?:(?:Get)?Access\s*=\s*public|SetAccess\s*=\s*(?:public|private|protected)|(?:Dependent|Transient|Constant)(?:\s*=\s*true)?)?$/.test(s))
                exposed=instance&&attributes.some(s=>/^Constant\b/.test(s))
                writable=instance&&!exposed&&!attributes.some(a=>/^SetAccess\s*=\s*(private|protected)$/.test(a))
            }
            stack.push(block[1])
        }else if(stack.length===2&&stack[1]==='properties'){
            // Only a single, complete declaration on a physical line. Retain
            // hidden names so an ancestor cannot accidentally re-expose them.
            const key=/^([A-Za-z]\w{0,62})\b/.exec(row)?.[1]
            if(!key)continue
            if(properties.length>=256)return
            const visible=/^[A-Za-z]\w*(?:\s*\([^()]*\))?(?:\s+[A-Za-z]\w*(?:\.[A-Za-z]\w*)*)?(?:\s*\{[^{}]*\})?(?:\s*=.*)?\s*;?$/.test(row)
            const signature=row.split('=')[0].replace(/;$/,'').trim()
            properties.push({name:key,signature,start:at+lines[i].indexOf(key),help:'',line:i,last:i,property:true,writable,
                instance:visible&&instance,exposed:visible&&exposed,constructorVisible:false})
        }else if(stack.length===2&&stack[1]==='methods'){
            if(!/^function\b/.test(row)){
                const prototype=/^(?:(?:\[[^\]]*\]|\w+)\s*=\s*)?([A-Za-z]\w{0,62})\s*\([^()]*\)\s*;?$/.exec(row)
                // An unsupported prototype may declare a restricted method.
                // Do not infer visibility from sibling filenames in that case.
                if(!prototype){implicit=false;continue}
                if(methods.length>=256)return
                methods.push({name:prototype[1],signature:row,start:at+lines[i].indexOf(prototype[1],lines[i].indexOf('=')+1),
                    line:i,last:i,help:'',external:true,exposed,instance,constructorVisible:false})
                continue
            }
            const accessor=/^function\s+(?:(?:\[[^\]]*\]|\w+)\s*=\s*)?(get|set)\.([A-Za-z]\w{0,62})\s*\([^()]*\)\s*;?$/.exec(row)
            if(accessor){
                const collection=accessor[1]==='get'?getters:setters
                if(collection.has(accessor[2])||collection.size>=256)return
                if(instance)collection.set(accessor[2],{name:accessor[2],start:at+lines[i].indexOf(accessor[1]+'.'),
                    signature:row.slice(8).trim(),help:''})
                stack.push('accessor')
                continue
            }
            const decl=declarations(lines[i],lines[i])[0]
            if(!decl||methods.length>=256)return
            const help=text.slice(at+lines[i].length,at+lines[i].length+600).match(/^\r?\n\s*%[ \t]*([^\r\n]+)/)?.[1]??''
            methods.push({...decl,start:at+decl.start,help,line:i,last:i,exposed,instance:instance&&decl.name!==name,
                constructorVisible:(instance||exposed)&&decl.name===name})
            stack.push('function')
        }else if(stack.length>=3&&/^(?:function|if|for|parfor|while|switch|try|arguments|spmd)\b/.test(row)){
            stack.push('block')
        }
    }
}

// Directory links and legacy @-folder constructors without classdef are
// outside the read-only navigation contract.
async function classFolderSource(dir:vs.Uri,name:string){
    const folder=vs.Uri.joinPath(dir,'@'+name)
    if(!vs.workspace.isTrusted||!vs.workspace.getWorkspaceFolder(folder))return
    try{
        if((await vs.workspace.fs.stat(folder)).type!==vs.FileType.Directory)return
        const uri=vs.Uri.joinPath(folder,name+'.m')
        const source=await readSource(uri)
        if(source!==undefined&&/^\s*classdef\b/.test(mask(source)))return {folder,uri,source}
    }catch{return}
}

async function visibleClassFolder(dir:vs.Uri,name:string){
    const owner=await classFolderSource(dir,name)
    const cls=owner&&classOutline(owner.source)
    return cls?.name===name&&constructible(cls)
}

async function findClass(file:vs.Uri,code:string,path:string,token:vs.CancellationToken){
    if(!projectIdentifier.test(path)||shadowed(code,path.split('.')[0]))return
    if(!path.includes('.')&&code.includes('import')){
        const aliases=await imports(file,code,token)
        if(!aliases||aliases.has(path)&&!aliases.get(path))return
        path=aliases.get(path)??path
    }
    const parts=path.split('.'),name=parts.pop()!
    for(const dir of await dirs(file,parts.join('.'))){
        if(token.isCancellationRequested)return
        const uri=vs.Uri.joinPath(dir,name+'.m')
        const source=await readSource(uri)
        const location=source===undefined?await classFolderSource(dir,name):{uri,source,folder:undefined}
        if(!location)continue
        const cls=classOutline(location.source)
        if(cls?.name===name)return {cls,...location}
        return
    }
}

type Owner=NonNullable<Awaited<ReturnType<typeof findClass>>>
function constructible(cls:Owner['cls']){
    const constructors=cls.methods.filter(m=>m.name===cls.name)
    return constructors.length===0||constructors.length===1&&constructors[0].constructorVisible
}

// Keep the defining URI for F12 and help. A hidden or ambiguous override
// still shadows its ancestor. Never apply script imports to a superclass.
async function publicMembers(file:vs.Uri,owner:Owner|undefined,token:vs.CancellationToken,instance:boolean,key?:string){
    const found=new Map<string,Decl & {uri:vs.Uri,source:string}>()
    let remaining=32
    if(!owner||instance&&!constructible(owner.cls))return found
    const seen=new Set<string>(),blocked=new Set<string>()
    while(owner&&seen.size<8&&!token.isCancellationRequested){
        const {uri,source,cls,folder}=owner
        if(seen.has(uri.toString()))break
        seen.add(uri.toString())
        const names=new Set<string>(),duplicates=new Set<string>()
        const members=[...cls.methods,...cls.properties]
        for(const m of members){
            if(names.has(m.name))duplicates.add(m.name)
            names.add(m.name)
        }
        for(const m of members){
            if(blocked.has(m.name)||duplicates.has(m.name)||m.name===cls.name)continue
            if(m.external)continue
            const fn=instance?boundMethod(m):m.exposed?m:undefined
            if(fn)found.set(m.name,{...fn,uri,source})
        }
        if(folder){
            // Read only the requested method for F12/hover. Completion is
            // limited to immediate ordinary source files and a shared budget.
            const files:[string,vs.FileType][]=key?[[key+'.m',vs.FileType.File]]:
                await vs.workspace.fs.readDirectory(folder).then(v=>v,()=>[])
            for(const [filename,type] of files.slice(0,512)){
                if(token.isCancellationRequested||remaining<=0)break
                if(type!==vs.FileType.File||!/^([A-Za-z]\w{0,62})\.m$/.test(filename))continue
                const name=filename.slice(0,-2)
                if(name===cls.name||blocked.has(name)||duplicates.has(name))continue
                const prototype=members.find(m=>m.name===name)
                if(prototype?!prototype.external||!(instance?prototype.instance:prototype.exposed):!instance||!cls.implicit)continue
                const target=vs.Uri.joinPath(folder,filename)
                remaining--
                const text=await readSource(target)
                if(text===undefined)continue
                const code=mask(text)
                if(!/^\s*function\b/.test(code))continue
                const defs=declarations(text,code),fn=defs[0]
                if(fn?.name!==name||defs.slice(1).some(d=>d.name===name))continue
                const args=parameters(fn.signature)
                if(instance&&!args.length||prototype&&parameters(prototype.signature).length!==args.length)continue
                const signature=instance?fn.signature.slice(0,fn.signature.indexOf('(')+1)+args.slice(1).join(', ')+')':fn.signature
                found.set(name,{...fn,signature,uri:target,source:text})
                names.add(name)
            }
        }
        for(const name of names)blocked.add(name)
        if(!cls.parent||cls.parent==='handle')break
        owner=await findClass(file,'',cls.parent,token)
    }
    return found
}

// A straight-line script with exactly one direct constructor binding is the
// only case where we infer an instance. Don't feed inferred types into F2.
async function instanceOf(file:vs.Uri,code:string,variable:string,cursor:number,token:vs.CancellationToken){
    if(cursor<0||!identifier.test(variable)||token.isCancellationRequested)return
    const before=code.slice(0,cursor)
    if(/\b(?:function|classdef|if|while|for|parfor|switch|try|spmd|clear|clearvars|load|eval|assignin|run|global|persistent)\b/.test(before))return
    const assignment=new RegExp('(?:^|[;\\n])\\s*'+variable+
        '\\s*=\\s*([A-Za-z]\\w*(?:\\.[A-Za-z]\\w*){0,4})[ \\t]*\\(')
    const match=assignment.exec(before)
    if(!match||match[1].split('.')[0]===variable)return
    // Balance nested constructor arguments in masked code. A second call,
    // indexing, arithmetic or field access on the result changes its type.
    const start=match.index+match[0].length
    const stack=[')']
    let end=start
    while(end<before.length&&stack.length){
        const c=before[end++]
        if(c==='\n'||c==='\r'||end-start>4096||stack.length>32)return
        const opening='([{'.indexOf(c)
        if(opening>=0)stack.push(')]}'[opening])
        else if(')]}'.includes(c)&&stack.pop()!==c)return
        else if(c===';'&&!stack.includes(']')&&!stack.includes('}'))return
    }
    if(stack.length||!/^\s*[;\r\n]/.test(before.slice(end)))return
    const rest=before.slice(0,match.index)+'\n'+before.slice(end)
    if(shadowed(rest,variable))return
    return findClass(file,code,match[1],token)
}

function boundMethod(method:Member){
    if(!method.instance)return
    if(method.property)return method
    const args=parameters(method.signature)
    if(!args.length)return
    // Dot syntax supplies the first parameter implicitly.
    return {...method,signature:method.signature.slice(0,method.signature.indexOf('(')+1)+args.slice(1).join(', ')+')'}
}

async function resolveText(file:vs.Uri,text:string,name:string,token:vs.CancellationToken,classes=false,cursor=-1){
    const code=mask(text)
    const defs=declarations(text,code)
    const own=defs.filter(d=>d.name===name)
    if(own.length>1)return
    if(own.length)return {...own[0],uri:file,at:position(text,own[0].start),source:text,
        primary:defs[0]===own[0]&&/^\s*function\b/.test(code)}
    if(!name.includes('.')&&code.includes('import')){
        const aliases=await imports(file,code,token)
        if(!aliases)return
        if(aliases.has(name)){
            const full=aliases.get(name)
            if(!full||shadowed(code,name))return
            name=full
        }
    }
    const parts=name.split('.'),leaf=parts.pop()!
    if(parts.length&&shadowed(code,parts[0])){
        if(!classes||parts.length!==1)return
        const owner=await instanceOf(file,code,parts[0],cursor,token)
        const method=(await publicMembers(file,owner,token,true,leaf)).get(leaf)
        if(method&&!method.property)return {...method,at:position(method.source,method.start),primary:false}
        return
    }
    for(const dir of await dirs(file,parts.join('.'))){
        if(token.isCancellationRequested)return
        let uri=vs.Uri.joinPath(dir,leaf+'.m')
        let source=await readSource(uri)
        if(classes&&source===undefined){
            const location=await classFolderSource(dir,leaf)
            if(location){uri=location.uri;source=location.source}
        }
        if(source===undefined)continue
        const code=mask(source)
        const declarationsHere=declarations(source,code)
        const fn=declarationsHere[0]
        if(classes&&/^\s*classdef\b/.test(code)){
            const cls=classOutline(source)
            if(!cls||cls.name!==leaf)return
            const constructors=cls.methods.filter(m=>m.name===leaf)
            if(!constructible(cls))return
            const decl=constructors[0]??{name:leaf,signature:'classdef '+leaf,start:cls.start,help:''}
            return {...decl,uri,at:position(source,decl.start),source,primary:false}
        }
        if(fn?.name===leaf&&/^\s*function\b/.test(code)&&!declarationsHere.slice(1).some(d=>d.name===leaf))
            return {...fn,uri,at:position(source,fn.start),source,primary:true}
        return
    }
    if(classes&&parts.length){
        const owner=await findClass(file,code,parts.join('.'),token)
        const method=(await publicMembers(file,owner,token,false,leaf)).get(leaf)
        if(method&&!method.property)return {...method,at:position(method.source,method.start),primary:false}
    }
}
async function resolve(doc:vs.TextDocument,name:string,token:vs.CancellationToken,classes=false,cursor=-1){
    const text=doc.getText()
    // At the cursor, a possible indexing expression must not offer F2 on
    // a same-named public/private source. The project scan still checks
    // those ambiguous references and aborts a rename started elsewhere.
    if(!name.includes('.')&&shadowed(mask(text),name))return
    return resolveText(doc.uri,text,name,token,classes,cursor)
}

// Read-only member lookup deliberately stays separate from call resolution.
// Neither F2 nor signature help should treat a property as a function.
async function propertyAt(doc:vs.TextDocument,pos:vs.Position,token:vs.CancellationToken){
    const symbol=word(doc,pos,true,true)
    if(!symbol?.includes('.'))return
    const code=mask(doc.getText()),parts=symbol.split('.'),key=parts.pop()!
    const instance=shadowed(code,parts[0])
    if(instance&&parts.length!==1)return
    const owner=instance?await instanceOf(doc.uri,code,parts[0],doc.offsetAt(pos),token):
        await findClass(doc.uri,code,parts.join('.'),token)
    const prop=(await publicMembers(doc.uri,owner,token,instance,key)).get(key)
    if(!prop?.property)return
    const end=doc.getWordRangeAtPosition(pos,/[a-zA-Z]\w*/g)?.end
    const write=end&&/^[ \t]*=(?!=)/.test(code.slice(doc.offsetAt(end)))
    if(write&&!prop.writable)return
    const accessor=write?prop.setter:prop.getter
    return {...prop,help:accessor?.signature??prop.help,at:position(prop.source,accessor?.start??prop.start)}
}

export function registerNavigation(ctx:vs.ExtensionContext,signatures:Record<string,string>,
    builtins:ReadonlySet<string>=new Set(Object.keys(signatures))){
    const {languages,workspace}=vs
    ctx.subscriptions.push(
        languages.registerHoverProvider('matlab',{
            async provideHover(doc,pos,token){
                if(!bounded(doc)||token.isCancellationRequested)return
                const name=word(doc,pos,true)
                if(name&&builtins.has(name))return
                const fn=name?await resolve(doc,name,token,true,doc.offsetAt(pos)):await propertyAt(doc,pos,token)
                if(!fn||token.isCancellationRequested)return
                const content=new vs.MarkdownString().appendCodeblock(fn.signature,'matlab')
                if(fn.help)content.appendText(fn.help)
                return new vs.Hover(content,doc.getWordRangeAtPosition(pos,/[a-zA-Z]\w*/g))
            }
        }),
        languages.registerDefinitionProvider('matlab',{
            async provideDefinition(doc,pos,token){
                if(!bounded(doc))return
                const name=word(doc,pos,true)
                const fn=name?await resolve(doc,name,token,true,doc.offsetAt(pos)):await propertyAt(doc,pos,token)
                if(fn)return new vs.Location(fn.uri,fn.at)
            }
        }),
        languages.registerReferenceProvider('matlab',{
            async provideReferences(doc,pos,options,token){
                if(!bounded(doc))return []
                const name=word(doc,pos,true)
                if(!name)return []
                const fn=await resolve(doc,name,token)
                if(!fn)return []
                return search(fn,(uri,text,symbol)=>resolveText(uri,text,symbol,token),options.includeDeclaration,token)
            }
        }),
        languages.registerRenameProvider('matlab',{
            async prepareRename(doc,pos,token){
                if(!bounded(doc)||token.isCancellationRequested)return
                const name=word(doc,pos,true)
                if(!name)return
                const fn=await resolve(doc,name,token)
                if(!fn)return
                checkRename(fn)
                return doc.getWordRangeAtPosition(pos,/[a-zA-Z]\w*/g)
            },
            async provideRenameEdits(doc,pos,newName,token){
                if(!bounded(doc)||token.isCancellationRequested)return
                const name=word(doc,pos,true)
                if(!name)return
                const fn=await resolve(doc,name,token)
                if(!fn)return
                checkRename(fn,newName,builtins)
                const hits=await search(fn,(uri,text,symbol)=>resolveText(uri,text,symbol,token),true,token,newName)
                if(token.isCancellationRequested||!hits.some(h=>h.uri.toString()===doc.uri.toString()&&h.range.contains(pos)))return
                const edit=new vs.WorkspaceEdit()
                // The command API can group resource operations ahead of text
                // edits. Move first and address every edit by its post-move URI.
                const source=fn.uri.toString()
                const target=fn.primary?vs.Uri.joinPath(fn.uri,'..',newName+'.m'):fn.uri
                if(fn.primary)edit.renameFile(fn.uri,target,{overwrite:false})
                for(const h of hits)edit.replace(h.uri.toString()===source?target:h.uri,h.range,newName)
                return edit
            }
        }),
        languages.registerCompletionItemProvider('matlab',{
            async provideCompletionItems(doc,pos,token){
                if(!bounded(doc))return []
                const items=new Map<string,vs.CompletionItem>()
                const blocked=new Set<string>()
                const offer=(name:string,label:string,help?:string,property=false)=>{
                    if(items.has(name)||blocked.has(name)||items.size>=256)return
                    const item=new vs.CompletionItem(name,property?vs.CompletionItemKind.Property:vs.CompletionItemKind.Function)
                    item.detail=label
                    item.documentation=help
                    item.sortText='0'+name
                    items.set(name,item)
                }
                const qualifier=/(?:^|[^\w.])([a-zA-Z]\w*(?:\.[a-zA-Z]\w*){0,3})\.\w*$/.exec(
                    doc.getText().slice(Math.max(0,doc.offsetAt(pos)-330),doc.offsetAt(pos)))?.[1]
                if(!qualifier){
                    for(const fn of declarations(doc.getText()))offer(fn.name,fn.signature,fn.help)
                    const code=mask(doc.getText())
                    const aliases=await imports(doc.uri,code,token)
                    if(!aliases||token.isCancellationRequested)return [...items.values()]
                    for(const [name,full] of aliases){
                        if(full)offer(name,full)
                        else blocked.add(name)
                    }
                }
                if(qualifier){
                    const code=mask(doc.getText())
                    if(shadowed(code,qualifier.split('.')[0])){
                        const instance=await instanceOf(doc.uri,code,qualifier,doc.offsetAt(pos),token)
                        for(const fn of (await publicMembers(doc.uri,instance,token,true)).values())
                            offer(fn.name,fn.signature,fn.help,fn.property)
                        return [...items.values()]
                    }
                    const owner=await findClass(doc.uri,code,qualifier,token)
                    for(const m of (await publicMembers(doc.uri,owner,token,false)).values())
                        offer(m.name,m.signature,m.help,m.property)
                }
                let classBudget=16
                for(const dir of await dirs(doc.uri,qualifier)){
                    if(token.isCancellationRequested||items.size>=256)break
                    const files=await workspace.fs.readDirectory(dir).then(v=>v,()=>[])
                    for(const [file,type] of files.slice(0,4096)){
                        if(items.size>=256||token.isCancellationRequested)break
                        if(type===vs.FileType.Directory&&/^@[A-Za-z]\w{0,62}$/.test(file)&&classBudget>0){
                            classBudget--
                            const name=file.slice(1)
                            if(await visibleClassFolder(dir,name))offer(name,'classdef '+name)
                        }
                        if(type===vs.FileType.File&&/^[a-zA-Z]\w*\.m$/i.test(file)&&vs.Uri.joinPath(dir,file).toString()!==doc.uri.toString())
                            offer(file.slice(0,-2),workspace.asRelativePath(vs.Uri.joinPath(dir,file)))
                    }
                }
                return [...items.values()]
            }
        },'.'),
        languages.registerSignatureHelpProvider('matlab',{
            async provideSignatureHelp(doc,pos,token){
                if(!bounded(doc))return
                const call=activeCall(mask(doc.getText()).slice(0,doc.offsetAt(pos)))
                if(!call?.name)return
                const own=declarations(doc.getText()).find(d=>d.name===call.name)
                const native=Object.prototype.hasOwnProperty.call(signatures,call.name)?signatures[call.name]:undefined
                const fn=own??(!native?await resolve(doc,call.name,token,true,doc.offsetAt(pos)):undefined)
                const label=fn?.signature??native
                if(!label||!label.includes('('))return
                const info=new vs.SignatureInformation(label,fn?.help)
                info.parameters=parameters(label).map(s=>new vs.ParameterInformation(s))
                const result=new vs.SignatureHelp()
                result.signatures=[info]
                result.activeSignature=0
                result.activeParameter=Math.max(0,Math.min(call.index,info.parameters.length-1))
                return result
            }
        },'(',',')
    )
}
