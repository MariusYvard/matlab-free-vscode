import { axisUnit,type Chart } from './Charts'
import { measurements } from './Measurements'
import { sameXY } from './ScientificInspection'

type Surfaces=Map<Chart,(i:number,dz?:number)=>void>
const fmt=(x:number)=>String(+x.toPrecision(6))

export function differences(a:Chart,b:Chart,tolerance:number){
    if(!a.z||!b.z||!sameXY(a,b)||axisUnit(a.zlabel)!==axisUnit(b.zlabel))return
    const n=a.z.length
    if(!n||n!==b.z.length||!Number.isFinite(tolerance)||tolerance<0)return
    let peak=0,scale=0,outside=0
    for(let i=0;i<n;i++){
        const d=Math.abs(b.z[i]-a.z[i])
        if(!Number.isFinite(d))return
        if(d>scale){peak=i;scale=d}
        if(d>tolerance)outside++
    }
    let sum=0,squares=0,carry=0
    if(scale)for(let i=0;i<n;i++){
        const v=(b.z[i]-a.z[i])/scale
        const part=v-carry,next=sum+part
        carry=next-sum-part
        sum=next;squares+=v*v
    }
    return {peak,scale,outside,bias:scale*(sum/n),rms:scale*Math.sqrt(squares/n)}
}

