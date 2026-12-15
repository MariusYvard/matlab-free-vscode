import type {RustSession} from './RustSession'
import {charts} from './Charts'
const escape=(s:string)=>s.replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/>/g,'&gt;').replace(/"/g,'&quot;')
type Field={name:string,kind:string,text:string,value:number,min?:number,max?:number,callback?:string}
interface App{name:string,source:string,fields:Map<string,Field>,handlers:Map<string,string[]>,unsupported:number}

// App Designer emits component properties and callback registrations in createComponents.
// Never evaluate the constructor, startupFcn, or arbitrary UI code.
export function readApp(source:string):App{
    if(source.length>2_000_000)throw Error('Application de plus de deux millions de caractères')
    const name=source.match(/^\s*classdef\s+([A-Za-z]\w*)\s*<\s*matlab\.apps\.AppBase/m)?.[1]
    if(!name)throw Error('Classe App Designer attendue')
    const fields=new Map<string,Field>(),handlers=new Map<string,string[]>()
    let current:string[]|undefined,unsupported=0
    for(const raw of source.split(/\r?\n/)){
        const line=raw.trim()
        if(line.length>65536)throw Error('Ligne de code trop longue')
        if(!line||line.startsWith('%'))continue
        const fn=/^function\s+([A-Za-z]\w*)\s*\(\s*app\s*,\s*(?:event|~)\s*\)\s*$/.exec(line)
        if(fn){
            current=[]
            handlers.set(fn[1],current)
            continue
        }
        if(current){
            if(/^end\b/.test(line))current=undefined
            else current.push(line)
            continue
        }
        const init=/^app\.(\w+)\s*=\s*(ui\w+)\s*\((.*)\);?$/.exec(line)
        if(init){
            const [,key,kind,args]=init
            if(kind==='uifigure')continue
            if(!['uieditfield','uislider','uibutton','uilabel','uiaxes','uispinner','uicheckbox'].includes(kind)||
                kind==='uieditfield'&&!/['"]numeric['"]/.test(args)){unsupported++;continue}
            if(fields.size>=256)throw Error('Plus de 256 composants dans cette application')
            fields.set(key,{name:key,kind,text:key,value:0,...kind==='uislider'?{min:0,max:100}:{}})
            continue
        }
        const m=/^app\.(\w+)\.(Text|Value|Limits|ButtonPushedFcn|ValueChangedFcn)\s*=\s*(.*?);?$/.exec(line)
        if(!m)continue
        const f=fields.get(m[1])
        if(!f)continue
        const rhs=m[3]
        if(m[2]==='Text'&&/^'[^']*'$/.test(rhs))f.text=rhs.slice(1,-1)
        if(m[2]==='Value'&&Number.isFinite(Number(rhs)))f.value=Number(rhs)
        if(m[2]==='Limits'&&rhs.startsWith('[')&&rhs.endsWith(']')){
            const v=rhs.slice(1,-1).trim().split(/[\s,]+/).map(Number)
            if(v.length===2&&v.every(Number.isFinite)&&v[1]>v[0]){f.min=v[0];f.max=v[1]}
        }
        if(m[2].endsWith('Fcn'))f.callback=rhs.match(/^createCallbackFcn\(\s*app,\s*@(\w+),\s*true\s*\)$/)?.[1]
    }
    return {name,source,fields,handlers,unsupported}
}
const input=(f:Field)=>!['uilabel','uibutton','uiaxes'].includes(f.kind)
export function appPage(app:App,output='',error=''){
    const controls=[],buttons=[]
    let disabled=0
    const defaults=Object.fromEntries(Array.from(app.fields,([k,f])=>[k,f.value]))
    for(const f of app.fields.values()){
        if(input(f)){
            const slider=f.kind==='uislider',check=f.kind==='uicheckbox'
            controls.push(`<label>${escape(f.text)}<input data-control="${f.name}" type="${check?'checkbox':slider?'range':'number'}" step="any" value="${f.value}" ${check&&f.value?'checked':''} ${f.min!==undefined?'min="'+f.min+'" max="'+f.max+'"':''}>${slider?'<output>'+f.value+'</output>':''}</label>`)
        }else if(f.kind==='uilabel')controls.push(`<p>${escape(f.text)}</p>`)
        if(!f.callback||!app.handlers.has(f.callback))continue
        try{prepare(app,f.name,defaults)}catch{disabled++;continue}
        buttons.push(`<button data-action-app="${f.name}">${escape(input(f)?'Appliquer · '+f.text:f.text)}</button>`)
    }
    return `<style>#app-grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,230px),1fr));gap:12px}
    #app-grid label{display:grid;grid-template-columns:1fr minmax(70px,1fr) auto;gap:8px;align-items:center}
    #app-grid input{min-width:0;padding:7px;background:var(--vscode-input-background,#eee);border:1px solid var(--vscode-input-border,#8888);color:var(--vscode-input-foreground,#132038)}
    #app-run button{background:var(--vscode-button-background,#1467ad);color:var(--vscode-button-foreground,white);padding:8px 14px}
    #app-grid p{margin:auto 0}#app-form{padding:18px;border:1px solid var(--vscode-panel-border,#8886);border-radius:8px;margin:16px 0}
    #app-error{color:var(--vscode-errorForeground,#b64133)}details summary{cursor:pointer}</style>
    <h1>${escape(app.name)}</h1><small>Vue simplifiée · ${app.fields.size} composants reconnus · ${app.unsupported+disabled} éléments ou actions ignorés · démarrage automatique désactivé</small>
    <form id="app-form"><div id="app-grid">${controls.join('')}</div>
    <nav id="app-run">${buttons.join('')||'Aucune action compatible détectée.'}</nav>
    <div role="alert" id="app-error">${escape(error)}</div></form>${output}
    <details><summary>Consulter la source MATLAB</summary><pre>${escape(app.source)}</pre></details>`
}

// Restrict callbacks to an arithmetic subset with explicit component bindings.
// Build a fresh script from the trusted parser output and finite user values.
function prepare(app:App,id:string,values:Record<string,number>){
    const cb=app.fields.get(id)?.callback,body=cb&&app.handlers.get(cb)
    if(!body||!body.length||body.length>80)throw Error('Action absente ou trop longue')
    const locals=new Set<string>(),script:string[]=[],targets:Field[]=[]
    const fields=new Map(Array.from(app.fields,([k,v])=>[k,{...v}]))
    for(const f of fields.values())if(input(f)){
        const v=values?.[f.name]
        if(!Number.isFinite(v)||f.min!==undefined&&v<f.min||f.max!==undefined&&v>f.max)throw Error('Valeur hors limites · '+f.name)
        f.value=v
    }
    const expr=(s:string)=>{
        const code=s.replace(/\bapp\.(\w+)\.Value\b/g,(_,key)=>{
            const f=fields.get(key)
            if(!f||!input(f)||targets.includes(f))throw Error('Composant numérique inconnu · '+key)
            return '( '+f.value+' )'
        })
        if(!/^[\w\s.+*/^():,-]+$/.test(code)||code.length>512)throw Error('Expression non prise en charge')
        for(const word of code.match(/[a-zA-Z]\w*/g)||[]){
            if(!locals.has(word)&&!['sin','cos','exp','tan','sqrt','abs','log','pi','linspace','sum','mean','round','e','E'].includes(word))
                throw Error('Expression non prise en charge · '+word)
        }
        return code
    }
    for(const line of body){
        if(line.length>1024)throw Error('Instruction trop longue')
        const set=/^app\.(\w+)\.(Value|Text)\s*=\s*(.+?);?$/.exec(line)
        const plot=/^plot\(\s*app\.(\w+)\s*,\s*(.+)\);?$/.exec(line)
        const local=/^([A-Za-z]\w{0,62})\s*=\s*(.+?);?$/.exec(line)
        if(set){
            const field=fields.get(set[1])
            if(field&&targets.includes(field))throw Error('Écritures multiples non prises en charge')
            if(!field||(set[2]==='Text'?field.kind!=='uilabel':!input(field)))throw Error('Sortie incompatible')
            const rhs=set[2]==='Text'?set[3].match(/^num2str\((.+)\)$/)?.[1]:set[3]
            if(!rhs)throw Error('Sortie numérique attendue')
            script.push('disp('+expr(rhs)+');')
            targets.push(field)
        }else if(plot&&fields.get(plot[1])?.kind==='uiaxes')script.push('plot('+expr(plot[2])+');')
        else if(local){
            script.push(local[1]+'='+expr(local[2])+';')
            locals.add(local[1])
        }else throw Error('Action non prise en charge · '+cb)
    }
    if(!targets.length&&!script.some(s=>s.startsWith('plot(')))throw Error('Aucun résultat affichable')
    return {script,fields,targets}
}
export async function runAction(app:App,id:string,values:Record<string,number>,engine:RustSession){
    const {script,fields,targets}=prepare(app,id,values)
    const report=await engine.call('run','clear\n'+script.join('\n'))
    const lines=report.text.trim()?report.text.trim().split('\n'):[]
    if(lines.length!==targets.length||lines.some((s:string)=>!Number.isFinite(Number(s))))throw Error('Chaque sortie doit être un scalaire réel')
    targets.forEach((f,i)=>{if(f.kind==='uilabel')f.text=lines[i];else f.value=Number(lines[i])})
    app.fields=fields
    return report.plots.length?charts(report.plots,app.name):''
}
