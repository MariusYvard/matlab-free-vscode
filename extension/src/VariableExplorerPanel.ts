import {matrixWindow,cellIndex,editableMatrix,parseCellNumber,pageRows,pageCols,type MatrixData} from './MatrixWindow'
import {randomBytes} from 'node:crypto'
import * as vscode from 'vscode'

export interface WorkspaceVar {
    name:  string
    class: string
    size:  string
    bytes: number
}
type Change={row:number,col:number,value:number}
type Edit=(name:string,expected:MatrixData,row:number,col:number,value:number,active:()=>boolean)=>Promise<MatrixData>
type Cache={name:string,value:MatrixData,history:Change[],id:number,row:number,col:number}

export class VariableExplorerPanel {
    private static instance: VariableExplorerPanel | null = null
    private readonly panel: vscode.WebviewPanel
    private vars: WorkspaceVar[] = []

    private fetch?: (name:string)=>Promise<MatrixData>
    private revision=0
    private cache?:Cache
    private edit?:Edit
    private pending=false
    private sequence=0
    private ready=false
    private refresh?:ReturnType<typeof setTimeout>
    private schedule(){
        if(!this.ready){this.render();return}
        if(this.refresh)return
        this.refresh=setTimeout(()=>{
            this.refresh=undefined
            if(VariableExplorerPanel.instance===this)
                void this.panel.webview.postMessage({type:'update',vars:this.vars,revision:this.revision})
        },24)
    }
    private async change(msg:any){
        const cache=this.cache
        if(!cache||!this.edit||this.pending||msg.revision!==this.revision||
            msg.name!==cache.name||msg.id!==cache.id||!editableMatrix(cache.value))return
        const {id,name}=cache,revision=this.revision
        const active=()=>this.revision===revision&&this.cache===cache&&vscode.workspace?.isTrusted===true
        const undo=msg.type==='undoCell'
        const change=undo?cache.history[cache.history.length-1]:
            {row:msg.row,col:msg.col,value:parseCellNumber(msg.text)}
        this.pending=true
        try{
            if(!change||change.value===undefined||!active())throw Error('Invalid edit')
            const {row,col,value}=change
            const index=cellIndex(cache.value,row,col)
            if(!undo&&(row<cache.row||row>=cache.row+pageRows||col<cache.col||col>=cache.col+pageCols))
                throw Error('Outside the current page')
            const previous=cache.value.real[index]
            const next=await this.edit(name,cache.value,row,col,value,active)
            if(!active())return
            if(undo)cache.history.pop()
            else{
                cache.history.push({row,col,value:previous})
                if(cache.history.length>20)cache.history.shift()
            }
            cache.value=next
            cache.row=Math.floor(row/pageRows)*pageRows
            cache.col=Math.floor(col/pageCols)*pageCols
            const view=matrixWindow(next,cache.row,cache.col)
            await this.panel.webview.postMessage({type:'matrixPage',name,id,revision,nextRevision:++this.revision,
                ...view,editable:true,canUndo:!!cache.history.length,changed:{row,col,undo}})
        }catch{
            if(this.revision!==revision)return
            this.cache=undefined
            await this.panel.webview.postMessage({type:'editRejected',name,id,revision})
        }finally{this.pending=false}
    }
    private async preview(msg:any){
        if(msg?.type==='editCell'||msg?.type==='undoCell')return this.change(msg)
        if(msg?.type!=='matrix'||!this.fetch||msg.revision!==this.revision||this.pending||
            !Number.isSafeInteger(msg.id)||msg.id<1)return
        const item=this.vars.find(v=>v.name===msg.name)
        if(!item||item.class!=='double'||!(item.bytes>0&&item.bytes<=8*1024*1024))return
        const reply={revision:this.revision,id:msg.id,name:item.name}
        const seq=++this.sequence
        try{
            const m=this.cache?.name===item.name?this.cache.value:await this.fetch(item.name)
            if(this.revision!==reply.revision||seq!==this.sequence)return
            const view=matrixWindow(m,msg.row,msg.col)
            const history=this.cache?.name===item.name?this.cache.history:[]
            this.cache={name:item.name,value:m,row:msg.row,col:msg.col,id:msg.id,history}
            const editable=!!this.edit&&vscode.workspace?.isTrusted===true&&editableMatrix(m)
            await this.panel.webview.postMessage({...reply,type:'matrixPage',...view,editable,canUndo:!!history.length})
        }catch{
            if(this.revision===reply.revision)void this.panel.webview.postMessage({...reply,type:'unavailable'})
        }
    }
    private constructor(panel: vscode.WebviewPanel) {
        this.panel = panel
        panel.webview.onDidReceiveMessage?.(m=>{
            if(m?.type==='ready'){
                if(m.revision===this.revision)this.ready=true
                return
            }
            return this.preview(m)
        })
        this.panel.onDidDispose(() => {
            clearTimeout(this.refresh)
            this.revision++
            this.cache=undefined
            VariableExplorerPanel.instance = null
        })
        this.render()
    }