// A matrix-index map. A nonuniform mesh is not silently projected onto a
// Cartesian raster. Neither the exported numbers nor the statistics are binned.
export function differencePanel(figures:HTMLElement,peers:Surfaces){
    const panel=document.createElement('section')
    panel.className='difference-panel'
    panel.setAttribute('aria-label','Comparaison de deux surfaces')
    panel.innerHTML=`<div class="delta-controls">
        <label>A <select aria-label="Surface de référence"></select></label>
        <button title="Permuter les surfaces" aria-label="Permuter les surfaces">⇄</button>
        <label>B <select aria-label="Surface à comparer"></select></label>
        <label>Tolérance |ΔZ| <input type="number" step="any" min="0" value="0"></label>
        <button aria-pressed="false">Hors tolérance</button>
        <button>Pic |ΔZ|</button><button>CSV des écarts</button></div>
        <div class="delta-layout">
          <div class="delta-map"><canvas tabindex="0" aria-label="Carte B moins A par ligne et colonne. Flèches pour naviguer, H pour le plus grand écart absolu." aria-keyshortcuts="H ArrowLeft ArrowRight ArrowUp ArrowDown"></canvas><i hidden></i></div>
          <div class="delta-values"><strong>Hauteur B − A</strong>
          <div class="delta-scale"></div><div class="delta-limits"><span></span><span>0</span><span></span></div>
          <div class="delta-stats"></div>
          <div class="delta-cell" role="status" aria-atomic="true"></div>
          <small>Grille par indices · Lignes de haut en bas · Flèches pour parcourir</small></div>
        </div><div class="delta-alert" role="status"></div>`
    figures.querySelector('.gallery')!.before(panel)
    const [left,right]=Array.from(panel.querySelectorAll('select'))
    const charts=Array.from(peers.keys())
    charts.forEach((chart,i)=>{
        const title=(i+1)+' · '+(chart.title||chart.kind)
        left.add(new Option(title,String(i)));right.add(new Option(title,String(i)))
    })
    right.selectedIndex=1
    const [swap,mask,peak,save]=Array.from(panel.querySelectorAll('button'))
    const tolerance=panel.querySelector('input')!
    const canvas=panel.querySelector('canvas')!,marker=panel.querySelector('i')!
    const context=canvas.getContext('2d')!
    const layout=panel.querySelector<HTMLElement>('.delta-layout')!
    const alert=panel.querySelector('.delta-alert')!
    const cell=panel.querySelector('.delta-cell')!
    let current=0
    function clear(){
        for(const show of peers.values())show(-1)
    }
    function refresh(){
        clear()
        layout.hidden=true
        mask.disabled=peak.disabled=save.disabled=true
        const a=charts[left.selectedIndex],b=charts[right.selectedIndex]
        if(!a||!b||a===b){alert.textContent='Choisissez deux surfaces distinctes.';return}
        const limit=tolerance.valueAsNumber
        if(!(limit>=0)){alert.textContent='Indiquez une tolérance positive ou nulle.';return}
        const rows=a.rows!,cols=a.cols!
        if(rows>8192||cols>8192||rows*cols>4194304){
            alert.textContent='Grille trop grande pour une carte exacte (8 192 par axe, 4 194 304 points au total).'
            return
        }
        const data=differences(a,b,limit)
        if(!data){
            alert.textContent='Comparaison indisponible. Vérifiez la grille XY, les unités des axes et les écarts finis.'
            return
        }
        const {scale,bias,rms,outside,peak:maxIndex}=data
        const unit=axisUnit(a.zlabel)
        alert.textContent=unit?'Écarts en '+unit:'Valeurs brutes · vérifiez les unités avant de comparer.'
        const diff=(i:number)=>b.z![i]-a.z![i]
        const filter=mask.getAttribute('aria-pressed')==='true'
        canvas.width=cols;canvas.height=rows
        canvas.parentElement!.style.aspectRatio=String(Math.max(.5,Math.min(3,cols/rows)))
        const image=context.createImageData(cols,rows)
        for(let i=0;i<rows*cols;i++){
            const offset=((i%rows)*cols+Math.floor(i/rows))*4
            const d=diff(i),t=scale?Math.abs(d)/scale:0
            const hidden=filter&&Math.abs(d)<=limit
            image.data[offset]=hidden?194:244-(d<0?229:53)*t
            image.data[offset+1]=hidden?202:247-(d<0?148:188)*t
            image.data[offset+2]=hidden?210:249-(d<0?76:210)*t
            image.data[offset+3]=255
        }
        context.putImageData(image,0,0)
        layout.hidden=false
        mask.disabled=peak.disabled=save.disabled=false
        const limits=panel.querySelector('.delta-limits')!
        limits.firstElementChild!.textContent=fmt(-scale)
        limits.lastElementChild!.textContent=fmt(scale)
        panel.querySelector<HTMLElement>('.delta-scale')!.style.background=scale?'':'#f4f7f9'
        panel.querySelector('.delta-stats')!.textContent='Biais '+fmt(bias)+' · RMS '+fmt(rms)+' · '+outside+' / '+(rows*cols)+' hors tolérance'
        let selected=-1
        function go(i:number){
            if(i===selected||layout.hidden)return
            current=selected=i
            const row=i%rows,col=Math.floor(i/rows)
            marker.hidden=false
            marker.style.left=100*(col+.5)/cols+'%'
            marker.style.top=100*(row+.5)/rows+'%'
            cell.textContent='L '+(row+1)+' · C '+(col+1)+' · X '+fmt(a.x[i])+' · Y '+fmt(a.y[i])+
                '\nA '+fmt(a.z![i])+' · B '+fmt(b.z![i])+' · ΔZ '+fmt(diff(i))+(Math.abs(diff(i))>limit?' · hors tolérance':' · conforme')
            peers.get(a)!(i);peers.get(b)!(i,diff(i))
        }
        peak.onclick=()=>{go(maxIndex);canvas.focus({preventScroll:true})}
        canvas.onpointermove=canvas.onclick=(e:MouseEvent)=>{
            const r=canvas.getBoundingClientRect()
            const col=Math.floor((e.clientX-r.left)*cols/r.width),row=Math.floor((e.clientY-r.top)*rows/r.height)
            if(row>=0&&row<rows&&col>=0&&col<cols)go(col*rows+row)
        }
        canvas.onkeydown=e=>{
            const col=Math.floor(current/rows),row=current%rows
            switch(e.key.toLowerCase()){
                case 'arrowup':go(row?current-1:current);break
                case 'arrowdown':go(row<rows-1?current+1:current);break
                case 'arrowleft':go(col?current-rows:current);break
                case 'arrowright':go(col<cols-1?current+rows:current);break
                case 'home':go(0);break
                case 'end':go(rows*cols-1);break
                case 'h':go(maxIndex);break
                default:return
            }
            e.preventDefault()
        }
        function* cells(){
            for(let i=0;i<rows*cols;i++)yield [i%rows+1,Math.floor(i/rows)+1,a.x[i],a.y[i],a.z![i],b.z![i],diff(i),limit,Number(Math.abs(diff(i))>limit)]
        }
        save.onclick=()=>measurements('ecarts',['Ligne','Colonne','X','Y','A '+left.selectedOptions[0].text,'B '+right.selectedOptions[0].text,'B - A','Tolérance','Hors tolérance'],cells())
        go(Math.min(current,rows*cols-1))
    }
    left.onchange=right.onchange=refresh
    tolerance.oninput=refresh
    swap.onclick=()=>{
        const first=left.selectedIndex
        left.selectedIndex=right.selectedIndex;right.selectedIndex=first
        refresh()
    }
    mask.onclick=()=>{mask.setAttribute('aria-pressed',String(mask.getAttribute('aria-pressed')!=='true'));refresh()}
    refresh()
    return ()=>{clear();panel.remove()}
}
