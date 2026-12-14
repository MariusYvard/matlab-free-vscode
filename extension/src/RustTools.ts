import * as vscode from 'vscode'
import { basename } from 'path'
import { RustSession } from './RustSession'
import { VariableExplorerPanel, WorkspaceVar } from './VariableExplorerPanel'

const { window, workspace } = vscode
const escape = (s: string) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;')
const page = (body: string) => `<!DOCTYPE html><html lang="fr"><head>
<meta charset="UTF-8"><meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'unsafe-inline'">
<style>
body{max-width:980px;margin:2em auto;padding:0 2em;color:var(--vscode-foreground)}
h1{font-size:1.55em} h2{font-size:1.1em} article{border-top:1px solid var(--vscode-panel-border);padding:.8em 0}
pre{overflow:auto;line-height:1.65;background:var(--vscode-textCodeBlock-background);padding:1em}
small{font-weight:normal;color:var(--vscode-descriptionForeground)}
svg{width:100%;font-size:12px;fill:currentColor} polyline{stroke:var(--vscode-charts-blue);fill:none;stroke-width:2}
</style></head><body>${body}</body></html>`

function plot({x,y}: { x: number[], y: number[] }) {
    const xmin = Math.min(...x), xmax = Math.max(...x)
    const ymin = Math.min(...y), ymax = Math.max(...y)
    const scale = (v: number, a: number, b: number) => a === b ? 0.5 : (v-a)/(b-a)
    const points = x.map((v,i) =>
        `${(80 + 680*scale(v,xmin,xmax)).toFixed(2)},${(330 - 300*scale(y[i],ymin,ymax)).toFixed(2)}`
    ).join(' ')
    const ticks = Array.from({length:5}, (_,i) => `
        <path stroke="currentColor" opacity=".16" d="M80 ${330-75*i}h680 M${80+i*170} 30v300"/>
        <text x="70" y="${334-75*i}" text-anchor="end">${+(ymin+(ymax-ymin)*i/4).toPrecision(4)}</text>
        <text x="${80+i*170}" y="352" text-anchor="middle">${+(xmin+(xmax-xmin)*i/4).toPrecision(4)}</text>`).join('')
    return `<svg role="img" aria-label="Courbe de ${x.length} points" viewBox="0 0 810 380">${ticks}<polyline points="${points}"/></svg>`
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

async function file(uri: vscode.Uri) {
    if ((await workspace.fs.stat(uri)).size > 32*1024*1024) throw Error('Limite de 32 Mio dépassée.')
    return workspace.fs.readFile(uri)
}

export class RustTools implements vscode.CustomReadonlyEditorProvider {
    readonly output = window.createOutputChannel('MATLAB · Rust')
    private engine = new RustSession()
    private vars: WorkspaceVar[] = []
    private figure?: vscode.WebviewPanel

    restart() {
        this.engine.dispose()
        this.engine = new RustSession()
        this.vars = []
        VariableExplorerPanel.update(this.vars)
        this.figure?.dispose()
        this.output.clear()
    }

    dispose() {
        this.engine.dispose()
        this.output.dispose()
        this.figure?.dispose()
    }

    async run(source: string, uri?: vscode.Uri) {
        this.output.show(true)
        try {
            const report = await this.engine.project(source, async name => {
                if (uri?.scheme !== 'file') return
                const sibling = vscode.Uri.joinPath(uri, '..', name + '.m')
                try {
                    const stat = await workspace.fs.stat(sibling)
                    if (stat.type !== vscode.FileType.File || stat.size > 1024*1024) return
                    const doc = workspace.textDocuments.find(d => d.uri.toString() === sibling.toString())
                    return doc?.getText() ?? Buffer.from(await workspace.fs.readFile(sibling)).toString('utf8')
                } catch { return undefined }
            })
            this.vars = report.vars
            VariableExplorerPanel.update(this.vars)
            this.output.append(report.text || `Rust · ${this.vars.length} variable(s)\n`)
            if (report.plots.length) {
                if (!this.figure) {
                    this.figure = window.createWebviewPanel('mfvRustPlot', 'Figures · Rust',
                        {viewColumn: vscode.ViewColumn.Beside, preserveFocus:true}, {localResourceRoots:[]})
                    this.figure.onDidDispose(() => { this.figure = undefined })
                }
                this.figure.webview.html = page(report.plots.map((p: any, i: number) =>
                    `<h2>Figure ${i+1} <small> · ${p.x.length} points</small></h2>${plot(p)}`).join(''))
                this.figure.reveal(undefined, true)
            }
            return report
        } catch (e) {
            this.output.appendLine((e as Error).message)
            throw e
        }
    }

    showVariables() {
        VariableExplorerPanel.show()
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
        const uri = doc.uri
        const title = `<h1>${escape(basename(uri.path))}</h1>`
        panel.webview.options = {enableScripts:false,localResourceRoots:[]}
        try {
            const data = await file(uri)
            if (uri.path.toLowerCase().endsWith('.mlx')) {
                const {code} = await this.engine.call('extract',data)
                panel.webview.html = page(title + '<p>Code uniquement · Utilisez « MATLAB: Extraire le code MLX vers un script » pour ouvrir une copie modifiable.</p><pre>' + escape(code) + '</pre>')
            } else {
                const {entries}: {entries:Entry[]} = await this.engine.call('inspect',data)
                panel.webview.html = page(title + `<p>${entries.length} variable(s) · Aperçu limité à 12 lignes et 10 colonnes. Utilisez « MATLAB: Importer un fichier MAT dans Rust » pour calculer.</p>` +
                    entries.map(e => `<article><h2>${escape(e.name)} <small> · ${e.shape.join(' × ')} · ${escape(e.class)}${e.complex?' complexe':''}</small></h2>
                    ${e.loaded ? '<pre>'+escape(e.preview!)+'</pre>' : escape(e.reason || 'Métadonnées uniquement')}</article>`).join(''))
            }
        } catch (e) {
            panel.webview.html = page(title + '<p>'+escape((e as Error).message)+'</p>')
        }
    }
}
