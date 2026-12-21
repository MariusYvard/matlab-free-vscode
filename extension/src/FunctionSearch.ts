import * as vs from 'vscode'
import {mask} from './CompatibilityScan'
import {projectIdentifier,readSource} from './ProjectPath'

export type SourceFunction={name:string,uri:vs.Uri,start:number,primary:boolean,source:string}
type Resolver=(uri:vs.Uri,text:string,name:string)=>Promise<SourceFunction|undefined>
const excluded=new Set(['.git','.hg','.svn','node_modules','target','slprj','codegen'])
const reserved=new Set(('break case catch classdef continue else elseif end for function global if otherwise '+
    'parfor persistent return spmd switch try while arguments methods properties events enumeration '+
    'true false pi eps inf nan ans nargin nargout varargin varargout clear clearvars clc').split(' '))
const local=(fr:string,en:string)=>vs.env.language.startsWith('fr')?fr:en
const ambiguous=()=>new Error(local('Appel ambigu, renommage annulé.','Ambiguous use. Rename cancelled.'))
const collision=()=>new Error(local('Ce nom est déjà utilisé.','That name is already in use.'))
const incomplete=()=>new Error(local('Analyse incomplète. Réduisez le projet avant le renommage.',
    'Incomplete scan. Narrow the workspace before renaming.'))
const changed=()=>new Error(local('Enregistrez les fichiers concernés et relancez le renommage.',
    'Save affected files and try renaming again.'))
const ordinary=(uri:vs.Uri)=>uri.scheme==='file'&&!uri.authority&&/\.m$/i.test(uri.path)
const same=(a:vs.Uri,b:vs.Uri)=>a.toString()===b.toString()
const conflict=(file:string,name:string)=>file.split('.')[0].toLowerCase()===name.toLowerCase()&&
    /\.(?:m|p|mex\w*)$/i.test(file)

// Derive the namespace from the actual declaration, so F2 from the declaration
// and F2 from a caller construct the same set of edits.
function packageName(target:SourceFunction){
    if(!target.primary)return
    const parts=target.uri.path.split('/')
    parts.pop()
    const names=[target.name]
    while(parts.length&&parts[parts.length-1].startsWith('+'))names.unshift(parts.pop()!.slice(1))
    const full=names.join('.')
    if(names.length>1&&projectIdentifier.test(full)&&!parts.some(p=>p.startsWith('+')))return full
}

// A private function does not gain a qualified name from a package
// containing its owner. Only the owner and its private peers see it.
function privateOwner(target:SourceFunction){
    if(!target.primary||!target.uri.path.endsWith('/private/'+target.name+'.m'))return
    const owner=vs.Uri.joinPath(target.uri,'..','..')
    if(owner.path.split('/').includes('private'))return
    return owner
}

