import {matrixWindow, type MatrixData} from './MatrixWindow'
import {randomBytes} from 'node:crypto'
import * as vscode from 'vscode'

export interface WorkspaceVar {
    name:  string
    class: string
    size:  string
    bytes: number
}

export class VariableExplorerPanel {
    private static instance: VariableExplorerPanel | null = null
    private readonly panel: vscode.WebviewPanel
    private vars: WorkspaceVar[] = []

    private fetch?: (name:string)=>Promise<MatrixData>
    private revision=0
    private cache?:{name:string,value:MatrixData}
    private async preview(msg:any){
        if(msg?.type!=='matrix'||!this.fetch||msg.revision!==this.revision)return
        const item=this.vars.find(v=>v.name===msg.name)
        if(!item||item.class!=='double'||!(item.bytes>0&&item.bytes<=8*1024*1024))return
        const reply={revision:this.revision,id:msg.id,name:item.name}
        try{
            const m=this.cache?.name===item.name?this.cache.value:await this.fetch(item.name)
            if(this.revision!==reply.revision)return
            const view=matrixWindow(m,msg.row,msg.col)
            this.cache={name:item.name,value:m}
            await this.panel.webview.postMessage({...reply,type:'matrixPage',...view})
        }catch{
            if(this.revision===reply.revision)void this.panel.webview.postMessage({...reply,type:'unavailable'})
        }
    }
    private constructor(panel: vscode.WebviewPanel) {
        this.panel = panel
        panel.webview.onDidReceiveMessage?.(m=>this.preview(m))
        this.panel.onDidDispose(() => {
            this.revision++
            this.cache=undefined
            VariableExplorerPanel.instance = null
        })
        this.render()
    }

    static show(fetch?:(name:string)=>Promise<MatrixData>): VariableExplorerPanel {
        if (VariableExplorerPanel.instance) {
            if(fetch)VariableExplorerPanel.instance.fetch=fetch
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
        return VariableExplorerPanel.instance
    }

    /** Met à jour la liste des variables et rafraîchit l'affichage. */
    static update(vars: WorkspaceVar[]): void {
        if (!VariableExplorerPanel.instance) return
        VariableExplorerPanel.instance.vars = vars
        VariableExplorerPanel.instance.cache=undefined
        VariableExplorerPanel.instance.revision++
        VariableExplorerPanel.instance.render()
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
function load(name,row,col){
  panel.hidden=false;panel.textContent=name+' …';api.postMessage({type:'matrix',revision,id:++request,name,row,col})
}
window.addEventListener('message',e=>{
  const m=e.data;if(m?.id!==request||m.revision!==revision)return
  if(m.type==='unavailable'){panel.textContent=fr?'Aperçu réservé aux matrices 2D.':'Preview requires a 2D matrix.';return}
  if(m.type!=='matrixPage')return
  const nav=document.createElement('nav'),title=document.createElement('strong'),table=document.createElement('table')
  title.textContent=m.name+' · '+m.rows+' × '+m.cols;nav.append(title)
  function button(label,disabled,click){const b=document.createElement('button');b.textContent=label;b.disabled=disabled;b.onclick=click;nav.append(b)}
  button(fr?'↑ Lignes':'↑ Rows',!m.row,()=>load(m.name,m.row-12,m.col))
  button(fr?'↓ Lignes':'↓ Rows',m.row+12>=m.rows,()=>load(m.name,m.row+12,m.col))
  button(fr?'← Colonnes':'← Columns',!m.col,()=>load(m.name,m.row,m.col-6))
  button(fr?'→ Colonnes':'→ Columns',m.col+6>=m.cols,()=>load(m.name,m.row,m.col+6))
  button(fr?'Fermer':'Close',false,()=>{panel.hidden=true;request++})
  const header=table.insertRow();function th(r,label){const t=document.createElement('th');t.textContent=label;r.append(t)}
  th(header,'#');m.cells[0].forEach((_,j)=>th(header,m.col+j+1))
  m.cells.forEach((values,i)=>{const r=table.insertRow();th(r,m.row+i+1);values.forEach(v=>r.insertCell().textContent=v)})
  panel.replaceChildren(nav,table);panel.scrollTop=0
})
window.addEventListener('message', e => {
  if (e.data?.type === 'update' && e.data.vars) {
    revision=e.data.revision;panel.hidden=true;request++
    allVars = e.data.vars
    render(allVars)
  }
})

render(allVars)
</script>
</body>
</html>`
    }
}
