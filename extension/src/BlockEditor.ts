import * as vscode from 'vscode'
import { promises as fs } from 'node:fs'
import { encode,decode,starter } from './BlockModel'
import { RustSession } from './RustSession'
import { showInteractive } from './RustTools'
import { diagrams } from './Charts'

export const editorType='matlab-free.blocks'

export async function createDiagram(){
    const initial=await vscode.window.showQuickPick([
        {label:'Échelon, gain et transfert',description:'Premier système prêt à simuler',model:starter()},
        {label:'Diagramme vide',description:'Construire une boucle bloc par bloc',model:{blocks:[],wires:[]}}
    ],{title:'Nouveau diagramme de blocs'})
    if(!initial)return
    const uri=await vscode.window.showSaveDialog({title:'Créer un nouveau diagramme local',filters:{'Diagramme MATLAB Free':['mdl']}})
    if(!uri)return
    if(uri.scheme!=='file'||uri.authority||!uri.path.endsWith('.mdl'))throw Error('Choisissez un nouveau fichier local .mdl')
    try{await fs.writeFile(uri.fsPath,encode(initial.model),{flag:'wx'})}
    catch(e){
        if((e as NodeJS.ErrnoException).code==='EEXIST')throw Error('Le fichier existe déjà. Choisissez un autre nom ou ouvrez le diagramme existant.')
        throw e
    }
    await vscode.commands.executeCommand('vscode.openWith',uri,editorType)
}

export class BlockEditor implements vscode.CustomTextEditorProvider {
    async resolveCustomTextEditor(document:vscode.TextDocument,panel:vscode.WebviewPanel){
        const engine=new RustSession(), view=panel.webview
        let pending:string|undefined,revision=0
        const send=(msg:object)=>view.postMessage(msg)
        const load=async()=>{
            const version=document.version
            try{
                const model=await decode(document.getText(),text=>engine.call('diagram',text))
                if(version===document.version){
                    revision=version
                    await send({type:'load',version,model})
                }
            }catch(e){if(version===document.version)await send({type:'locked',error:(e as Error).message})}
        }
        const changes=vscode.workspace.onDidChangeTextDocument(event=>{
            if(event.document!==document)return
            if(pending!==undefined&&document.getText().replace(/\r\n/g,'\n')===pending)return
            void load()
        })
        const receive=view.onDidReceiveMessage(async msg=>{
            if(msg?.type==='ready'){await load();return}
            if(msg?.type==='save'){await send({type:'saved',ok:await document.save()});return}
            if(msg?.type==='simulate'){
                try{
                    const {duration,step,input}=msg
                    if(![duration,step,input].every(Number.isFinite))throw Error('Paramètres numériques attendus')
                    const source=encode(msg.model)
                    if(!msg.model.blocks.length)throw Error('Ajoutez un bloc pour commencer.')
                    if(!msg.model.blocks.some((b:{kind:string})=>b.kind==='Scope'))throw Error('Ajoutez un oscilloscope et reliez-le à une sortie.')
                    const {systems}=await engine.call('diagram',source)
                    const result=await engine.call('simulate',JSON.stringify([systems[0],duration,step,input]))
                    await send({type:'result',index:0,stamp:msg.stamp,result})
                }catch(e){await send({type:'result',index:0,stamp:msg.stamp,error:(e as Error).message})}
                return
            }
            if(msg?.type!=='edit'||pending!==undefined)return
            if(revision!==document.version||msg.version!==revision){await load();return}
            try{
                pending=encode(msg.model)
                const original=document.getText()
                if(original.replace(/\r\n/g,'\n')!==pending){
                    const edit=new vscode.WorkspaceEdit()
                    edit.replace(document.uri,new vscode.Range(document.positionAt(0),document.positionAt(original.length)),pending)
                    if(!await vscode.workspace.applyEdit(edit)||document.getText().replace(/\r\n/g,'\n')!==pending){
                        await load()
                        return
                    }
                }
                revision=document.version
                pending=undefined
                await send({type:'ack',version:revision,stamp:msg.stamp})
            }catch(e){await send({type:'locked',error:(e as Error).message})}
            finally{pending=undefined}
        })
        panel.onDidDispose(()=>{changes.dispose();receive.dispose();engine.dispose()})
        showInteractive(panel,diagrams([],true))
    }
}