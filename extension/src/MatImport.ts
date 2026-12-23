import {inspectLargeMat,readSparse,type LargeEntry} from './LargeMat'
import {fitsSelection,MatSelection,maxCols,maxRows,maxCells} from './MatSelection'
import {exportSparse,writeSparse} from './MatSparseWriter'
import {sparseStats} from './MatSparseStats'
import {denseProduct,maxVectorChars,parseColumns,productPreview,sparseBlock} from './MatSparseProduct'

const identifier=/^[A-Za-z]\w{0,62}$/
const reserved=new Set(('break case catch classdef continue else elseif end for function global if otherwise '+
    'parfor persistent return spmd switch try while true false clear clearvars assert exist').split(' '))

function productControls(entry:LargeEntry,fr:boolean){
    const [rows,cols]=entry.shape
    if(cols>65535)return ''
    const loc=(a:string,b:string)=>fr?a:b
    const button=(mode:string,label:string)=>'<button type="submit" data-import="'+mode+'" formnovalidate>'+label+'</button> '
    const example=cols<=8?'['+Array.from({length:cols},(_,i)=>i===0?'1+i':i+1).join('; ')+']':'ones'
    return '<details><summary>'+loc('Multiplier par un vecteur','Multiply by a vector')+'</summary>'+
        '<p>'+entry.name+' × x · '+loc('Longueur de x ','Length of x ')+cols+loc('. Exemple ','. Example ')+
        '<code>'+example+'</code>. '+(cols?loc('Utilisez ones ou des nombres séparés par des espaces. Séparez jusqu’à 16 colonnes par |.',
            'Use ones or space-separated numbers. Separate up to 16 columns with |.'):'')+'</p>'+
        '<label>x <input type="text" name="vector" maxlength="'+maxVectorChars+'" value="'+(cols?'ones':'[]')+'"></label> '+
        button('multiply',loc('Aperçu du produit creux','Preview sparse product'))+
        '<label>'+loc('Nom du résultat','Result name')+' <input type="text" name="productDest" maxlength="63" value="'+
        entry.name.slice(0,61)+'_x"></label> '+
        button('multiplySave',loc('Exporter le produit creux (.mat v7.3)','Export sparse product (.mat v7.3)'))+
        (fitsSelection(rows,1)?button('multiplyInsert',loc('Importer le résultat dense','Import dense result')):'')+'</details>'
}

export function matImportControls(entry:LargeEntry,fr:boolean){
    if(!identifier.test(entry.name))return ''
    if(entry.kind==='struct')return '<small>'+(fr?'Champs de structure en lecture seule.':'Read-only structure fields.')+'</small>'
    if(entry.kind==='char')return '<small>'+(fr?'Unités UTF-16 en lecture seule.':'Read-only UTF-16 code units.')+'</small>'
    if(entry.kind==='cell')return '<small>'+(fr
        ?'Type et dimensions par cellule. Aperçu uniquement. ∅ référence nulle, ? format inconnu, … limite atteinte.'
        :'Type and size per cell. Preview only. ∅ null reference, ? unknown format, … limit reached.')+'</small>'
    const [rows,cols]=entry.shape
    const target=entry.name.slice(0,57)+'_slice'
    const field=(name:string,max:number,value:number,title:string)=>
        '<label>'+title+' <input type="number" name="'+name+'" value="'+value+'" min="1" max="'+max+'" step="1"></label> '
    const sparse=entry.kind.startsWith('sparse ')?'<button type="submit" data-import="stats" formnovalidate>'+
        (fr?'Calculer sur la matrice creuse':'Compute sparse statistics')+'</button> '+
        '<button type="submit" data-import="sparse" formnovalidate>'+
        (fr?'Exporter la variable creuse (.mat v7.3)':'Export sparse variable (.mat v7.3)')+'</button> '+productControls(entry,fr):''
    if(!rows||!cols)return sparse
    return sparse+(sparse?'<small>'+(fr?'La plage importée devient dense.':'Imported ranges become dense.')+'</small>':'')+
        '<details><summary>'+(fr?'Importer en double précision':'Import as double')+'</summary>'+
        '<p>'+(fr?'Depuis la ligne et la colonne indiquées ci-dessus. Maximum ':'Start at the row and column above. Limit ')+
        maxCells+(fr?' cellules. Le nom doit être libre.':' cells. Choose an unused name.')+'</p>'+
        field('rows',Math.min(maxRows,rows),Math.min(8,rows),fr?'Lignes':'Rows')+
        field('cols',Math.min(maxCols,cols),Math.min(6,cols),fr?'Colonnes':'Columns')+
        '<label>'+(fr?'Destination':'Target')+' <input type="text" name="dest" maxlength="63" value="'+target+'"></label> '+
        '<button type="submit" data-import="range">'+(fr?'Importer la plage':'Import range')+'</button> '+
        (fitsSelection(rows,cols)?'<button type="submit" data-import="all" formnovalidate>'+
            (fr?'Importer toute la variable':'Import entire variable')+'</button>':'')+'</details>'
}