    static show(fetch?:(name:string)=>Promise<MatrixData>,edit?:Edit): VariableExplorerPanel {
        if (VariableExplorerPanel.instance) {
            if(fetch){
                VariableExplorerPanel.instance.fetch=fetch
                VariableExplorerPanel.instance.edit=edit
            }
            VariableExplorerPanel.instance.panel.reveal(vscode.ViewColumn.Two, true)
            return VariableExplorerPanel.instance
        }
        const panel = vscode.window.createWebviewPanel(
            'mfvVariableExplorer',
            vscode.env?.language?.startsWith('fr') ? 'Variables MATLAB' : 'MATLAB Variables',
            { viewColumn: vscode.ViewColumn.Two, preserveFocus: true },
            {
                enableScripts:           true,
                retainContextWhenHidden: true,
                localResourceRoots:      [],
            }
        )
        VariableExplorerPanel.instance = new VariableExplorerPanel(panel)
        VariableExplorerPanel.instance.fetch=fetch
        VariableExplorerPanel.instance.edit=edit
        return VariableExplorerPanel.instance
    }

    /** Met à jour la liste des variables et rafraîchit l'affichage. */
    static update(vars: WorkspaceVar[]): void {
        if (!VariableExplorerPanel.instance) return
        VariableExplorerPanel.instance.vars = vars
        VariableExplorerPanel.instance.cache=undefined
        VariableExplorerPanel.instance.revision++
        // Revoke edit rights immediately. Coalesce only painting, not revisions.
        VariableExplorerPanel.instance.schedule()
    }

    /** Pousse une mise à jour sans reconstruire le HTML complet (postMessage). */
    static push(vars: WorkspaceVar[]): void {
        if (!VariableExplorerPanel.instance) {
            // Crée le panneau si pas encore ouvert
            VariableExplorerPanel.show()
        }
        VariableExplorerPanel.instance!.vars = vars
        const view=VariableExplorerPanel.instance!
        view.cache=undefined
        clearTimeout(view.refresh)
        view.refresh=undefined
        view.panel.webview.postMessage({ type:'update', vars, revision:++view.revision })
    }

    private render(): void {
        this.panel.webview.html = this.buildHtml()
    }

