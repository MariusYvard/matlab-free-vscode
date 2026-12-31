import {channel} from 'node:diagnostics_channel'
import {measurementReceiver} from './SaveMeasurements'
import {inspectLargeMat} from './LargeMat'
import {handleMatImport,matImportControls} from './MatImport'
import {additionalSource, specialSource, projectIdentifier, wildcardNames, classFolder, classSource} from './ProjectPath'
import {readApp,appPage,runAction} from './AppDesigner'
import {lookup,libraryModel,bindComponents,compiledFile} from './Addons'
import { randomBytes } from 'node:crypto'
import { promises as fs, readFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { viewerStyle } from './ViewerStyle'
import { type PlotPacket, packPlots, readFigures, isFigureFrame } from './PlotFrame'
import { charts, diagrams } from './Charts'
import * as vscode from 'vscode'
import { basename } from 'path'
import { availableParallelism } from 'node:os'
import { RustSession } from './RustSession'
import { VariableExplorerPanel, WorkspaceVar } from './VariableExplorerPanel'

const { window, workspace } = vscode
const escape = (s: string) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;')
const page = (body: string, nonce?: string) => `<!DOCTYPE html><html lang="fr"><head>
<meta charset="UTF-8"><meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'unsafe-inline'; script-src ${nonce ? "'nonce-"+nonce+"'" : "'none'"}">
<style>
body{max-width:980px;margin:2em auto;padding:0 2em;color:var(--vscode-foreground)}
h1{font-size:1.55em} h2{font-size:1.1em} article{border-top:1px solid var(--vscode-panel-border);padding:.8em 0}
pre{overflow:auto;line-height:1.65;background:var(--vscode-textCodeBlock-background);padding:1em}
small{font-weight:normal;color:var(--vscode-descriptionForeground)}
svg{width:100%;font-size:12px;fill:currentColor} polyline{stroke:var(--vscode-charts-blue);fill:none;stroke-width:2}
nav {display:flex;gap:.4em;margin:.7em 0;flex-wrap:wrap}
button,select{background:var(--vscode-button-secondaryBackground,#34445c);color:var(--vscode-button-secondaryForeground,#fff);border:0;border-radius:4px;padding:.4em .8em;cursor:pointer}
canvas,.interactive svg{display:block;width:100%;touch-action:none;cursor:grab;margin:1em 0}
canvas:active,.interactive svg:active{cursor:grabbing}
canvas:focus,.interactive svg:focus{outline:1px solid var(--vscode-focusBorder,#398cda)}
${nonce?viewerStyle:''}</style></head><body>${body}${nonce?'<script nonce="'+nonce+'">'+readFileSync(join(__dirname,'viewer.js'),'utf8')+'</script>':''}</body></html>`

export function showInteractive(panel:vscode.WebviewPanel,body:string) {
    panel.webview.options={enableScripts:true,localResourceRoots:[]}
    panel.webview.html=page(body,randomBytes(18).toString('base64'))
}

type FigureState={ready:boolean,revision:number,packet:PlotPacket,file:string,reconstructed:boolean}
const figures=new WeakMap<vscode.WebviewPanel,FigureState>()

// Keep one shell and one latest snapshot. Hidden VS Code pages can be
// destroyed and ask for the current snapshot again after a reveal.
export function showFigures(panel:vscode.WebviewPanel,packet:PlotPacket,file='',reconstructed=false){
    const send=(state:FigureState)=>{
        const rev=state.revision
        const offline=()=>{if(state.revision===rev)state.ready=false}
        void panel.webview.postMessage({type:'figures',revision:rev,file:state.file,
            reconstructed:state.reconstructed,...state.packet}).then(ok=>{if(!ok)offline()},offline)
    }
    const current=figures.get(panel)
    if(current){
        current.revision++
        Object.assign(current,{packet,file,reconstructed})
        if(current.ready)send(current)
        return
    }
    const state={ready:false,revision:0,packet,file,reconstructed}
    figures.set(panel,state)
    const exportTable=measurementReceiver(panel)
    const listener=panel.webview.onDidReceiveMessage(m=>{
        if(m?.type==='measurements')return exportTable(m)
        if(m?.type==='figuresReady'){state.ready=true;send(state)}
    })
    panel.onDidDispose(()=>{listener.dispose();figures.delete(panel)})
    showInteractive(panel,'<div id="plot-region" aria-busy="true">Chargement des figures…</div>')
}

interface Entry {
    name: string
    shape: number[]
    class: string
    complex: boolean
    loaded: boolean
    preview?: string
    reason?: string
}

export async function file(uri: vscode.Uri) {
    if ((await workspace.fs.stat(uri)).size > 32*1024*1024) throw Error('Limite de 32 Mio dépassée.')
    return workspace.fs.readFile(uri)
}

export async function readDiagram(engine:RustSession,uri:vscode.Uri,data:Uint8Array){
    const report=await engine.diagram(data,async name=>{
        if(workspace.isTrusted&&uri.scheme==='mfv-library')return libraryModel(name,uri.path.slice(1))
        if(!workspace.isTrusted || uri.scheme!=='file' || uri.authority)return
        const dir=dirname(uri.fsPath)
        const paths=['slx','mdl'].map(ext=>join(dir,`${name}.${ext}`))
        const stats=await Promise.all(paths.map(p=>fs.lstat(p).catch(()=>undefined)))
        if(stats.filter(Boolean).length!==1)return
        const index=stats.findIndex(s=>s?.isFile() && s.size<=32*1024*1024)
        if(index>=0)return fs.readFile(paths[index])
    })
    bindComponents(report.systems)
    return report
}

// Subscribe only during a benchmark. No source, variable, URI or output
// content is ever sent on this in-process channel.
const latency=channel('matlab-free.section')
export class RustTools implements vscode.CustomReadonlyEditorProvider {
    readonly output = window.createOutputChannel('MATLAB · Rust')
    private engine = new RustSession(true)
    private jobs = new Set<RustSession>()
    private batch = false
    private disposed = false
    private vars: WorkspaceVar[] = []
    private figure?: vscode.WebviewPanel
    // Keep an isolated run immediate. Bursts of sections share one channel
    // reveal. Drain at 8 ms twice, then at 24 ms while output stays busy.
    private buffered=''
    private timer?:ReturnType<typeof setTimeout>
    private due=Infinity
    private firstDrain=false
    private lastWrite=-Infinity
    private lastReveal=-Infinity
    // A changed result after a burst of equal lines is useful immediately.
    // Retain at most one short line and limit early drains to one per 16 ms.
    private previousLine?:string
    private repeats=0
    private lastTransition=-Infinity
    private reveal(){
        const now=performance.now()
        if(now-this.lastReveal>=250 && (!this.timer || now-this.lastWrite>24)){
            this.output.show(true)
            this.lastReveal=now
        }
    }
    private flush(){
        if(this.timer)clearTimeout(this.timer)
        this.timer=undefined
        if(this.buffered)this.output.append(this.buffered)
        this.buffered=''
        this.previousLine=undefined
        this.repeats=0
    }
    private scheduleDrain(delay:number){
        this.due=performance.now()+delay
        this.timer=setTimeout(this.drain,delay)
    }
    private readonly drain=()=>{
        const text=this.buffered
        this.buffered=''
        if(!text){this.timer=undefined;return}
        const start=latency.hasSubscribers?performance.now():undefined
        this.output.append(text)
        if(start!==undefined)latency.publish({drain:start,appended:performance.now(),length:text.length})
        this.scheduleDrain(this.firstDrain?8:24)
        this.firstDrain=false
    }
    private write(text:string){
        if(this.disposed)return
        const now=performance.now()
        // A drain timer may still be armed although the previous batch is
        // already visible. Do not park a new, isolated result behind the
        // 24 ms throttle after an idle gap. Never overtake queued text.
        if(this.buffered.length+text.length>65536 ||
            (this.timer && !this.buffered && now-this.lastWrite>8))this.flush()
        const transition=this.repeats>=2 && text!==this.previousLine && now-this.lastTransition>=16
        this.repeats=text===this.previousLine?this.repeats+1:0
        this.previousLine=text.length<=4096?text:undefined
        this.lastWrite=now
        if(this.timer){
            this.buffered+=text
            // A sequence of resolved commands can monopolize the microtask
            // queue past a timer deadline. Drain once in order, instead of
            // waiting for an additional event-loop turn after the burst.
            if(now>=this.due||transition){
                if(transition)this.lastTransition=now
                clearTimeout(this.timer)
                this.drain()
            }
            return
        }
        this.output.append(text)
        // A short batch should not pay the steady-state throttle. Retain
        // batching for sustained logs and only schedule while data arrives.
        this.firstDrain=true
        this.scheduleDrain(8)
    }
    private line(text:string){
        if(this.disposed)return
        this.flush()
        this.output.appendLine(text)
    }

    runtime() { return this.engine.runtime() }
    interrupt() { return this.engine.interrupt() }

    restart() {
        this.engine.dispose()
        this.engine = new RustSession(true)
        this.vars = []
        VariableExplorerPanel.update(this.vars)
        this.figure?.dispose()
        this.flush()
        this.lastReveal=-Infinity
        this.output.clear()
    }

    dispose() {
        if(this.disposed)return
        this.disposed=true
        this.flush()
        this.stopBatch()
        this.engine.dispose()
        this.output.dispose()
        this.figure?.dispose()
    }

    async parallelSections(source:string) {
        const sections = source.split(/^\s*%%[^\r\n]*/m).map(code=>code.trim()).filter(Boolean)
        if (sections.length < 2 || sections.length > 32)
            throw Error('Délimitez 2 à 32 sections indépendantes avec %% dans le fichier actif.')
        if (this.batch) throw Error('Un calcul parallèle est déjà en cours.')
        this.batch = true
        const results: {text:string, error?:string}[] = []
        let next = 0
        this.reveal()
        try {
            await window.withProgress({
                location:vscode.ProgressLocation.Notification,
                title:'MATLAB · Sections indépendantes',
                cancellable:true
            }, async (progress, token)=>{
                const cancel = token.onCancellationRequested(()=>this.stopBatch())
                const run = async ()=>{
                    while (!token.isCancellationRequested && !this.disposed && next < sections.length) {
                        const index = next++
                        const task = new RustSession()
                        this.jobs.add(task)
                        try {
                            const result = await task.call('run',sections[index])
                            results[index] = {text:result.text || result.vars.length+' variable(s)'}
                        } catch(e) {
                            results[index] = {text:'',error:(e as Error).message}
                        } finally {
                            this.jobs.delete(task)
                            task.dispose()
                        }
                        progress.report({increment:100/sections.length})
                    }
                }
                try {
                    const width = Math.min(4,sections.length,availableParallelism())
                    await Promise.all(Array.from({length:width},run))
                } finally { cancel.dispose() }
                if (token.isCancellationRequested) throw Error('Calcul parallèle annulé.')
            })
            for (const [i,r] of results.entries())
                this.line('%% Section '+(i+1)+'\n'+(r.error?'Erreur · '+r.error:r.text))
            return results
        } finally {
            this.stopBatch()
            this.batch=false
        }
    }

    private stopBatch() {
        for (const task of this.jobs) task.dispose()
        this.jobs.clear()
    }

    async sequenceSections(source: string, uri?: vscode.Uri) {
        const blocks = source.split(/^[ \t]*%%[^\r\n]*/m).map(code=>code.trim()).filter(Boolean)
        if (blocks.length < 2 || blocks.length > 32)
            throw Error('Délimitez 2 à 32 sections non vides avec %% dans le fichier actif.')
        this.reveal()
        try {
            const result = await this.engine.sequence(blocks)
            const text = result.steps.map((s:{text:string},i:number) =>
                'Section ' + (i+1) + '\n' + s.text).join('\n')
            const plots = result.steps.flatMap((s:{plots:unknown[]}) => s.plots)
            this.present({vars:result.vars, text, plots},uri)
            return result
        } catch(e) {
            this.line((e as Error).message)
            throw e
        }
    }

    private present(report: {vars: WorkspaceVar[],text:string,plots:Parameters<typeof charts>[0]}, uri?: vscode.Uri, packet?:PlotPacket) {
        this.vars = report.vars
        VariableExplorerPanel.update(this.vars)
        this.write(report.text || `Rust · ${this.vars.length} variable(s)\n`)
        if (packet || report.plots.length) {
            if (!this.figure) {
                this.figure = window.createWebviewPanel('mfvRustPlot', 'Figures · Rust',
                    {viewColumn: vscode.ViewColumn.Beside, preserveFocus:true}, {localResourceRoots:[]})
                this.figure.onDidDispose(() => { this.figure = undefined })
            }
            showFigures(this.figure,packet??packPlots(report.plots),uri && basename(uri.path))
            this.figure.reveal(undefined, true)
        }
    }

    async run(source: string, uri?: vscode.Uri) {
        const measured=latency.hasSubscribers
        const enter=measured?performance.now():0
        this.reveal()
        try {
            const engine=this.engine
            const start=measured?performance.now():0
            const result = await engine.project(source, {create:()=>projectResolver(uri)},true)
            const ready=measured?performance.now():0
            if(this.disposed||engine!==this.engine)throw Error('Session fermée')
            const {report,packet}=isFigureFrame(result)?readFigures(result):{report:result,packet:undefined}
            this.present(report,uri,packet)
            if(measured)latency.publish({enter,start,ready,present:performance.now(),buffered:!!this.buffered})
            return report
        } catch (e) {
            this.line((e as Error).message)
            throw e
        }
    }

    showVariables() {
        VariableExplorerPanel.show(name=>this.engine.getMatrix(name),
            (name,expected,row,col,value,active)=>{
                const engine=this.engine
                return engine.editCell(name,expected,row,col,value,()=>engine===this.engine&&active())
            })
        VariableExplorerPanel.update(this.vars)
    }

    async load(uri?: vscode.Uri) {
        uri ??= (await window.showOpenDialog({filters:{MAT:['mat']},canSelectMany:false}))?.[0]
        if (!uri) return
        const data = await file(uri)
        const { entries }: {entries: Entry[]} = await this.engine.call('inspect', data)
        const names = entries.filter(e => e.loaded).map(e => e.name)
        if (!names.length) throw Error('Aucune variable compatible à importer.')
        const message = `Remplacer les variables Rust par ${names.length} sur ${entries.length} variable(s) de ${basename(uri.path)} ?`
        if (!await window.showWarningMessage(message, {modal:true,detail:names.join(', ')}, 'Importer')) return
        const result = await this.engine.call('load', data)
        this.vars = result.vars
        this.showVariables()
    }

    async importTable(uri?: vscode.Uri) {
        uri ??= (await window.showOpenDialog({filters:{'CSV / Excel':['csv','xlsx']}, canSelectMany:false}))?.[0]
        if (!uri) return
        const name = await window.showInputBox({prompt:'Nom de la nouvelle matrice',value:'data',
            validateInput: s => !/^[A-Za-z][A-Za-z0-9_]{0,62}$/.test(s) ? 'Identifiant MATLAB attendu' :
                this.vars.some(v=>v.name===s) ? 'Cette variable existe déjà' : undefined})
        if (!name) return
        const bytes = Buffer.concat([Buffer.from(name+'\0'),await file(uri)])
        this.vars = await this.engine.call(/\.xlsx$/i.test(uri.path) ? 'loadXlsx' : 'loadCsv',bytes)
        this.showVariables()
    }

    async exportTable() {
        const choices = this.vars.filter(v=>['logical','double'].includes(v.class) && v.size.split('×').length===2)
        if (!choices.length) throw Error('Aucune matrice réelle 2D à exporter.')
        const name = await window.showQuickPick(choices.map(v=>v.name),{placeHolder:'Matrice à exporter'})
        if (!name) return
        const uri = await window.showSaveDialog({filters:{'CSV':['csv'],'Excel':['xlsx']}})
        if (!uri) return
        if (!/\.(csv|xlsx)$/i.test(uri.path)) throw Error('Choisir un fichier CSV ou XLSX.')
        const bytes = await this.engine.call(/\.xlsx$/i.test(uri.path) ? 'saveXlsx' : 'saveCsv',name)
        await workspace.fs.writeFile(uri,bytes)
        window.setStatusBarMessage('Matrice enregistrée',4000)
    }

    async snapshot():Promise<Uint8Array> {
        return this.engine.call('save','checkpoint-v2')
    }

    async restoreSnapshot(data:Uint8Array) {
        const result=await this.engine.call('restoreCheckpoint',data)
        this.vars=result.vars
        VariableExplorerPanel.update(this.vars)
    }

    async save() {
        const data = await this.engine.call('save')
        const uri = await window.showSaveDialog({filters:{MAT:['mat']}})
        if (!uri) return
        if (!uri.path.toLowerCase().endsWith('.mat')) throw Error('Choisir un nom se terminant par .mat')
        await workspace.fs.writeFile(uri,data)
        window.setStatusBarMessage('Variables Rust enregistrées en MAT Level 5', 5000)
    }

    async extract(uri?: vscode.Uri) {
        uri ??= (await window.showOpenDialog({filters:{MLX:['mlx']},canSelectMany:false}))?.[0]
        if (!uri) return
        const { code } = await this.engine.call('extract',await file(uri))
        const doc = await workspace.openTextDocument({language:'matlab',content:code})
        await window.showTextDocument(doc)
    }

    openCustomDocument(uri: vscode.Uri) { return {uri, dispose() {}} }
    async resolveCustomEditor(doc: vscode.CustomDocument, panel: vscode.WebviewPanel) {
        return this.displayModel(doc.uri,panel)
    }
    async showLibraryModel(name:string,bytes:Uint8Array){
        const uri=vscode.Uri.from({scheme:'mfv-library',path:'/'+name})
        const panel=window.createWebviewPanel('mfvLibrary',basename(name),vscode.ViewColumn.Beside,{localResourceRoots:[]})
        await this.displayModel(uri,panel,bytes)
    }
    async browseMat(uri:vscode.Uri){
        if(uri.scheme!=='file'||uri.authority||!/\.mat$/i.test(uri.path))
            throw Error(vscode.env.language.startsWith('fr')?'Choisissez un fichier MAT local.':'Select a local MAT file.')
        const panel=window.createWebviewPanel('mfvMatBrowser',basename(uri.path),vscode.ViewColumn.Beside,{localResourceRoots:[]})
        await this.displayModel(uri,panel,undefined,true)
    }
    private async displayModel(uri:vscode.Uri,panel:vscode.WebviewPanel,bytes?:Uint8Array,pages=false){
        const title = `<h1>${escape(basename(uri.path))}</h1>`
        panel.webview.options = {enableScripts:false,localResourceRoots:[]}
        try {
            if(/\.(p|mex|mexw64|mexa64|mexmaci64|mexmaca64)$/i.test(uri.path)){
                const pcode=/\.p$/i.test(uri.path)
                panel.webview.html=page(title+'<h2>'+(pcode?'P-code MATLAB':'Module MEX natif')+'</h2><p>Format identifié par son extension. Ce fichier reste fermé dans le moteur WebAssembly.</p><p>Activez un dossier contenant une fonction .m ou une passerelle .c compatible de même nom. Pour exécuter le fichier original, consultez interop/mfv_call.m dans le dépôt. MATLAB et un fichier de confiance sont requis.</p>')
                return
            }
            if(!bytes&&uri.scheme==='file'&&!uri.authority&&/\.mat$/i.test(uri.path)&&
                (pages||(await workspace.fs.stat(uri)).size>32*1024*1024)){
                let closed=false
                const listener=panel.onDidDispose(()=>{closed=true})
                try{
                    const index=await inspectLargeMat(uri.fsPath,()=>closed)
                    if(closed)return
                    const fr=vscode.env?.language?.startsWith('fr')??true
                    const pager=(id:number)=>{
                        const e=index.entries[id]
                        if(!e.preview||!/^[A-Za-z]\w{0,62}$/.test(e.name))return ''
                        if(e.shape.includes(0))return '<form data-page="'+id+'">'+matImportControls(e,fr)+'<output aria-live="polite"></output></form>'
                        const field=(name:string,max:number,label:string)=>'<label>'+label+' <input name="'+name+'" type="number" step="1" min="1" max="'+max+'" value="1" required></label> '
                        return '<form data-page="'+id+'">'+field('row',e.shape[0],fr?'Ligne':'Row')+field('col',e.shape[1],fr?'Colonne':'Column')+
                            '<button type="submit" formnovalidate>'+(fr?'Afficher':'Show')+'</button> '+matImportControls(e,fr)+'<output aria-live="polite"></output></form>'
                    }
                    let busy=false
                    const receiver=panel.webview.onDidReceiveMessage(async msg=>{
                        if(busy||closed||(msg?.type!=='matPage'&&msg?.type!=='matImport')||!Number.isSafeInteger(msg.id))return
                        const e=index.entries[msg.id]
                        if(!e?.preview)return
                        const {row,col,id}=msg
                        busy=true
                        try{
                            if(msg.type==='matImport'){
                                const engine=this.engine
                                const status=await handleMatImport(uri.fsPath,index.source,e,msg,fr,
                                    ()=>closed||!workspace.isTrusted||engine!==this.engine,async(name,rows,cols,real,imag)=>{
                                        const result=await engine.insertMatrix(name,rows,cols,real,imag)
                                        if(engine!==this.engine)return
                                        this.vars=result.vars
                                        VariableExplorerPanel.update(this.vars)
                                    },async()=>{
                                        const target=await window.showSaveDialog({filters:{MAT:['mat']},
                                            saveLabel:fr?'Créer une copie creuse':'Save sparse copy'})
                                        return target?.scheme==='file'&&!target.authority?target.fsPath:undefined
                                    })
                                if(!closed)await panel.webview.postMessage({type:'matResult',id,status,imported:true})
                                return
                            }
                            const result=await inspectLargeMat(uri.fsPath,()=>closed,{name:e.name,row,col})
                            const entry=result.entries[0]
                            if(result.source!==index.source||result.entries.length!==1||!entry.preview||entry.kind!==e.kind||entry.complex!==e.complex||
                                entry.shape.join()!==e.shape.join())throw Error('MAT')
                            const rows=entry.preview.split('\n'),cols=rows[0].split('\t').length
                            const status=(row+1)+'–'+(row+rows.length)+' × '+(col+1)+'–'+(col+cols)+' · '+result.readBytes+(fr?' octets lus':' bytes read')
                            if(!closed)await panel.webview.postMessage({type:'matResult',id,status,preview:entry.preview})
                        }catch{
                            const status=fr?'Page indisponible. Rechargez le fichier ou vérifiez les limites.':'Page unavailable. Reload the file or check limits.'
                            if(!closed)await panel.webview.postMessage({type:'matResult',id,status})
                        }finally{busy=false}
                    })
                    panel.onDidDispose(()=>{closed=true;receiver.dispose()})
                    const label=index.format?'MAT v7.3 HDF5':fr?'MAT niveau 5':'MAT Level 5'
                    const summary=label+(fr?' · lecture partielle · aperçu 8 × 6 maximum · import sélectif en double précision':' · partial read · preview up to 8 × 6 · selective import as double')
                    const details=fr?'blocs compressés ignorés · autres blocs ignorés · octets lus':'skipped compressed blocks · other skipped blocks · bytes read'
                    const notice=summary+'<br>'+details+'<br>'+index.compressed+' · '+index.other+' · '+index.readBytes
                        +(index.partial?(fr?' · index incomplet':' · incomplete index'):'')
                    showInteractive(panel,title+'<p>'+notice+'</p><div id="mat-browser"><nav><input id="mat-search" type="search" aria-label="Filter" placeholder="'+(fr?'Filtrer':'Filter')+'"><select id="mat-mode" aria-label="Type"><option value="">'+(fr?'Tout':'All')+'</option><option value="preview">'+(fr?'Aperçu':'Preview')+'</option><option value="complex">'+(fr?'Complexes':'Complex')+'</option></select><strong id="mat-total"></strong></nav>'+
                        index.entries.map((e,id)=>'<article data-mode="metadata '+(e.preview?'preview ':'')+(e.complex?'complex':'')+'"><h2>'+escape(e.name)+' <small>'+e.shape.join(' × ')+' · '+escape(e.kind)+(e.complex?' · complex':'')+'</small></h2>'+pager(id)+(e.preview?'<pre>'+escape(e.preview)+'</pre>':'')+'</article>').join('')+'</div>')
                }finally{listener.dispose()}
                return
            }
            const data = bytes??await file(uri)
            if(/\.(mltbx|mlappinstall)$/i.test(uri.path)){
                const pkg=await this.engine.call('toolbox',data)
                const group=(label:string,items:string[])=>items.length?
                    '<h2>'+label+' · '+items.length+'</h2><ul>'+items.map(x=>'<li>'+escape(x)+'</li>').join('')+'</ul>':''
                panel.webview.html=page(title+'<p>Contenu reconnu en lecture seule. Aucune installation ni activation.</p>'+
                    group('Fonctions',Object.keys(pkg.files))+group('Modèles',Object.keys(pkg.models))+
                    group('Applications',Object.keys(pkg.apps))+group('Composants',Object.keys(pkg.components))+
                    group('Fichiers protégés ou compilés',pkg.opaque)+group('Doublons',pkg.duplicates)+
                    '<p>Entrées ignorées · '+Number(pkg.skipped)+'</p>')
                return
            }
            if(/\.(mlapp|m)$/i.test(uri.path)){
                const source=/\.mlapp$/i.test(uri.path)?(await this.engine.call('extract',data)).code:Buffer.from(data).toString('utf8')
                const app=readApp(source)
                let busy=false
                const receiver=panel.webview.onDidReceiveMessage(async msg=>{
                    if(busy||msg?.type!=='appAction'||typeof msg.id!=='string')return
                    busy=true
                    const worker=new RustSession()
                    try{
                        if(!workspace.isTrusted)throw Error('Ouvrez un espace de confiance pour calculer.')
                        const output=await runAction(app,msg.id,msg.values,worker)
                        showInteractive(panel,appPage(app,output))
                    }catch(err){showInteractive(panel,appPage(app,'',(err as Error).message))}
                    finally{busy=false;worker.dispose()}
                })
                panel.onDidDispose(()=>receiver.dispose())
                showInteractive(panel,appPage(app))
                return
            }
            if (/\.(slx|mdl)$/i.test(uri.path)) {
                const {systems}=await readDiagram(this.engine,uri,data)
                // Accept numeric settings, never a graph or code supplied by the panel.
                const solver=new RustSession()
                let last:{index:number,report:Uint8Array}|undefined
                let busy=false
                const exportTable=measurementReceiver(panel)
                const receiver=panel.webview.onDidReceiveMessage(async msg=>{
                    if(msg?.type==='measurements')return exportTable(msg)
                    if(busy||!Number.isInteger(msg?.index)||!systems[msg.index])return
                    if(msg.type==='pullBindings'||msg.type==='storeTraces'){
                        busy=true
                        const index=msg.index
                        const reply=(payload:object)=>panel.webview.postMessage({type:'workspace',index,...payload})
                        try{
                            if(!workspace.isTrusted)throw Error('Ouvrez un espace de confiance pour échanger les variables.')
                            if(msg.type==='pullBindings'){
                                last=undefined
                                const names=systems[index].parameters
                                const bindings=await this.engine.call('modelBindings',JSON.stringify(names))
                                await reply({bindings,message:`${Object.keys(bindings).length} / ${names.length} paramètres lus. Les autres champs restent inchangés.`})
                            }else{
                                if(!last||last.index!==index)throw Error('Relancez la simulation.')
                                const report=await this.engine.call('importBinary',last.report)
                                last=undefined
                                this.vars=report.vars
                                VariableExplorerPanel.update(this.vars)
                                await reply({stored:true,message:'Sorties importées dans les variables · temps en première colonne.'})
                            }
                        }catch(e){await reply({message:(e as Error).message})}
                        finally{busy=false}
                        return
                    }
                    if(msg.type!=='simulate'||
                        ![msg.duration,msg.step,msg.input].every(Number.isFinite))return
                    busy=true
                    const index=msg.index
                    try{
                        last=undefined
                        const system=systems[index]
                        const names:string[]=system.parameters
                        if(!Array.isArray(msg.values)||msg.values.length!==names.length||!names.every((name,i)=>/^(Signal|Coeffs|LTI|Matrix):/.test(name)?
                            typeof msg.values[i]==='string'&&msg.values[i].length<=16384:Number.isFinite(msg.values[i])))
                            throw Error('Paramètres numériques attendus')
                        const bindings=Object.fromEntries(names.map((name,i)=>[name,msg.values[i]]))
                        const report=await solver.traceFrame(JSON.stringify([{...system,bindings,stepCounts:true,solver:msg.solver==='stiff'?'stiff':msg.solver==='adaptive'?'adaptive':'fixed'},msg.duration,msg.step,msg.input]))
                        // Keep only the solver's own output. A panel cannot post
                        // replacement samples or variable names to the workspace.
                        last={index,report}
                        await panel.webview.postMessage({type:'result',index,frame:report.buffer})
                    }catch(e){
                        await panel.webview.postMessage({type:'result',index,error:(e as Error).message})
                    }finally{busy=false}
                })
                panel.onDidDispose(()=>{receiver.dispose();solver.dispose()})
                showInteractive(panel,title+diagrams(systems))
            } else if (/\.fig$/i.test(uri.path)) {
                const reply=await this.engine.call('chartFile',data)
                const packet=isFigureFrame(reply)?readFigures(reply).packet:packPlots(reply.plots)
                showFigures(panel,packet,basename(uri.path),true)
            } else if (uri.path.toLowerCase().endsWith('.mlx')) {
                const {code} = await this.engine.call('extract',data)
                panel.webview.html = page(title + '<p>Code uniquement · Utilisez « MATLAB: Extraire le code MLX vers un script » pour ouvrir une copie modifiable.</p><pre>' + escape(code) + '</pre>')
            } else {
                const {entries}: {entries:Entry[]} = await this.engine.call('inspect',data)
                showInteractive(panel,title+`<div id="mat-browser">
                    <nav><input type="search" aria-label="Rechercher une variable" id="mat-search" placeholder="Nom, type ou dimensions">
                    <select id="mat-mode" aria-label="Type de données"><option value="">Toutes les variables</option><option value="loaded">Lisibles</option><option value="metadata">Métadonnées seules</option><option value="complex">Complexes</option></select></nav>
                    <p><strong id="mat-total" role="status"></strong> · Aperçu limité à 12 lignes et 10 colonnes.</p>` +
                    entries.map(e => `<article data-mode="${e.loaded?'loaded':'metadata'}${e.complex?' complex':''}"><h2>${escape(e.name)} <small> · ${e.shape.join(' × ')} · ${escape(e.class)}${e.complex?' complexe':''}</small></h2>
                    ${e.loaded ? '<pre>'+escape(e.preview!)+'</pre>' : escape(e.reason || 'Métadonnées uniquement')}</article>`).join('')+'</div>')
            }
        } catch (e) {
            panel.webview.html = page(title + '<p>'+escape((e as Error).message)+'</p>')
        }
    }
}

type SourceReader=(name:string)=>Promise<string|undefined>
type ScopedReader=SourceReader & {
    scoped:(request:string)=>Promise<{key:string,body:string}|undefined>
    wildcard:(packages:string[])=>Promise<string[]>
    locations:Map<string,vscode.Uri>
}
export function projectResolver(uri?: vscode.Uri):SourceReader|ScopedReader{
    const locations=new Map<string,vscode.Uri>()
    const ordinary=async (name:string) => {
        const resolve=()=>{
            const body=lookup(name)
            if(!body&&compiledFile(name))throw Error(name+' · P-code ou MEX natif détecté. Activez une source compatible ou utilisez le relais MATLAB séparé.')
            return body
        }
        if (uri?.scheme !== 'file') return resolve()
        if(!/^[a-zA-Z]\w{0,255}$/.test(name))return resolve()
        const sibling = vscode.Uri.joinPath(uri, '..', name + '.m')
        try {
            const stat = await workspace.fs.stat(sibling)
            if (stat.type !== vscode.FileType.File || stat.size > 1024*1024) return
            locations.set(name,sibling)
            const doc = workspace.textDocuments.find(d => d.uri.toString() === sibling.toString())
            return doc?.getText() ?? Buffer.from(await workspace.fs.readFile(sibling)).toString('utf8')
        } catch {
            const extra=await additionalSource(uri,name)
            if(extra){locations.set(name,extra.target);return extra.text}
            if(workspace.isTrusted&&!uri.authority){
                for(const ext of ['p','mexw64','mexa64','mexmaci64','mexmaca64']){
                    const stat=await fs.lstat(join(dirname(uri.fsPath||uri.path),name+'.'+ext)).catch(()=>undefined)
                    if(stat?.isFile()&&!lookup(name))throw Error(name+'.'+ext+' · source .m ou passerelle C compatible requise. Relais MATLAB disponible séparément.')
                }
            }
            return resolve()
        }
    }
    if(!uri||uri.scheme!=='file'||uri.authority||!workspace.isTrusted||!workspace.getWorkspaceFolder?.(uri))return ordinary
    const scoped=async(request:string)=>{
        const split=request.lastIndexOf(':')
        const name=request.slice(split+1)
        if(!projectIdentifier.test(name))return
        const owner=split===-1?uri:locations.get(request.slice(0,split))
        const found=owner&&await specialSource(owner,name)
        if(found){
            const key=name.includes('.')?name:split===-1?':'+name:request
            locations.set(key,found.target)
            return {key,body:found.text}
        }
        const cls=name.includes('.')&&await classSource(uri,name,locations)
        if(cls){
            locations.set(cls.key,cls.target)
            return {key:cls.key,body:cls.text}
        }
        if(!name.includes('.')){
            const body=await ordinary(name)
            if(body)return {key:name,body}
        }
    }
    return Object.assign(async(name:string)=>(await scoped(name))?.body,
        {scoped,locations,wildcard:(packages:string[])=>wildcardNames(uri,packages,async(dir,name)=>!!await classFolder(dir,name))})
}
