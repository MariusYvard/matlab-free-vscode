import * as vscode from 'vscode'
import { basename, join } from 'node:path'
import { promises as fs } from 'node:fs'
import { RustSession } from './RustSession'
import { encode,makeBlock,type Block } from './BlockModel'
import { editableCopy } from './ImportModel'

interface Component {name:string,kind:string,key:string,unit:string,value:number,inverse?:boolean,parameterUnit?:string}
interface Package {
    components:Record<string,Component>
    apps:Record<string,string>
    opaque:string[]
    files:Record<string,string>
    models:Record<string,string>
    duplicates:string[]
    skipped:number
}
const empty=():Package=>({apps:Object.create(null),opaque:[],components:Object.create(null),files:Object.create(null),models:Object.create(null),duplicates:[],skipped:0})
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
export function compiledFile(name:string){
    return active.opaque.find(p=>basename(p).split('.')[0]===name)
}
// Bind only explicit library references to a verified constitutive law.
export function bindComponents(systems:any[],components=active.components){
    for(const sys of systems){
        for(const graph of [sys,sys.expanded]){
            if(!graph)continue
            for(const b of graph.blocks){
                if(b.type!=='Reference')continue
                const p=b.params
                const match=/^([A-Za-z]\w*)_lib\/(?:[A-Za-z]\w*\/)*([A-Za-z]\w*)$/.exec(p.SourceBlock||'')
                if(!match||!Object.prototype.hasOwnProperty.call(components,match[2]))continue
                const c=components[match[2]]
                if(p.SourceType!==c.name)continue
                if(c.inverse){
                    if(p[c.key]!==undefined||p[c.key+'_unit']!==undefined||
                        p.G_unit!==undefined&&p.G_unit!==c.parameterUnit)throw Error('Paramètres de conductance incompatibles')
                    if(p.G!==undefined){
                        const g=Number(p.G)
                        if(!(g>0&&Number.isFinite(g)&&Number.isFinite(1/g)))throw Error('Conductance numérique positive requise')
                        p[c.key]=String(1/g)
                    }
                }
                p.SourceType=c.kind
                p[c.key]??=String(c.value)
                p[c.key+'_unit']??=c.unit
            }
        }
    }
}
export function unload(){
    active=empty()
    label=''
}
async function fromFolder(dir:string,engine:RustSession){
    const pack=empty()
    let remaining=12*1024*1024
    for(const entry of await fs.readdir(dir,{withFileTypes:true})){
        if(!entry.isFile()||!/^([A-Za-z]\w{0,62})\.(m|c|ssc|mlapp|mdl|slx|p|mexw64|mexa64|mexmaca64|mexmaci64)$/.test(entry.name)){pack.skipped++;continue}
        const path=join(dir,entry.name)
        const [stem,ext]=entry.name.split('.')
        if(ext==='p'||ext.startsWith('mex')){
            if(pack.opaque.length>=512)throw Error('Trop de fichiers compilés')
            pack.opaque.push(entry.name)
            continue
        }
        const script=ext==='m'||ext==='c'||ext==='ssc'
        const {size}=await fs.lstat(path)
        if(size>Math.min(remaining,(script?1:4)*1024*1024)){pack.skipped++;continue}
        const data=await fs.readFile(path)
        remaining-=data.length
        if(remaining<0)throw Error('Bibliothèque trop grande')
        if(script){
            const name=stem
            const text=data.toString('utf8')
            if(ext==='ssc'){
                try{
                    const c:Component=await engine.call('component',text)
                    if(c.name!==stem)throw Error('Nom incorrect')
                    pack.components[stem]=c
                }catch{pack.skipped++}
                if(Object.keys(pack.components).length>128)throw Error('128 composants SSC maximum')
                continue
            }
            if(ext==='c'){
                try{await engine.call('validateMex',text)}catch{pack.skipped++;continue}
            }
            const first=text.split(/\r?\n/).map(line=>line.trim()).find(s=>s&&!s.startsWith('%'))
            if(ext==='m'&&!/^(function|classdef)\s/.test(first||'')||['startup','finish','slblocks','sl_customization','pathdef','Contents'].includes(name)){pack.skipped++;continue}
            if(pack.duplicates.includes(name))continue
            if(pack.files[name]!==undefined){
                pack.duplicates.push(name)
                delete pack.files[name]
            }else pack.files[name]=ext==='c'?'#mfv-mex-c\n'+text:text
        }else if(ext==='mlapp')pack.apps[entry.name]=data.toString('hex')
        else pack.models[entry.name]=data.toString('hex')
        if(Object.keys(pack.files).length>512||Object.keys(pack.models).length>128||Object.keys(pack.apps).length>128)throw Error('Limite de 512 fonctions et 128 modèles')
    }
    return pack
}
export async function activatePackage(folder=false){
    if(!vscode.workspace.isTrusted)throw Error('Ouvrez un dossier de confiance pour charger une bibliothèque.')
    const uri=(await vscode.window.showOpenDialog({canSelectFiles:!folder,canSelectFolders:folder,canSelectMany:false,
        title:folder?'Choisir le dossier des fonctions et blocs':'Choisir une toolbox source',
        filters:folder?undefined:{'Toolbox MATLAB':['mltbx','zip','mlappinstall']}}))?.[0]
    if(!uri)return
    if(uri.scheme!=='file'||uri.authority)throw Error('Fichier local attendu')
    const engine=new RustSession()
    try{
        const stat=await fs.lstat(uri.fsPath)
        if(folder?!stat.isDirectory():!stat.isFile()||stat.size>128*1024*1024)throw Error('Dossier local ou archive de 128 Mio maximum attendu.')
        const pack:Package=folder?await fromFolder(uri.fsPath,engine):await engine.call('toolbox',await fs.readFile(uri.fsPath))
        const names=Object.keys(pack.files), models=Object.keys(pack.models)
        const apps=Object.keys(pack.apps),components=Object.keys(pack.components)
        if(!names.length&&!models.length&&!apps.length&&!components.length&&!pack.opaque.length)throw Error('Aucune fonction ou modèle accessible. Vérifiez le format et les doublons.')
        const message=basename(uri.fsPath)+' · '+names.length+' sources · '+models.length+' modèles · '+apps.length+' applications · '+components.length+' composants SSC'
        const detail=['Remplace la bibliothèque active de cette fenêtre. Les fonctions locales restent prioritaires. La compatibilité est vérifiée à l’usage.',
            pack.opaque.length+' fichiers P-code ou MEX natifs non exécutés. Une source homonyme compatible peut être utilisée à leur place.',
            names.slice(0,20).join(', ')+(names.length>20?'…':''),pack.skipped+' éléments ignorés · '+pack.duplicates.length+' noms ambigus exclus'].join('\n')
        if(await vscode.window.showInformationMessage(message,{modal:true,detail},'Activer')!=='Activer')return
        active=pack
        label=basename(uri.fsPath)
        return {names,models,apps,components,opaque:pack.opaque}
    }finally{engine.dispose()}
}
export async function browse(){
    if(!label){await activatePackage();if(!label)return}
    const choice=await vscode.window.showQuickPick([
        ...Object.keys(active.apps).map(path=>({label:basename(path),description:'Application · '+path,path,model:true})),
        ...active.opaque.map(path=>({label:basename(path),description:'Fichier compilé · diagnostic uniquement',path,model:true})),
        ...Object.keys(active.components).map(path=>({label:path+'.ssc',description:'Composant · '+active.components[path].kind,path:path+'.ssc',model:false})),
        ...Object.keys(active.models).map(path=>({label:basename(path),description:'Modèle · '+path,path,model:true})),
        ...toolboxNames().map(path=>({label:path,description:active.files[path].startsWith('#mfv-mex-c')?'MEX C portable':'Source MATLAB',path,model:false}))
    ],{title:label,matchOnDescription:true,placeHolder:'Ouvrir un modèle ou consulter une fonction'})
    if(!choice)return
    if(choice.model)return {name:choice.path,data:Buffer.from(active.models[choice.path]??active.apps[choice.path]??'','hex')}
    if(choice.path.endsWith('.ssc')){
        const c=active.components[choice.path.slice(0,-4)]
        await vscode.window.showInformationMessage(c.name+' · '+c.kind+' · '+c.key+' = '+c.value+' '+c.unit)
        return
    }
    const source=active.files[choice.path]
    const doc=await vscode.workspace.openTextDocument({language:source.startsWith('#mfv-mex-c')?'c':'matlab',content:source.replace(/^#mfv-mex-c\n/,'')})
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

export function extensionApi(lifetime?: {dispose():void}[]){
    // Each handle owns exactly one serialized workspace. Never reuse a
    // persistent engine for the existing stateless entry points.
    const active=new Set<RustSession>()
    let closed=false
    lifetime?.push({dispose(){
        closed=true
        for(const engine of active)engine.dispose()
        active.clear()
    }})
    const evaluate=(s:RustSession,code:string,files:Record<string,string>)=>
        s.project(code,async name=>Object.prototype.hasOwnProperty.call(files,name)?files[name]:undefined)
    const createSession=()=>{
        if(closed)throw Error('Extension arrêtée')
        if(active.size>=8)throw Error('Limite de 8 sessions persistantes atteinte')
        const s=new RustSession()
        active.add(s)
        return Object.freeze({
            evaluate:(code:string,files:Record<string,string>={})=>evaluate(s,code,files),
            evaluateSequence:(scripts:readonly string[])=>s.sequence(scripts),
            setMatrix:s.setMatrix.bind(s),
            getMatrix:s.getMatrix.bind(s),
            simulateTraces:s.simulateTraces.bind(s),
            saveMat:()=>s.call('save'),
            loadMat:(bytes:Uint8Array)=>s.call('load',Uint8Array.from(bytes)),
            clear:()=>s.call('run','clear'),
            runtime:()=>s.runtime(),
            dispose(){if(active.delete(s))s.dispose()}
        })
    }
    const isolated=async<T>(run:(s:RustSession)=>Promise<T>)=>{
        const engine=new RustSession()
        try{return await run(engine)}finally{engine.dispose()}
    }
    const simulateModel=(bytes:Uint8Array,code:string|null,duration:number,step:number,input:number)=>{
        if (code!==null && typeof code!=='string') throw Error('Code MATLAB attendu')
        const header=Buffer.from(JSON.stringify([code,duration,step,input])+'\0')
        if(header.length+bytes.length>32*1024*1024)throw Error('Projet supérieur à 32 Mio')
        const frame=Buffer.concat([header,bytes])
        return isolated(s=>s.call('simulateProject',frame))
    }
    return Object.freeze({
        apiVersion:1,
        createSession,
        evaluateBatch:(scripts:string[])=>isolated(s=>s.call('evaluateBatch',JSON.stringify(scripts))),
        evaluate:(code:string,files:Record<string,string>={})=>isolated(s=>evaluate(s,code,files)),
        inspectComponent:(text:string)=>isolated(s=>s.call('component',text)),
        extractApp:(bytes:Uint8Array)=>isolated(s=>s.call('extract',bytes)),
        evaluateMex:(source:string,code:string)=>isolated(s=>s.project(code,async name=>name==='gateway'?'#mfv-mex-c\n'+source:undefined)),
        inspectMat:(bytes:Uint8Array)=>isolated(s=>s.call('inspect',bytes)),
        readDiagram:(bytes:Uint8Array)=>isolated(s=>s.call('diagram',bytes)),
        simulateProject:(bytes:Uint8Array,code:string,duration:number,step:number,input=1)=>
            simulateModel(bytes,code,duration,step,input),
        simulate:(bytes:Uint8Array,duration:number,step:number,input=1)=>
            simulateModel(bytes,null,duration,step,input)
    })
}
