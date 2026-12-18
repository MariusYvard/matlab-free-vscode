import * as vs from 'vscode'
import {mask} from './CompatibilityScan'
import {readSource, searchDirs} from './ProjectPath'

type Decl={name:string, signature:string, start:number, help:string}
export function declarations(text:string,code=mask(text)){
    const list:Decl[]=[]
    for(const m of code.matchAll(/^[ \t]*function\s+(?:(?:\[[^\]]*\]|\w+)\s*=\s*)?([a-zA-Z]\w*)(?:[ \t]*\([^)\n\r]*\))?/gm)){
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
            if(c==='(')name=/(?:^|[^\w.])([a-zA-Z]\w*)\s*$/.exec(code.slice(Math.max(0,i-280),i))?.[1]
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
function word(doc:vs.TextDocument,pos:vs.Position){
    const range=doc.getWordRangeAtPosition(pos,/[a-zA-Z]\w*/g)
    if(!range)return
    const name=doc.getText(range),offset=doc.offsetAt(range.start)
    const code=mask(doc.getText())
    if(!identifier.test(name)||code.slice(offset,offset+name.length)!==name||code[offset-1]==='.')return
    const isCall=/^\s*\(/.test(code.slice(offset+name.length))||code[offset-1]==='@'
    if(!isCall&&!declarations(doc.getText(),code).some(d=>d.start===offset))return
    return name
}
const bounded=(doc:vs.TextDocument)=>doc.lineCount<50000&&doc.getText().length<=1024*1024
async function dirs(uri:vs.Uri){
    if(!vs.workspace.isTrusted||uri.scheme!=='file'||uri.authority)return []
    return [vs.Uri.joinPath(uri,'..'),...await searchDirs(uri)]
}
async function resolve(doc:vs.TextDocument,name:string,token:vs.CancellationToken){
    const text=doc.getText()
    const own=declarations(text).find(d=>d.name===name)
    if(own)return {...own,uri:doc.uri,at:doc.positionAt(own.start)}
    for(const dir of await dirs(doc.uri)){
        if(token.isCancellationRequested)return
        const uri=vs.Uri.joinPath(dir,name+'.m')
        const source=await readSource(uri)
        if(source===undefined)continue
        const fn=declarations(source)[0]
        if(fn?.name===name)return {...fn,uri,at:position(source,fn.start)}
        return
    }
}

export function registerNavigation(ctx:vs.ExtensionContext,signatures:Record<string,string>){
    const {languages,workspace}=vs
    ctx.subscriptions.push(
        languages.registerDefinitionProvider('matlab',{
            async provideDefinition(doc,pos,token){
                if(!bounded(doc))return
                const name=word(doc,pos)
                if(!name)return
                const fn=await resolve(doc,name,token)
                if(fn)return new vs.Location(fn.uri,fn.at)
            }
        }),
        languages.registerReferenceProvider('matlab',{
            async provideReferences(doc,pos,options,token){
                if(!bounded(doc))return []
                const name=word(doc,pos)
                if(!name)return []
                const fn=await resolve(doc,name,token)
                if(!fn)return []
                const hits:vs.Location[]=options.includeDeclaration?[new vs.Location(fn.uri,fn.at)]:[]
                const pattern=new RegExp('(?:@|\\b)('+name+')\\b','g')
                let bytes=0
                for(const other of workspace.textDocuments){
                    if(token.isCancellationRequested)break
                    if(other.languageId!=='matlab'||!bounded(other))continue
                    const text=other.getText()
                    if((bytes+=text.length)>8*1024*1024)break
                    if(!text.includes(name))continue
                    const target=await resolve(other,name,token)
                    if(target?.uri.toString()!==fn.uri.toString()||target.start!==fn.start)continue
                    const code=mask(text)
                    for(const m of code.matchAll(pattern)){
                        const offset=m.index!+m[0].length-name.length
                        if(offset===target.start&&other.uri.toString()===fn.uri.toString())continue
                        if(code[offset-1]==='.'||(code[offset-1]!=='@'&&!/^\s*\(/.test(code.slice(offset+name.length))))continue
                        hits.push(new vs.Location(other.uri,new vs.Range(other.positionAt(offset),other.positionAt(offset+name.length))))
                        if(hits.length>=1000)return hits
                    }
                }
                return hits
            }
        }),
        languages.registerCompletionItemProvider('matlab',{
            async provideCompletionItems(doc,pos,token){
                if(!bounded(doc))return []
                const items=new Map<string,vs.CompletionItem>()
                const offer=(name:string,label:string,help?:string)=>{
                    if(items.has(name))return
                    const item=new vs.CompletionItem(name,vs.CompletionItemKind.Function)
                    item.detail=label
                    item.documentation=help
                    item.sortText='0'+name
                    items.set(name,item)
                }
                for(const fn of declarations(doc.getText()))offer(fn.name,fn.signature,fn.help)
                for(const dir of await dirs(doc.uri)){
                    if(token.isCancellationRequested||items.size>=256)break
                    const files=await workspace.fs.readDirectory(dir).then(v=>v,()=>[])
                    for(const [file,type] of files.slice(0,4096)){
                        if(items.size>=256)break
                        if(type===vs.FileType.File&&/^[a-zA-Z]\w*\.m$/i.test(file)&&vs.Uri.joinPath(dir,file).toString()!==doc.uri.toString())
                            offer(file.slice(0,-2),workspace.asRelativePath(vs.Uri.joinPath(dir,file)))
                    }
                }
                return [...items.values()]
            }
        }),
        languages.registerSignatureHelpProvider('matlab',{
            async provideSignatureHelp(doc,pos,token){
                if(!bounded(doc))return
                const call=activeCall(mask(doc.getText()).slice(0,doc.offsetAt(pos)))
                if(!call?.name)return
                const own=declarations(doc.getText()).find(d=>d.name===call.name)
                const native=Object.prototype.hasOwnProperty.call(signatures,call.name)?signatures[call.name]:undefined
                const fn=own??(!native?await resolve(doc,call.name,token):undefined)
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
