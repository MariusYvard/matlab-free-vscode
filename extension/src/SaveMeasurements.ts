import {window,type WebviewPanel} from 'vscode'
import {open,unlink,link,type FileHandle} from 'node:fs/promises'
import {dirname,join} from 'node:path'
import {randomUUID} from 'node:crypto'

async function destination(){
    const file=await window.showSaveDialog({title:'Nouvelle table de mesures',filters:{'Mesures':['csv']}})
    if(!file)return
    if(file.scheme!=='file'||file.authority||!file.path.toLowerCase().endsWith('.csv'))
        throw Error('Choisissez un nouveau fichier local .csv.')
    return file.fsPath
}
function failure(error:unknown){
    void window.showErrorMessage('Export CSV impossible · '+((error as NodeJS.ErrnoException).code==='EEXIST'?
        'Ce fichier existe déjà. Choisissez un autre nom.':(error as Error).message))
}

// One writer per panel. No path crosses the webview boundary. Publish the
// complete file in a single no-replace operation on a local filesystem.
class TableWriter{
    private handle?:FileHandle
    private path=''
    private temp=''
    private length=0
    async start(){
        const path=await destination()
        if(!path)return false
        this.path=path
        const temp=join(dirname(path),'.mfv-'+randomUUID()+'.tmp')
        this.handle=await open(temp,'wx',0o600)
        this.temp=temp
        return true
    }
    async write(content:unknown){
        if(!this.handle||typeof content!=='string'||!content.length||content.length>262144||
            (!this.length&&!content.startsWith('"'))||this.length+content.length>128*1024*1024)
            throw Error('Bloc CSV invalide ou plage trop grande.')
        await this.handle.writeFile((this.length?'':'\ufeff')+content)
        this.length+=content.length
    }
    async close(publish=false){
        try{
            await this.handle?.close()
            if(publish){
                if(!this.length)throw Error('Table vide.')
                await link(this.temp,this.path)
                void window.showInformationMessage('Table de mesures enregistrée.')
            }
        }finally{
            if(this.temp)await unlink(this.temp)
        }
    }
}

export function measurementReceiver(panel:WebviewPanel){
    let current:{id:number,writer:TableWriter}|undefined
    let disposed=false,busy=false
    let timer:ReturnType<typeof setTimeout>|undefined
    const reply=(id:number,done:boolean)=>panel.webview.postMessage({type:'csv-request',id,done})
    async function finish(publish=false){
        clearTimeout(timer)
        const job=current
        current=undefined
        if(job){
            try{await job.writer.close(publish)}catch(e){failure(e)}
            if(!disposed)await reply(job.id,true)
        }
    }
    panel.onDidDispose(()=>{disposed=true;if(!busy)void finish()})
    return async (msg:{id:number,action:string,content?:unknown})=>{
        const {action,id}=msg
        if(disposed||busy||!Number.isSafeInteger(id))return
        if(current?current.id!==id||action==='begin':action!=='begin')return
        busy=true
        clearTimeout(timer)
        try{
            if(!current){
                current={id,writer:new TableWriter()}
                if(!await current.writer.start())return await finish()
            }else if(action==='chunk')await current.writer.write(msg.content)
            else return await finish(action==='end')
            if(disposed||!await reply(id,false))return await finish()
            timer=setTimeout(()=>void finish(),60000)
        }catch(e){failure(e);await finish()}
        finally{busy=false;if(disposed)await finish()}
    }
}

// Single-block API used by programmatic callers.
export async function saveMeasurements(content:unknown){
    const writer=new TableWriter()
    let publish=false
    try{
        if(typeof content!=='string'||!content.startsWith('"')||content.length>32*1024*1024)throw Error('Sélectionnez une plage plus petite.')
        if(!await writer.start())return
        for(let i=0;i<content.length;i+=65536)await writer.write(content.slice(i,i+65536))
        publish=true
    }catch(e){failure(e)}
    finally{await writer.close(publish).catch(failure)}
}
