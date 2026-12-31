import type {Selection,TextDocument} from 'vscode'

// Empty selections execute the current line. Nonempty ones preserve the
// exact UTF-16 range and original line endings, including reversed drags.
interface Source {
    version:number
    start:number
    from:number
    end:number
    to:number
    text:string
}
const previous=new WeakMap<TextDocument,Source>()
export function selectedSource(doc:TextDocument,selection:Selection){
    const empty=selection.isEmpty,version=doc.version
    const start=empty?selection.active.line:selection.start.line
    const end=empty?start:selection.end.line
    const from=empty?-1:selection.start.character
    const to=empty?-1:selection.end.character
    const saved=previous.get(doc)
    if(saved && saved.version===version && saved.start===start && saved.end===end &&
        saved.from===from && saved.to===to)return saved.text
    const text=empty?doc.lineAt(start).text:doc.getText(selection)
    if(text.length<=65536 && Number.isSafeInteger(version))
        previous.set(doc,{version,start,from,end,to,text})
    else previous.delete(doc)
    return text
}
