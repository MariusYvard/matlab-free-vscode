import {window} from 'vscode'
import {writeFile} from 'node:fs/promises'

// The webview never gets to supply a filesystem path. A cancelled dialog
// and an existing destination both leave disk contents unchanged.
export async function saveMeasurements(content:unknown){
    try{
        if(typeof content!=='string'||!content.startsWith('"')||content.length>32*1024*1024)
            throw Error('Sélectionnez une plage plus petite.')
        const file=await window.showSaveDialog({title:'Nouvelle table de mesures',filters:{'Mesures':['csv']}})
        if(!file)return
        if(file.scheme!=='file'||file.authority||!file.path.toLowerCase().endsWith('.csv'))
            throw Error('Choisissez un nouveau fichier local .csv.')
        await writeFile(file.fsPath,'\ufeff'+content,{flag:'wx'})
        void window.showInformationMessage('Table de mesures enregistrée.')
    }catch(error){
        void window.showErrorMessage('Export CSV impossible · '+((error as NodeJS.ErrnoException).code==='EEXIST'?
            'Ce fichier existe déjà. Choisissez un autre nom.':(error as Error).message))
    }
}