export function checkRename(target:SourceFunction,replacement?:string,builtins?:ReadonlySet<string>){
    const owner=privateOwner(target)
    if(!vs.workspace.isTrusted||!ordinary(target.uri)||!vs.workspace.getWorkspaceFolder(target.uri)||
        /\/@[^/]+\//.test(target.uri.path)||/^\s*classdef\b/m.test(mask(target.source))||
        (!owner&&(/\/private\//i.test(target.uri.path)||(/\/\+/.test(target.uri.path)&&!packageName(target))))||
        (owner&&(!vs.workspace.getWorkspaceFolder(owner)||!projectIdentifier.test(target.name)||
            (mask(target.source).match(/^\s*function\b/gm)?.length!==1)))||
        (target.primary&&!target.uri.path.endsWith('/'+target.name+'.m')))throw ambiguous()
    if(replacement===undefined)return
    const key=replacement.toLowerCase()
    if(!/^[a-zA-Z]\w{0,62}$/.test(replacement)||reserved.has(key)||/^(con|prn|aux|nul|com\d|lpt\d)$/.test(key))
        throw new Error(local('Nom de fonction MATLAB invalide.','Invalid MATLAB function name.'))
    if(key===target.name.toLowerCase()||builtins?.has(replacement)||builtins?.has(key))throw collision()
}

// Offsets are in UTF-16, as required by VS Code. Only explicit calls and
// handles are candidates. A variable with the same spelling makes f(i)
// ambiguous, so never edit that document on lexical evidence alone.
export function occurrences(code:string,name:string,declaration=-1){
    const offsets:number[]=[]
    let uncertain=false
    for(const m of code.matchAll(new RegExp('\\b'+name+'\\b','g'))){
        const i=m.index!,end=i+name.length
        if(i===declaration)continue
        let before=i-1,after=end
        while(before>=0&&/[ \t]/.test(code[before]))before--
        while(after<code.length&&/[ \t]/.test(code[after]))after++
        if(code[before]==='.')continue
        if(code[before]==='@'||code[after]==='(')offsets.push(i)
        else uncertain=true
        if(offsets.length>1000)break
    }
    if(new RegExp('(?:^|[;,])[ \\t]*'+name+'[ \\t]*\\([^;\\n\\r]*?\\)\\s*=(?!=)','m').test(code))uncertain=true
    return {offsets,uncertain}
}

function locations(text:string,uri:vs.Uri,offsets:number[],width:number){
    let cursor=0,line=0,start=0
    return offsets.sort((a,b)=>a-b).map(offset=>{
        while(cursor<offset){
            const c=text[cursor++]
            if(c==='\r'&&text[cursor]==='\n')cursor++
            if(c==='\n'||c==='\r'){line++;start=cursor}
        }
        return new vs.Location(uri,new vs.Range(line,offset-start,line,offset-start+width))
    })
}

// Keep the prefix intact. A dotted field without parentheses might be a
// property or a zero-argument call. Do not silently skip it during rename.
function qualifiedOccurrences(code:string,full:string){
    const leaf=full.slice(full.lastIndexOf('.')+1)
    const pattern=new RegExp('\\b'+full.split('.').join('[ \\t]*\\.[ \\t]*')+'\\b','g')
    const offsets:number[]=[]
    let uncertain=false
    for(const match of code.matchAll(pattern)){
        const i=match.index!,end=i+match[0].length
        let before=i-1,after=end
        while(before>=0&&/[ \t]/.test(code[before]))before--
        while(after<code.length&&/[ \t]/.test(code[after]))after++
        if(code[before]==='.')continue
        if(match[0]!==full||(code[before]!=='@'&&code[after]!=='('))uncertain=true
        else offsets.push(end-leaf.length)
        if(offsets.length>1000)break
    }
    return {offsets,uncertain}
}

// Walk only plain entries under the caller's root, irrespective of editor
// search exclusions. A rename must not silently skip an unreadable source.
async function* projectFiles(root:vs.Uri,token:vs.CancellationToken,rename?:string,owner?:vs.Uri){
    const {FileType,workspace,Uri}=vs
    const queue=[root]
    let entries=0,files=0
    for(const dir of queue){
        if(token.isCancellationRequested)return
        const visible=!owner||same(dir,owner)||same(dir,Uri.joinPath(owner,'private'))
        let children:[string,vs.FileType][]
        try{children=await workspace.fs.readDirectory(dir)}
        catch{if(rename)throw incomplete();continue}
        for(const [name,type] of children){
            if(++entries>20000||queue.length>512){if(rename)throw incomplete();return}
            if(type===FileType.Directory&&!excluded.has(name))queue.push(Uri.joinPath(dir,name))
            if(!visible)continue
            if(rename&&conflict(name,rename))throw collision()
            if(!/\.m$/i.test(name))continue
            if(type!==FileType.File){if(rename)throw incomplete();continue}
            if(++files>256){if(rename)throw incomplete();return}
            yield Uri.joinPath(dir,name)
        }
    }
}

export async function search(target:SourceFunction,resolve:Resolver,include:boolean,
    token:vs.CancellationToken,rename?:string){
    const {workspace}=vs
    const root=workspace.isTrusted&&ordinary(target.uri)?workspace.getWorkspaceFolder(target.uri)?.uri:undefined
    const hits:vs.Location[]=[]
    const full=packageName(target)
    const owner=privateOwner(target)
    const seen=new Set<string>()
    const affected=new Map<vs.Uri,string>()
    let remaining=8*1024*1024
    const open=(uri:vs.Uri)=>workspace.textDocuments.find(doc=>same(doc.uri,uri))
    const inspect=async(uri:vs.Uri)=>{
        if(seen.has(uri.toString()))return
        seen.add(uri.toString())
        const own=same(uri,target.uri)
        if(owner){
            const dir=vs.Uri.joinPath(uri,'..')
            if(!same(dir,owner)&&!same(dir,vs.Uri.joinPath(owner,'private')))return
        }
        const doc=open(uri)
        if(rename&&doc?.isDirty)throw changed()
        const text=doc?.getText()??await readSource(uri)
        if(text===undefined||Buffer.byteLength(text)>1024*1024||text.includes('\0')){
            if(rename)throw incomplete()
            return
        }
        remaining-=Buffer.byteLength(text)
        if(remaining<0){if(rename)throw incomplete();return}
        if(own&&text!==target.source){if(rename)throw changed();return}
        if(!text.includes(target.name)&&!(rename&&text.includes(rename))&&!(full&&rename&&text.includes('import')))return
        const code=mask(text)
        if(rename&&new RegExp('\\b'+rename+'\\b').test(code))throw collision()
        if(rename&&(full||owner)&&/\bimport\b/.test(code)&&
            (code.includes(target.name)||code.includes('.*')))throw ambiguous()
        if(rename&&/\b(?:feval|str2func|eval|evalin|run)\s*\(/.test(code)&&
            new RegExp('["\\x27](?:\\w+\\.)*'+target.name+'(?:\\.m)?["\\x27]').test(text))throw ambiguous()
        if(!code.includes(target.name))return
        const matches=(fn?:SourceFunction)=>fn&&same(fn.uri,target.uri)&&fn.start===target.start
        const offsets:number[]=[]
        if(full){
            const qualified=qualifiedOccurrences(code,full)
            if(rename&&qualified.uncertain)throw ambiguous()
            if(qualified.offsets.length){
                if(matches(await resolve(uri,text,full)))offsets.push(...qualified.offsets)
                else if(rename)throw ambiguous()
            }
        }
        const bare=occurrences(code,target.name,own?target.start:-1)
        if(own||((bare.offsets.length||bare.uncertain)&&matches(await resolve(uri,text,target.name)))){
            if(rename&&bare.uncertain)throw ambiguous()
            if(!bare.uncertain)offsets.push(...bare.offsets)
        }
        if(own&&include)offsets.push(target.start)
        if(!offsets.length)return
        if(rename){
            if(/^\s*classdef\b/m.test(code)||/\/@[^/]+\//.test(uri.path)||
                (!full&&!owner&&/\/(?:\+[^/]+|private)\//.test(uri.path)))throw ambiguous()
            if(hits.length+offsets.length>1000)throw incomplete()
            affected.set(uri,text)
        }
        hits.push(...locations(text,uri,offsets.slice(0,1000-hits.length),target.name.length))
    }
    // A subfunction has file scope, even when its spelling matches a file
    // elsewhere on the search path.
    if(rename&&!target.primary){
        const dir=vs.Uri.joinPath(target.uri,'..')
        const names=await workspace.fs.readDirectory(dir)
        if(names.some(([name])=>conflict(name,rename)))throw collision()
    }
    if(!rename||!target.primary)await inspect(target.uri)
    if(target.primary&&root){
        for await(const uri of projectFiles(root,token,rename,owner)){
            if(token.isCancellationRequested)return []
            if(!rename&&(remaining<=0||hits.length>=1000))break
            await inspect(uri)
        }
    }else if(target.primary&&!rename){
        for(const doc of workspace.textDocuments){
            if(token.isCancellationRequested)return []
            if(doc.languageId==='matlab'&&remaining>0&&hits.length<1000)await inspect(doc.uri)
        }
    }
    if(rename){
        if(token.isCancellationRequested)return []
        if(![...affected.keys()].some(uri=>same(uri,target.uri)))throw incomplete()
        for(const [uri,text] of affected){
            if(token.isCancellationRequested)return []
            if(await readSource(uri)!==text||open(uri)?.isDirty)throw changed()
        }
    }
    return hits
}