    private buildHtml(): string {
        const nonce=randomBytes(16).toString('base64')
        const fr=vscode.env?.language?.startsWith('fr')??true
        const rowsJson = JSON.stringify(this.vars).replace(/</g, '\\u003c')
        return /* html */`<!DOCTYPE html>
<html lang="${fr?'fr':'en'}">
<head>
<meta charset="UTF-8">
<meta http-equiv="Content-Security-Policy"
      content="default-src 'none'; script-src 'nonce-${nonce}'; style-src 'unsafe-inline';">
<style>
  * { margin: 0; padding: 0; box-sizing: border-box; }
  body {
    font-family: var(--vscode-font-family, 'Segoe UI', monospace);
    font-size: 12px;
    background: var(--vscode-editor-background, #1e1e1e);
    color: var(--vscode-editor-foreground, #d4d4d4);
  }
  #toolbar {
    position: sticky; top: 0;
    background: var(--vscode-sideBar-background, #252526);
    border-bottom: 1px solid var(--vscode-widget-border, #444);
    padding: 6px 10px;
    display: flex; align-items: center; gap: 8px;
  }
  #search {
    flex: 1;
    background: var(--vscode-input-background, #3c3c3c);
    border: 1px solid var(--vscode-input-border, #555);
    color: var(--vscode-input-foreground, #ccc);
    padding: 3px 7px; border-radius: 3px; font-size: 12px;
  }
  #count {
    color: var(--vscode-descriptionForeground, #888);
    font-size: 11px; white-space: nowrap;
  }
  table {
    width: 100%; border-collapse: collapse;
  }
  thead th {
    position: sticky; top: 37px;
    background: var(--vscode-sideBar-background, #252526);
    border-bottom: 1px solid var(--vscode-widget-border, #444);
    padding: 5px 8px; text-align: left;
    font-weight: 600; font-size: 11px; text-transform: uppercase;
    color: var(--vscode-descriptionForeground, #888);
    cursor: pointer; user-select: none;
  }
  thead th:hover { color: var(--vscode-editor-foreground, #ccc); }
  thead th.sort-asc::after  { content: ' ▲'; }
  thead th.sort-desc::after { content: ' ▼'; }
  tbody tr:hover {
    background: var(--vscode-list-hoverBackground, #2a2d2e);
  }
  tbody tr.alt {
    background: var(--vscode-list-inactiveSelectionBackground, #1e1e1e);
  }
  td {
    padding: 4px 8px;
    border-bottom: 1px solid var(--vscode-widget-border, #2d2d2d);
    font-family: var(--vscode-editor-font-family, 'Consolas', monospace);
    white-space: nowrap; overflow: hidden; text-overflow: ellipsis; max-width: 200px;
  }
  td.name  { color: var(--vscode-symbolIcon-variableForeground, #9cdcfe); font-weight: 600; }
  td.class { color: var(--vscode-symbolIcon-classForeground,    #4ec9b0); }
  td.size  { color: var(--vscode-descriptionForeground, #888); }
  td.bytes { color: var(--vscode-descriptionForeground, #888); text-align: right; }
  #empty {
    padding: 30px; text-align: center;
    color: var(--vscode-descriptionForeground, #555);
  }
button{cursor:pointer;color:var(--vscode-button-secondaryForeground);background:var(--vscode-button-secondaryBackground);border:0;border-radius:3px;padding:4px 8px}
button:focus-visible,input:focus-visible{outline:2px solid var(--vscode-focusBorder)}
button:disabled{opacity:.55;cursor:default}
#matrix{padding:10px;border-top:1px solid var(--vscode-panel-border);position:sticky;bottom:0;background:var(--vscode-editor-background);overflow:auto;max-height:58vh}
#matrix th{position:static} #matrix td{text-align:right;font-family:var(--vscode-editor-font-family);white-space:nowrap;user-select:text}
#matrix nav{display:flex;flex-wrap:wrap;gap:4px;align-items:center;margin-bottom:8px} #matrix strong{margin-right:auto}
#matrix td button{font:inherit;text-align:right;min-width:100%;padding:3px 4px;color:inherit;background:transparent}
#matrix td button:hover,#matrix td button:focus-visible{background:var(--vscode-list-hoverBackground,#343434)}
#editor{display:flex;flex-wrap:wrap;align-items:center;gap:6px;margin-bottom:8px}
#editor input{font:inherit;max-width:100%;padding:4px;background:var(--vscode-input-background,#333);color:var(--vscode-input-foreground,#eee);border:1px solid var(--vscode-input-border,#777)}
#editor button[type=submit]{background:var(--vscode-button-background,#007acc);color:var(--vscode-button-foreground,white)}
#edit-status{display:block;color:var(--vscode-descriptionForeground,#aaa);margin-bottom:5px}
td.name button{font:inherit;background:transparent;color:inherit;text-decoration:underline;padding:2px}
</style>
</head>
<body>
<div id="toolbar">
  <input id="search" type="search" aria-label="${fr?'Filtrer les variables':'Filter variables'}" placeholder="${fr?'Filtrer…':'Filter…'}">
  <span id="count">0 variables</span>
</div>
<table id="tbl">
  <thead>
    <tr>
      <th class="sort-asc" aria-sort="ascending"><button data-key="name">${fr?'Nom':'Name'}</button></th>
      <th><button data-key="class">Type</button></th>
      <th><button data-key="size">${fr?'Taille':'Size'}</button></th>
      <th><button data-key="bytes">${fr?'Octets':'Bytes'}</button></th>
    </tr>
  </thead>
  <tbody id="body"></tbody>
</table>
<div id="empty" style="display:none">${fr?'Aucune variable à afficher.':'No variables to display.'}</div>

<section id="matrix" hidden aria-live="polite"></section>
<script nonce="${nonce}">
const api=acquireVsCodeApi(),fr=${fr}
let revision=${this.revision},request=0

let allVars = ${rowsJson}
let sortKey = 'name'
let sortDir = 1   // 1 = asc, -1 = desc

function fmtBytes(n) {
  if (n < 1024)       return n + ' B'
  if (n < 1048576)    return (n/1024).toFixed(1) + ' KB'
  return (n/1048576).toFixed(1) + ' MB'
}

function escapeCell(value) {
  const cell = document.createElement('span')
  cell.textContent = String(value)
  return cell.innerHTML
}

function render(vars) {
  const q    = document.getElementById('search').value.toLowerCase()
  const rows = vars
    .filter(v => v.name.toLowerCase().includes(q) ||
                 v.class.toLowerCase().includes(q))
    .sort((a,b) => {
      const va = String(a[sortKey]), vb = String(b[sortKey])
      return sortDir * va.localeCompare(vb, undefined, {numeric:true})
    })

  const body = document.getElementById('body')
  if (rows.length === 0) {
    body.innerHTML = ''
    document.getElementById('empty').style.display = 'block'
  } else {
    document.getElementById('empty').style.display = 'none'
    body.innerHTML = rows.map((v,i) => \`
      <tr class="\${i%2===0?'alt':''}">
        <td class="name">\${escapeCell(v.name)}</td>
        <td class="class">\${escapeCell(v.class)}</td>
        <td class="size">\${escapeCell(v.size)}</td>
        <td class="bytes">\${fmtBytes(v.bytes)}</td>
      </tr>
    \`).join('')
  }
  rows.forEach((v,i)=>{
    if(v.class!=='double'||!(v.bytes>0&&v.bytes<=8*1024*1024))return
    const b=document.createElement('button');b.textContent=v.name;b.title=fr?'Explorer la matrice':'Explore matrix'
    b.onclick=()=>load(v.name,0,0);body.rows[i].cells[0].replaceChildren(b)
  })
  document.getElementById('count').textContent = rows.length + ' variable' + (rows.length!==1?'s':'')
}

document.getElementById('search').addEventListener('input',()=>render(allVars))
document.querySelectorAll('thead button').forEach(b=>b.addEventListener('click',()=>sort(b.dataset.key)))

function sort(key) {
  if (sortKey === key) { sortDir *= -1 }
  else { sortKey = key; sortDir = 1 }
  document.querySelectorAll('thead th').forEach(th => {
    th.classList.remove('sort-asc','sort-desc')
    th.removeAttribute('aria-sort')
  })
  const cols = ['name','class','size','bytes']
  const idx  = cols.indexOf(key)
  const th   = document.querySelectorAll('thead th')[idx]
  th.classList.add(sortDir === 1 ? 'sort-asc' : 'sort-desc')
  th.setAttribute('aria-sort',sortDir === 1 ? 'ascending' : 'descending')
  render(allVars)
}

const panel=document.getElementById('matrix')
let editing=false,destination
function load(name,row,col){
  if(editing)return
  panel.hidden=false;panel.textContent=name+' …';api.postMessage({type:'matrix',revision,id:++request,name,row,col})
}
window.addEventListener('message',e=>{
  const m=e.data;if(m?.id!==request||m.revision!==revision)return
  if(m.type==='editRejected'){
    editing=false
    panel.textContent=fr?'Modification refusée. Vérifiez la valeur et rechargez la matrice.':'Edit rejected. Check the value and reload the matrix.'
    const retry=document.createElement('button')
    retry.textContent=fr?'Recharger':'Reload';retry.onclick=()=>load(m.name,0,0)
    panel.append(' ',retry);retry.focus();return
  }
  if(m.type==='unavailable'){panel.textContent=fr?'Aperçu réservé aux matrices 2D.':'Preview requires a 2D matrix.';return}
  if(m.type!=='matrixPage')return
  if(m.nextRevision!==undefined)revision=m.nextRevision
  editing=false
  const nav=document.createElement('nav'),title=document.createElement('strong'),table=document.createElement('table')
  title.textContent=m.name+' · '+m.rows+' × '+m.cols;nav.append(title)
  function button(label,disabled,click){const b=document.createElement('button');b.textContent=label;b.disabled=disabled;b.onclick=click;nav.append(b)}
  button(fr?'↑ Lignes':'↑ Rows',!m.row,()=>load(m.name,m.row-12,m.col))
  button(fr?'↓ Lignes':'↓ Rows',m.row+12>=m.rows,()=>load(m.name,m.row+12,m.col))
  button(fr?'← Colonnes':'← Columns',!m.col,()=>load(m.name,m.row,m.col-6))
  button(fr?'→ Colonnes':'→ Columns',m.col+6>=m.cols,()=>load(m.name,m.row,m.col+6))
  // Coordinates use MATLAB indexing. Only a bounded page is sent to the view.
  const jump=document.createElement('form')
  jump.style.cssText='display:flex;gap:6px;flex-wrap:wrap;align-items:center'
  function address(label,max,value){
    const field=document.createElement('input')
    field.type='number';field.min='1';field.max=String(max);field.step='1';field.required=true
    field.value=String(value);field.style.width='7em'
    field.setAttribute('aria-label',label)
    const caption=document.createElement('label')
    caption.append(label+' ',field);jump.append(caption)
    return field
  }
  const line=address(fr?'Ligne':'Row',m.rows,m.row+1)
  const column=address(fr?'Colonne':'Column',m.cols,m.col+1)
  const go=document.createElement('button')
  go.type='submit';go.textContent=fr?'Aller à la cellule':'Go to cell'
  jump.append(go)
  jump.onsubmit=e=>{
    e.preventDefault()
    if(editing||!jump.reportValidity())return
    const row=line.valueAsNumber-1,col=column.valueAsNumber-1
    load(m.name,Math.floor(row/12)*12,Math.floor(col/6)*6)
    destination={row,col,id:request}
  }
  const status=document.createElement('span');status.id='edit-status';status.setAttribute('role','status')
  function submit(change){
    if(editing)return
    editing=true
    panel.querySelectorAll('button,input').forEach(el=>el.disabled=true)
    status.textContent=fr?'Enregistrement…':'Saving…'
    api.postMessage({...change,revision,id:request,name:m.name})
  }
  if(m.editable)button(fr?'Annuler la modification':'Undo edit',!m.canUndo,()=>submit({type:'undoCell'}))
  button(fr?'Fermer':'Close',false,()=>{panel.hidden=true;request++})
  const slot=document.createElement('div')
  status.textContent=m.editable?(fr?'Sélectionnez une cellule pour la modifier.':'Select a cell to edit it.'):(fr?'Lecture seule':'Read only')
  if(m.changed)status.textContent=m.changed.undo?(fr?'Modification annulée.':'Edit undone.'):(fr?'Valeur enregistrée.':'Value saved.')
  function edit(row,col,cell){
    const form=document.createElement('form'),label=document.createElement('label'),input=document.createElement('input')
    const save=document.createElement('button'),cancel=document.createElement('button')
    form.id='editor';input.id='cell-value';input.type='text';input.maxLength=64;input.value=cell.textContent
    label.htmlFor=input.id;label.textContent=m.name+'('+(row+1)+', '+(col+1)+')'
    save.type='submit';save.textContent=fr?'Enregistrer':'Save'
    cancel.type='button';cancel.textContent=fr?'Abandonner':'Cancel'
    cancel.onclick=()=>{slot.replaceChildren();cell.focus()}
    input.onkeydown=e=>{if(e.key==='Escape')cancel.click()}
    input.oninput=()=>input.setCustomValidity('')
    form.onsubmit=e=>{
      e.preventDefault()
      const text=input.value.trim()
      if(!/^[-+]?(?:[0-9]+(?:[.][0-9]*)?|[.][0-9]+)(?:[eE][-+]?[0-9]+)?$/.test(text)||!Number.isFinite(Number(text))){
        input.setCustomValidity(fr?'Entrez un nombre réel fini.':'Enter a finite real number.');input.reportValidity();return
      }
      submit({type:'editCell',row,col,text})
    }
    form.append(label,input,save,cancel);slot.replaceChildren(form);input.focus();input.select()
  }
  const header=table.insertRow();function th(r,label){const t=document.createElement('th');t.textContent=label;r.append(t)}
  th(header,'#');m.cells[0].forEach((_,j)=>th(header,m.col+j+1))
  let focus
  m.cells.forEach((values,i)=>{
    const r=table.insertRow();th(r,m.row+i+1)
    values.forEach((v,j)=>{
      const td=r.insertCell()
      const target=destination?.id===request&&destination.row===m.row+i&&destination.col===m.col+j
      if(target)td.style.outline='2px solid var(--vscode-focusBorder)'
      if(!m.editable){td.textContent=v;if(target){td.tabIndex=-1;focus=td}return}
      const row=m.row+i,col=m.col+j,b=document.createElement('button')
      b.textContent=v;b.dataset.cell=row+','+col
      b.setAttribute('aria-label',(fr?'Modifier ':'Edit ')+m.name+'('+(row+1)+', '+(col+1)+') = '+v)
      b.onclick=()=>edit(row,col,b);td.append(b)
      if(target||(m.changed?.row===row&&m.changed?.col===col))focus=b
    })
  })
  panel.replaceChildren(nav,status,slot,table,jump);panel.scrollTop=0;focus?.focus();destination=undefined
})
window.addEventListener('message', e => {
  if (e.data?.type === 'update' && e.data.vars) {
    revision=e.data.revision;panel.hidden=true;request++;editing=false
    allVars = e.data.vars
    render(allVars)
  }
})

render(allVars)
api.postMessage({type:'ready',revision})
</script>
</body>
</html>`
    }
}
