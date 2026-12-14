import * as vscode from 'vscode'
import { LanguageClient } from 'vscode-languageclient/node'
import { OctaveSession } from './OctaveSession'
import { RustTools } from './RustTools'
import { VariableExplorerPanel } from './VariableExplorerPanel'

const { workspace, window, commands } = vscode
let client: LanguageClient | undefined

function currentSection(editor: vscode.TextEditor) {
    const lines = editor.document.getText().split(/\r?\n/)
    const marker = /^\s*%%/
    let start = editor.selection.active.line
    let end = start + 1
    while (start > 0 && !marker.test(lines[start])) start--
    while (end < lines.length && !marker.test(lines[end])) end++
    return lines.slice(start,end).join('\n')
}

export async function activate(context: vscode.ExtensionContext) {
    const rust = new RustTools()
    context.subscriptions.push(rust, window.registerCustomEditorProvider('matlab-free.files',rust))
    const config = workspace.getConfiguration('matlab-free').get<string>('engine','auto')
    let octave: OctaveSession | undefined
    let useRust = config === 'rust' || (config === 'auto' && !OctaveSession.available())
    const status = window.createStatusBarItem(vscode.StatusBarAlignment.Right, 30)
    context.subscriptions.push(status)
    status.command = 'matlab-free.showOutput'
    const updateStatus = () => {
        status.text = useRust ? '$(symbol-operator) MATLAB · Rust' : '$(terminal) MATLAB · Octave'
        if (['matlab','octave'].includes(window.activeTextEditor?.document.languageId || '')) status.show()
        else status.hide()
    }
    context.subscriptions.push(window.onDidChangeActiveTextEditor(updateStatus))

    async function startOctave() {
        const session = new OctaveSession(context)
        if (!await session.start()) {
            session.dispose()
            if (config === 'auto') useRust = true
            updateStatus()
            return
        }
        octave = session
        context.subscriptions.push(session)
        client = new LanguageClient('matlab-free','MATLAB / Octave',
            async () => ({ writer:session.lspIn, reader:session.lspOut }),
            {documentSelector:['matlab','octave'].map(language => ({scheme:'file',language})),
             outputChannelName:'matlab-free LSP'})
        void client.start().catch(e => session.outputChannel.appendLine(String(e)))
    }

    function register(name: string, handler: (uri?: vscode.Uri) => unknown) {
        context.subscriptions.push(commands.registerCommand('matlab-free.'+name, async uri => {
            try { return await handler(uri instanceof vscode.Uri ? uri : undefined) }
            catch (e) { void window.showErrorMessage('MATLAB Free · '+(e as Error).message) }
        }))
    }

    for (const name of ['runFile','runSelection','runSection','runRust']) {
        register(name, async () => {
            const editor = window.activeTextEditor
            if (!editor || !['matlab','octave'].includes(editor.document.languageId)) return
            const doc = editor.document
            const code = name === 'runSection' ? currentSection(editor) :
                name === 'runSelection' ? (editor.selection.isEmpty ?
                    doc.lineAt(editor.selection.active.line).text : doc.getText(editor.selection)) : doc.getText()
            if (!code.trim()) return
            if (useRust || name === 'runRust') return rust.run(code, doc.uri)
            if (!octave) throw Error('Octave indisponible. Utilisez la commande Exécuter le fichier en Rust.')
            if (name === 'runFile' && doc.uri.scheme === 'file' && !doc.isDirty) {
                const file = doc.uri.fsPath.replace(/\\/g,'/').replace(/'/g,"''")
                octave.sendCommand(`run('${file}')`)
            } else octave.sendCommand(code)
        })
    }

    register('openMat', uri => rust.load(uri))
    register('saveMat', () => rust.save())
    register('extractMlx', uri => rust.extract(uri))
    register('rustVariables', () => rust.showVariables())
    register('showVariableExplorer', () => useRust ? rust.showVariables() : VariableExplorerPanel.show())
    register('showOutput', () => (useRust ? rust.output : octave?.outputChannel)?.show())
    register('clearWorkspace', () => useRust ? rust.run('clear') : octave?.sendCommand('clear all;'))
    register('restart', async () => {
        if (useRust) return rust.run('clear')
        await client?.stop()
        client = undefined
        octave?.dispose()
        octave = undefined
        await startOctave()
    })

    updateStatus()
    if (!useRust) await startOctave()
}

export function deactivate() {
    return client?.stop()
}
