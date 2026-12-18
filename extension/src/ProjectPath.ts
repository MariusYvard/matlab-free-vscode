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
        if(!parts)continue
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
    for(const dir of await searchDirs(uri)){
        const target=Uri.joinPath(dir,name+'.m')
        const text=await readSource(target)
        if(text!==undefined)return {target,text}
    }
}
