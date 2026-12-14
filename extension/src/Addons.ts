import * as vscode from 'vscode'
import { basename, join } from 'node:path'
import { promises as fs } from 'node:fs'
import { RustSession } from './RustSession'
import { encode,makeBlock,type Block } from './BlockModel'
import { editableCopy } from './ImportModel'

interface Package {
    files:Record<string,string>
    models:Record<string,string>
    duplicates:string[]
    skipped:number
}
const empty=():Package=>({files:Object.create(null),models:Object.create(null),duplicates:[],skipped:0})
let active=empty()
let label=''
export const toolboxNames=()=>Object.keys(active.files)
export const lookup=(name:string)=>Object.prototype.hasOwnProperty.call(active.files,name)?active.files[name]:undefined
// Resolve model references only within the explicitly activated library.
export function libraryModel(name:string,source:string){
    const paths=Object.keys(active.models).filter(path=>['.slx','.mdl'].some(ext=>basename(path)===name+ext))
    const directory=(p:string)=>p.slice(0,p.lastIndexOf('/')+1)
    const local=paths.filter(path=>directory(path)===directory(source))
    const candidates=local.length?local:paths
    if(candidates.length===1)return Buffer.from(active.models[candidates[0]],'hex')
}
export function unload(){
    active=empty()
    label=''
}
async function fromFolder(dir:string){
    const pack=empty()
    let remaining=12*1024*1024
    for(const entry of await fs.readdir(dir,{withFileTypes:true})){
        if(!entry.isFile()||!/^([A-Za-z]\w{0,62})\.(m|mdl|slx)$/.test(entry.name)){pack.skipped++;continue}
        const path=join(dir,entry.name)
        const script=entry.name.endsWith('.m')
        const {size}=await fs.lstat(path)
        if(size>Math.min(remaining,(script?1:4)*1024*1024)){pack.skipped++;continue}
        const data=await fs.readFile(path)
        remaining-=data.length
        if(remaining<0)throw Error('Bibliothèque trop grande')
        if(script){
            const name=entry.name.slice(0,-2)
            const text=data.toString('utf8')
            const first=text.split(/\r?\n/).map(line=>line.trim()).find(s=>s&&!s.startsWith('%'))
            if(!/^(function|classdef)\s/.test(first||'')||['startup','finish','slblocks','sl_customization','pathdef','Contents'].includes(name)){pack.skipped++;continue}
            pack.files[name]=text
        }else pack.models[entry.name]=data.toString('hex')
        if(Object.keys(pack.files).length>512||Object.keys(pack.models).length>128)throw Error('Limite de 512 fonctions et 128 modèles')
    }
    return pack
}
export async function activatePackage(folder=false){
    if(!vscode.workspace.isTrusted)throw Error('Ouvrez un dossier de confiance pour charger une bibliothèque.')
    const uri=(await vscode.window.showOpenDialog({canSelectFiles:!folder,canSelectFolders:folder,canSelectMany:false,
        title:folder?'Choisir le dossier des fonctions et blocs':'Choisir une toolbox source',
        filters:folder?undefined:{'Toolbox MATLAB':['mltbx','zip']}}))?.[0]
    if(!uri)return
    if(uri.scheme!=='file'||uri.authority)throw Error('Fichier local attendu')
    const engine=new RustSession()
    try{
        const stat=await fs.lstat(uri.fsPath)
        if(folder?!stat.isDirectory():!stat.isFile()||stat.size>128*1024*1024)throw Error('Dossier local ou archive de 128 Mio maximum attendu.')
        const pack:Package=folder?await fromFolder(uri.fsPath):await engine.call('toolbox',await fs.readFile(uri.fsPath))
        const names=Object.keys(pack.files), models=Object.keys(pack.models)
        if(!names.length&&!models.length)throw Error('Aucune fonction ou modèle accessible. Vérifiez le format et les doublons.')
        const message=basename(uri.fsPath)+' · '+names.length+' fonctions ou classes candidates · '+models.length+' modèles'
        const detail=['Remplace la bibliothèque active de cette fenêtre. Les fonctions locales restent prioritaires. La compatibilité est vérifiée à l’usage.',
            names.slice(0,20).join(', ')+(names.length>20?'…':''),pack.skipped+' éléments ignorés · '+pack.duplicates.length+' noms ambigus exclus'].join('\n')
        if(await vscode.window.showInformationMessage(message,{modal:true,detail},'Activer')!=='Activer')return
        active=pack
        label=basename(uri.fsPath)
        return {names,models}
    }finally{engine.dispose()}
}
export async function browse(){
    if(!label){await activatePackage();if(!label)return}
    const choice=await vscode.window.showQuickPick([
        ...Object.keys(active.models).map(path=>({label:basename(path),description:'Modèle · '+path,path,model:true})),
        ...toolboxNames().map(path=>({label:path,description:'Source MATLAB',path,model:false}))
    ],{title:label,matchOnDescription:true,placeHolder:'Ouvrir un modèle ou consulter une fonction'})
    if(!choice)return
    if(choice.model)return {name:choice.path,data:Buffer.from(active.models[choice.path],'hex')}
    const doc=await vscode.workspace.openTextDocument({language:'matlab',content:active.files[choice.path]})
    await vscode.window.showTextDocument(doc)
}

