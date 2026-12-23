import {measurementReceiver} from './SaveMeasurements'
import { chooseBlock } from './Addons'
import * as vscode from 'vscode'
import { promises as fs } from 'node:fs'
import { encode,decode,starter,feedback,cascade,mixer,type Model } from './BlockModel'
import { RustSession } from './RustSession'
import { editableCopy } from './ImportModel'
import { showInteractive,file,readDiagram } from './RustTools'
import { diagrams } from './Charts'

export const editorType='matlab-free.blocks'

export async function createDiagram(){
    const initial=await vscode.window.showQuickPick([
        {label:'Échelon, gain et transfert',description:'Premier système prêt à simuler',model:starter()},
        {label:'Sous-systèmes imbriqués',description:'Ouvrir Commande puis Procédé',model:cascade()},
        {label:'Mélangeur à deux voies',description:'Addition et différence dans un sous-système',model:mixer()},
        {label:'Boucle PID',description:'Comparer la consigne à la sortie du procédé',model:feedback()},
        {label:'Diagramme vide',description:'Construire une boucle bloc par bloc',model:{blocks:[],wires:[]}}
    ],{title:'Nouveau diagramme de blocs'})
    if(!initial)return
    await saveNew(initial.model)
}

export async function importDiagram(uri?:vscode.Uri){
    uri??=(await vscode.window.showOpenDialog({canSelectMany:false,filters:{'Diagrammes':['mdl','slx']}}))?.[0]
    if(!uri)return
    const engine=new RustSession()
    try{
        const {systems}=await readDiagram(engine,uri,await file(uri))
        const choices=systems.map((s:{name:string},i:number)=>({label:s.name,description:i?'Sous-système':'Modèle principal',index:i}))
        const choice=systems.length===1?choices[0]:await vscode.window.showQuickPick<{label:string;index:number}>(choices,{title:'Choisissez le système à copier'})
        if(!choice)return
        const source=systems[choice.index]
        let model:Model
        let mode='La copie réorganise les blocs.'
        try{
            model=editableCopy(source,systems)
            if(model.blocks.some(b=>b.child))mode='La copie conserve les niveaux et réorganise les blocs.'
        }catch(e){
            if(!source.expanded)throw e
            model=editableCopy(source)
            mode='Les niveaux ne sont pas modifiables directement. La copie aplatit le modèle.'
        }
        await decode(encode(model),text=>engine.call('diagram',text))
        const action=await vscode.window.showInformationMessage(
            `Copier ${model.blocks.length} blocs et ${model.wires.length} liaisons dans un nouveau MDL ?`,
            {modal:true,detail:'Seul le schéma de calcul reconnu est repris. '+mode+' Les styles, annotations, scripts et réglages du solveur restent dans l’original. Vérifiez la simulation de la copie.'},
            'Créer la copie')
        if(action)await saveNew(model)
    }finally{engine.dispose()}
}

async function saveNew(model:Model){
    const uri=await vscode.window.showSaveDialog({title:'Créer un nouveau diagramme local',filters:{'Diagramme MATLAB Free':['mdl']}})
    if(!uri)return
    if(uri.scheme!=='file'||uri.authority||!uri.path.endsWith('.mdl'))throw Error('Choisissez un nouveau fichier local .mdl')
    try{await fs.writeFile(uri.fsPath,encode(model),{flag:'wx'})}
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
        const exportTable=measurementReceiver(panel)
        const receive=view.onDidReceiveMessage(async msg=>{
            if(msg?.type==='measurements')return exportTable(msg)
            if(msg?.type==='ready'){await load();return}
            if(msg?.type==='save'){await send({type:'saved',ok:await document.save()});return}
            if(msg?.type==='insertModule'){
                try{
                    const block=await chooseBlock(engine)
                    if(block)await send({type:'module',block,stamp:msg.stamp})
                }catch(e){await send({type:'exported',message:(e as Error).message})}
                return
            }
            if(msg?.type==='exportSlx'){
                try{
                    const bytes=await engine.call('saveSlx',encode(msg.model))
                    const uri=await vscode.window.showSaveDialog({title:'Nouvelle archive SLX expérimentale',filters:{'Diagramme':['slx']}})
                    if(!uri)return
                    if(uri.scheme!=='file'||uri.authority||!uri.path.toLowerCase().endsWith('.slx'))throw Error('Choisissez un nouveau fichier local .slx')
                    await fs.writeFile(uri.fsPath,bytes,{flag:'wx'})
                    await send({type:'exported',message:'Archive SLX créée. Vérifiez le modèle avant utilisation externe.'})
                }catch(e){await send({type:'exported',message:'Export SLX impossible · '+(e as Error).message})}
                return
            }
            if(msg?.type==='simulate'){
                try{
                    const {duration,step,input}=msg
                    if(![duration,step,input].every(Number.isFinite))throw Error('Paramètres numériques attendus')
                    const source=encode(msg.model)
                    if(!msg.model.blocks.length)throw Error('Ajoutez un bloc pour commencer.')
                    if(!msg.model.blocks.some((b:{kind:string})=>b.kind==='Scope'))throw Error('Ajoutez un oscilloscope et reliez-le à une sortie.')
                    const {systems}=await engine.call('diagram',source)
                    const report=await engine.traceFrame(JSON.stringify([{...systems[0],stepCounts:true,solver:msg.solver==='stiff'?'stiff':msg.solver==='adaptive'?'adaptive':'fixed'},duration,step,input]))
                    await send({type:'result',index:0,stamp:msg.stamp,frame:report.buffer})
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