type Request={mode:unknown,dest:unknown,vector?:unknown,productDest?:unknown,row:number,col:number,rows:number,cols:number}
type Insert=(name:string,rows:number,cols:number,real:Float64Array,imag?:Float64Array)=>Promise<void>

// Neither the file path nor the source variable name comes from the webview.
export async function handleMatImport(path:string,source:string|undefined,entry:LargeEntry,msg:Request,fr:boolean,
    stopped:()=>boolean,insert:Insert,chooseFile?:()=>Promise<string|undefined>){
    const loc=(a:string,b:string)=>fr?a:b
    const cancelled=loc('Import annulé. Ouvrez un dossier de confiance.','Import cancelled. Open a trusted folder.')
    const changed=loc('Fichier modifié. Rechargez la vue.','File changed. Reload this view.')
    if(stopped())return cancelled
    if(entry.kind==='struct')return loc('Structure en lecture seule.','Read-only structure.')
    if(entry.kind==='cell')return loc('Cellules en lecture seule.','Read-only cells.')
    if(entry.kind==='char')return loc('Caractères en lecture seule.','Read-only characters.')
    const {mode,dest}=msg
    if(mode==='multiply'||mode==='multiplySave'||mode==='multiplyInsert'){
        if(!source||!entry.kind.startsWith('sparse ')||!identifier.test(entry.name))return changed
        const [rows,cols]=entry.shape
        const name=mode==='multiply'?'y':msg.productDest
        if(typeof name!=='string'||!identifier.test(name)||reserved.has(name))
            return loc('Choisissez un nom de variable MATLAB valide.','Choose a valid MATLAB variable name.')
        if(mode==='multiplyInsert'&&!fitsSelection(rows,1))
            return loc('Import dense limité à 1–8 192 lignes. Exportez le produit creux.',
                'Dense import requires 1–8,192 rows. Export the sparse product.')
        try{
            const vector=parseColumns(msg.vector,cols)
            if(mode==='multiplyInsert'&&!fitsSelection(rows,vector.length))throw Error('MAT_LIMIT')
            const target=mode==='multiplySave'?await chooseFile?.():undefined
            if(mode==='multiplySave'&&!target)return loc('Export annulé.','Export cancelled.')
            if(stopped())return cancelled
            const item=await readSparse(path,source,entry,stopped)
            const result=sparseBlock(item,vector,name)
            const preview=productPreview(result)
            if(target){
                await writeSparse(result,target,stopped)
                return loc('Produit creux exporté · ','Sparse product exported · ')+name+' · '+preview
            }
            if(mode==='multiplyInsert'){
                const {real,imag}=denseProduct(result)
                await insert(name,rows,vector.length,real,imag)
                return loc('Résultat dense importé · ','Dense result imported · ')+name+' · '+preview
            }
            return preview
        }catch(error){
            const message=(error as Error).message
            if(stopped()||message==='Cancelled')return cancelled
            if(message==='MAT_CHANGED')return changed
            if(message==='MAT_LIMIT')return loc('Trop de données. Réduisez le nombre de colonnes ou de coefficients.',
                'Too much data. Reduce the number of columns or stored coefficients.')
            if(message==='MAT_VECTOR')return loc('Vecteur invalide. Saisissez '+cols+' valeurs finies.',
                'Invalid vector. Enter '+cols+' finite values.')
            if(message==='MAT_NONFINITE')return loc('Coefficient ou résultat non fini.','Non-finite coefficient or result.')
            if(message.includes('MFV_NAME_EXISTS'))return loc('Ce nom existe déjà. Choisissez un autre nom.','Name already in use. Choose another name.')
            if((error as NodeJS.ErrnoException).code==='EEXIST')return loc('Choisissez un nouveau fichier.','Choose a new file.')
            return loc('Produit impossible. Vérifiez le format .mat, les droits et les limites de lecture.',
                'Product failed. Check the .mat extension, permissions and read limits.')
        }
    }
    if(mode==='stats'){
        if(!source||!entry.kind.startsWith('sparse ')||!identifier.test(entry.name))return changed
        try{
            const item=await readSparse(path,source,entry,stopped)
            const stats=sparseStats(item.csc)
            const sum=String(stats.real)+(item.complex?(stats.imag<0?'':'+')+stats.imag+'i':'')
            return 'nnz = '+stats.nnz+loc(' · Somme = ',' · Sum = ')+sum+
                ' · Frobenius = '+stats.fro+loc(' · Norme 1 = ',' · 1-norm = ')+stats.norm1
        }catch(error){
            if((error as Error).message==='MAT_CHANGED')return changed
            if(stopped())return loc('Calcul annulé.','Calculation cancelled.')
            return loc('Calcul impossible. Vérifiez le format et les limites de lecture.',
                'Cannot compute statistics. Check format and read limits.')
        }
    }
    if(mode==='sparse'){
        if(!chooseFile||!source||!entry.kind.startsWith('sparse ')||!identifier.test(entry.name))return changed
        try{
            const target=await chooseFile()
            if(!target||stopped())return loc('Export annulé.','Export cancelled.')
            const size=await exportSparse(path,source,entry,target,stopped)
            return loc('Variable creuse exportée · ','Sparse variable exported · ')+entry.name+' · '+size+loc(' octets',' bytes')
        }catch(error){
            if((error as NodeJS.ErrnoException).code==='EEXIST')return loc('Choisissez un nouveau fichier.','Choose a new file.')
            if((error as Error).message==='MAT_CHANGED')return changed
            return loc('Export impossible. Vérifiez le format .mat, les droits et les limites de lecture.',
                'Export failed. Check the .mat extension, permissions and read limits.')
        }
    }
    if(typeof dest!=='string'||!identifier.test(dest)||reserved.has(dest))
        return loc('Choisissez un nom de variable MATLAB valide.','Choose a valid MATLAB variable name.')
    if(!source||!entry.preview||!identifier.test(entry.name)||entry.shape.length!==2||
        (mode!=='all'&&mode!=='range'))return changed
    const [height,width]=entry.shape
    const {row,col,rows,cols}=mode==='all'?{row:0,col:0,rows:height,cols:width}:msg
    if(!Number.isSafeInteger(row)||!Number.isSafeInteger(col)||row<0||col<0||!fitsSelection(rows,cols)||
        rows>height-row||cols>width-col)return loc(
        'Plage hors limites. Maximum 8 192 lignes, 512 colonnes et 65 536 cellules.',
        'Range out of bounds. Maximum 8,192 rows, 512 columns and 65,536 cells.')
    try{
        const selection=new MatSelection(rows,cols,entry.complex)
        const result=await inspectLargeMat(path,stopped,{name:entry.name,row,col,selection})
        const item=result.entries[0]
        if(stopped())return cancelled
        if(result.source!==source||result.entries.length!==1||item.kind!==entry.kind||item.complex!==entry.complex||
            item.shape.join()!==entry.shape.join())return changed
        if(!selection.complete)throw Error('MAT_RANGE')
        await insert(dest,rows,cols,selection.real,selection.imag)
        return loc('Import réussi · ','Imported · ')+dest+' · '+rows+' × '+cols+' · '+result.readBytes+loc(' octets lus',' bytes read')
    }catch(error){
        const message=(error as Error).message
        if(stopped()||message==='Cancelled')return cancelled
        if(message.includes('MFV_NAME_EXISTS'))return loc('Ce nom existe déjà. Choisissez un autre nom.','Name already in use. Choose another name.')
        if(message==='MAT_CHANGED')return changed
        if(message==='MAT_PRECISION')return loc('Entier hors de la plage exacte en double précision.','Integer outside the safe double precision range.')
        if(message==='MAT_PREFIX')return loc('Seul le début de la variable comprimée est disponible.','Only a prefix of the compressed variable is available.')
        return loc('Import impossible. Vérifiez le format et les limites de lecture.','Cannot import. Check format and read limits.')
    }
}
