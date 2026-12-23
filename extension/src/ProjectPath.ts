import {workspace, Uri, FileType} from 'vscode'

// Additional sources are opt-in. Never infer an execution path from a folder scan.
export function relativeParts(value:unknown):string[]|undefined {
    if(typeof value!=='string'||value.length>240)return
    if(value==='.')return []
    const parts=value.split(/[\\/]/)
    if(parts.length>12||parts.some(s=>!s||s==='.'||s==='..'||/[:*?"<>|\x00-\x1f]|[. ]$/.test(s)))return
    return parts
}
export async function searchDirs(uri:Uri){
    const dirs:Uri[]=[]
    if(!workspace.isTrusted||uri.scheme!=='file'||uri.authority)return dirs
    const root=workspace.getWorkspaceFolder(uri)?.uri
    if(!root)return dirs
    const paths=workspace.getConfiguration('matlabFree',uri).get<unknown>('sourceFolders')
    if(!Array.isArray(paths))return dirs
    const seen=new Set([Uri.joinPath(uri,'..').toString()])
    next: for(const value of paths.slice(0,16)){
        const parts=relativeParts(value)
        // A private directory belongs to its parent. Treating it as a
        // public search root leaks names to unrelated files and packages.
        if(!parts||parts.some(part=>part.toLowerCase()==='private'))continue
        let dir=root
        for(const part of parts){
            dir=Uri.joinPath(dir,part)
            try{
                if((await workspace.fs.stat(dir)).type!==FileType.Directory)continue next
            }catch{continue next}
        }
        if(!seen.has(dir.toString()))dirs.push(dir)
        seen.add(dir.toString())
    }
    return dirs
}

export async function readSource(uri:Uri){
    try{
        const stat=await workspace.fs.stat(uri)
        if(stat.type!==FileType.File||stat.size>1024*1024)return
        const open=workspace.textDocuments.find(d=>d.uri.toString()===uri.toString())
        const text=open?.getText()??new TextDecoder('utf-8',{fatal:true}).decode(await workspace.fs.readFile(uri))
        if(Buffer.byteLength(text)<=1024*1024&&!text.includes('\0'))return text
    }catch{ /* unavailable or not UTF-8 */ }
}

export async function additionalSource(uri:Uri,name:string){
    if(!/^[a-zA-Z]\w{0,255}$/.test(name))return
    // The sibling .m was already probed. Keep each search root ahead
    // of later roots, regardless of the declaration's storage format.
    const local=await classFolder(Uri.joinPath(uri,'..'),name)
    if(local)return local
    for(const dir of await searchDirs(uri)){
        const target=Uri.joinPath(dir,name+'.m')
        const text=await readSource(target)
        if(text!==undefined)return {target,text}
        const cls=await classFolder(dir,name)
        if(cls)return cls
    }
}

// Keep names as identifiers until the last step. Never concatenate a MATLAB
// expression or a path received from the worker into a filesystem path.
export const projectIdentifier=/^[A-Za-z]\w{0,62}(?:\.[A-Za-z]\w{0,62}){0,4}$/
async function descend(base:Uri,parts:string[]){
    let dir=base
    try{
        for(const part of parts){
            dir=Uri.joinPath(dir,part)
            if((await workspace.fs.stat(dir)).type!==FileType.Directory)return
        }
        return dir
    }catch{return}
}
export async function specialDirs(file:Uri,qualifier?:string){
    if(!workspace.isTrusted||file.scheme!=='file'||file.authority||!workspace.getWorkspaceFolder(file))return []
    const here=Uri.joinPath(file,'..')
    if(!qualifier){
        if(/(?:^|[\\/])private$/.test(here.fsPath??here.path))return [here]
        const dir=await descend(here,['private'])
        return dir?[dir]:[]
    }
    if(!projectIdentifier.test(qualifier))return []
    const parts=qualifier.split('.').map(x=>'+'+x)
    if(parts.length>4)return []
    const dirs:Uri[]=[]
    for(const root of [here,...await searchDirs(file)]){
        const dir=await descend(root,parts)
        if(dir)dirs.push(dir)
    }
    return dirs
}

export async function specialSource(file:Uri,name:string){
    if(!projectIdentifier.test(name))return
    const parts=name.split('.'),leaf=parts.pop()!
    for(const dir of await specialDirs(file,parts.join('.'))){
        const target=Uri.joinPath(dir,leaf+'.m')
        const text=await readSource(target)
        if(text!==undefined)return {text,target}
    }
}

// Only classdef sources are eligible. A directory named @Class alone is
// insufficient, including when building a wildcard import inventory.
export async function classFolder(dir:Uri,name:string){
    if(!workspace.isTrusted||dir.scheme!=='file'||dir.authority||
        !workspace.getWorkspaceFolder?.(dir)||!/^[A-Za-z]\w{0,62}$/.test(name))return
    const folder=await descend(dir,['@'+name])
    if(!folder)return
    const target=Uri.joinPath(folder,name+'.m')
    const text=await readSource(target)
    if(text&&/^\s*classdef\b/m.test(text))return {target,text}
}

// A static call can request pkg.Type.method before Type has been loaded.
// First return the class. Only a later request can load a sibling method.
export async function classSource(file:Uri,name:string,locations:Map<string,Uri>){
    if(!workspace.isTrusted||file.scheme!=='file'||file.authority||
        !workspace.getWorkspaceFolder(file)||!projectIdentifier.test(name))return
    const parts=name.split('.'),member=parts.pop()!
    const parent=parts.join('.'),loaded=locations.get(parent)
    if(loaded&&parts.length){
        const type=parts[parts.length-1]
        if(!loaded.path.endsWith('/@'+type+'/'+type+'.m')||member===type)return
        const folder=Uri.joinPath(loaded,'..')
        try{if((await workspace.fs.stat(folder)).type!==FileType.Directory)return}catch{return}
        const target=Uri.joinPath(folder,member+'.m')
        const text=await readSource(target)
        if(text&&/^\s*function\b/m.test(text))return {key:name,target,text}
        return
    }
    const search=async(key:string,regular:boolean)=>{
        const path=key.split('.'),type=path.pop()!
        const dirs=path.length?await specialDirs(file,path.join('.')):[Uri.joinPath(file,'..'),...await searchDirs(file)]
        for(const dir of dirs){
            if(regular){
                const target=Uri.joinPath(dir,type+'.m')
                const text=await readSource(target)
                if(text!==undefined)return /^\s*classdef\b/m.test(text)?{key,target,text}:undefined
            }
            const found=await classFolder(dir,type)
            if(found)return {key,...found}
        }
    }
    return await search(name,false)??(parent?await search(parent,true):undefined)
}

// Never omit a homonym by returning a partial scan.
export async function wildcardNames(file:Uri,packages:string[],classFolder?:(dir:Uri,name:string)=>Promise<boolean>){
    const invalid=()=>Error('Import générique invalide ou trop grand / Invalid or oversized wildcard import')
    if(packages.length>8||new Set(packages).size!==packages.length||
        packages.some(name=>!projectIdentifier.test(name)||name.split('.').length>4))throw invalid()
    const names=new Set<string>()
    let remaining=4096,folders=16
    for(const pkg of packages){
        const dirs=await specialDirs(file,pkg)
        if(!dirs.length)throw Error('Package introuvable / Package not found: '+pkg)
        for(const dir of dirs){
            const entries=await workspace.fs.readDirectory(dir)
            remaining-=entries.length
            if(remaining<0)throw invalid()
            for(const [entry,type] of entries){
                if(type===FileType.File&&/^[A-Za-z]\w{0,62}\.m$/.test(entry))names.add(pkg+'.'+entry.slice(0,-2))
                else if(classFolder&&type===FileType.Directory&&/^@[A-Za-z]\w{0,62}$/.test(entry)){
                    if(--folders<0)throw invalid()
                    const name=entry.slice(1)
                    if(await classFolder(dir,name))names.add(pkg+'.'+name)
                }
                if(names.size>256)throw invalid()
            }
        }
    }
    return [...names].sort()
}