// Insert a copy of the selected block or subsystem so that the saved MDL stays self-contained.
export async function chooseBlock(engine:RustSession):Promise<Block|undefined>{
    const files=Object.keys(active.models)
    const source=files.length?await vscode.window.showQuickPick([{label:'Parcourir les fichiers locaux',path:''},
        ...files.map(path=>({label:basename(path),path,description:path}))],{title:'Bibliothèque de blocs'}):{path:''}
    if(!source)return
    let bytes:Uint8Array
    if(source.path)bytes=Buffer.from(active.models[source.path],'hex')
    else{
        const uri=(await vscode.window.showOpenDialog({canSelectMany:false,filters:{Modèles:['slx','mdl']}}))?.[0]
        if(!uri)return
        if((await vscode.workspace.fs.stat(uri)).size>32*1024*1024)throw Error('Modèle supérieur à 32 Mio')
        bytes=await vscode.workspace.fs.readFile(uri)
    }
    const {systems}=source.path?await engine.diagram(bytes,async name=>libraryModel(name,source.path)):await engine.call('diagram',bytes)
    const choices:{label:string,description:string,block:Block}[]=[]
    const individual:typeof choices=[]
    for(const sys of systems){
        for(const raw of sys.blocks){
            if(individual.length>=256)break
            if(['Inport','Outport','SubSystem','ModelReference'].includes(raw.type))continue
            try{
                const [block]=editableCopy({blocks:[raw],links:[]},systems,1).blocks
                encode({blocks:[block],wires:[]})
                individual.push({label:block.name,description:block.kind+' · '+sys.name,block})
            }catch{continue}
        }
        if(!sys.blocks.some((b:Block & {type:string})=>b.type==='Inport'))continue
        try{
            const block=makeBlock('SubSystem',0,0)
            block.child=editableCopy(sys,systems,1)
            const parent=systems.flatMap((s:{blocks:{ref:string,name:string}[]})=>s.blocks).find((b:{ref:string})=>b.ref===sys.name)
            block.name=parent?.name||'Module'
            encode({blocks:[block],wires:[]})
            choices.push({label:block.name,description:sys.name+' · '+block.child.blocks.length+' blocs',block})
        }catch{continue}
    }
    choices.push(...individual)
    if(!choices.length)throw Error('Aucun bloc ou sous-système modifiable. Ouvrez le modèle dans la visionneuse.')
    return (await vscode.window.showQuickPick(choices,{title:'Insérer une copie du bloc ou du sous-système'}))?.block
}

export function extensionApi(){
    const isolated=async<T>(run:(s:RustSession)=>Promise<T>)=>{
        const engine=new RustSession()
        try{return await run(engine)}finally{engine.dispose()}
    }
    return Object.freeze({
        apiVersion:1,
        evaluate:(code:string,files:Record<string,string>={})=>isolated(s=>s.project(code,async name=>
            Object.prototype.hasOwnProperty.call(files,name)?files[name]:undefined)),
        inspectMat:(bytes:Uint8Array)=>isolated(s=>s.call('inspect',bytes)),
        readDiagram:(bytes:Uint8Array)=>isolated(s=>s.call('diagram',bytes)),
        simulate:(bytes:Uint8Array,duration:number,step:number,input=1)=>isolated(async s=>{
            const {systems}=await s.call('diagram',bytes)
            return s.call('simulate',JSON.stringify([systems[0],duration,step,input]))
        })
    })
}
