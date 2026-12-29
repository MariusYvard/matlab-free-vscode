import { axisUnit, type Chart, type Series } from './Charts'
import { measurements } from './Measurements'

export function extreme(z:Series,high:boolean){
    let best=0
    for(let i=1;i<z.length;i++)if(high?z[i]>z[best]:z[i]<z[best])best=i
    return best
}

export function sameXY(a:Chart,b:Chart){
    if(a.rows!==b.rows||a.cols!==b.cols||axisUnit(a.xlabel)!==axisUnit(b.xlabel)||axisUnit(a.ylabel)!==axisUnit(b.ylabel))return false
    for(let i=0;i<a.x.length;i++)if(a.x[i]!==b.x[i]||a.y[i]!==b.y[i])return false
    return true
}

// Cache only one source's peers. Activating a probe never builds a quadratic
// matrix of grid comparisons. No rounding or nearest-neighbour interpolation.
export function gridLinks(toggle:HTMLButtonElement|null){
    const peers=new Map<Chart,(i:number,dz?:number)=>void>()
    let enabled=false,source:Chart|undefined
    const matching=new Set<Chart>()
    function clear(){
        for(const peer of peers.values())peer(-1)
        source=undefined
        matching.clear()
    }
    if(toggle)toggle.onclick=()=>{
        enabled=!enabled
        toggle.setAttribute('aria-pressed',String(enabled))
        clear()
    }
    return {
        peers,
        publish(model:Chart,index:number){
            if(!enabled)return
            if(source!==model){
                clear()
                source=model
                for(const other of peers.keys())if(other!==model&&sameXY(model,other))matching.add(other)
            }
            for(const other of matching){
                const dz=index>=0&&axisUnit(model.zlabel)===axisUnit(other.zlabel)?other.z![index]-model.z![index]:undefined
                peers.get(other)!(index,dz)
            }
        }
    }
}

type Matrix={rows:number;cols:number;z:Series}
export function bindMatrix(svg:SVGSVGElement,{rows,cols,z}:Matrix){
    if(!rows||!cols)return
    const panel=svg.closest('.plot')!
    const label=panel.querySelector<HTMLElement>('.cell-readout')!
    let index=0,previous:Element|undefined
    function select(i:number){
        if(i===index&&previous)return
        index=i
        const row=i%rows,col=Math.floor(i/rows)
        previous?.removeAttribute('data-current')
        // SVG rectangles are row-major. Data and CSV use MATLAB column order.
        previous=svg.children[row*cols+col]
        previous.setAttribute('data-current','')
        label.textContent='Ligne '+(row+1)+' · Colonne '+(col+1)+' · Z = '+z[i]
    }
    svg.onfocus=()=>select(index)
    svg.onpointermove=e=>{
        const area=svg.getBoundingClientRect()
        const row=Math.floor((e.clientY-area.top)*rows/area.height),col=Math.floor((e.clientX-area.left)*cols/area.width)
        if(row>=0&&row<rows&&col>=0&&col<cols)select(row+col*rows)
    }
    svg.onkeydown=e=>{
        const row=index%rows
        switch(e.key.toLowerCase()){
            case 'arrowup':select(row?index-1:index);break
            case 'arrowdown':select(row<rows-1?index+1:index);break
            case 'arrowleft':select(index>=rows?index-rows:index);break
            case 'arrowright':select(index+rows<z.length?index+rows:index);break
            case 'home':select(0);break
            case 'end':select(z.length-1);break
            case 'h':case 'b':select(extreme(z,e.key.toLowerCase()==='h'));break
            default:return
        }
        e.preventDefault()
    }
    function* cells(){
        for(let i=0;i<z.length;i++)yield [i%rows+1,Math.floor(i/rows)+1,z[i]]
    }
    panel.querySelector<HTMLButtonElement>('[data-action=exportData]')!.onclick=()=>measurements('matrice',['Ligne','Colonne','Z'],cells())
}

// A section is ordered by matrix index, including on deformed meshes.
// Values in the plot and CSV always come from the original arrays.
export function surfaceSection(host:HTMLElement,model:Chart,go:(i:number)=>void){
    const root=host.querySelector<HTMLElement>('.slice')!
    root.innerHTML=`<div class="slice-controls">
        <select aria-label="Direction de la coupe"><option>Ligne</option><option>Colonne</option></select>
        <input aria-label="Indice de la coupe" type="range" min="1" step="1">
        <span class="extent"></span><button aria-label="Exporter la coupe XYZ en CSV">CSV</button></div>
        <svg role="img" aria-label="Profil de Z selon l’indice" viewBox="0 0 1000 100" preserveAspectRatio="none">
        <path stroke="currentColor" fill="none" stroke-width="1.7" vector-effect="non-scaling-stroke"/>
        <line y1="0" y2="100" stroke="var(--ink)" stroke-dasharray="4 3" vector-effect="non-scaling-stroke"/></svg>`
    const axis=root.querySelector('select')!,slider=root.querySelector('input')!
    const extent=root.querySelector('.extent')!,line=root.querySelector('line')!
    const graph=root.querySelector('svg')!,curve=root.querySelector('path')!
    const {rows:r,cols:c,z}=model as Chart & Matrix
    let current=0,first=-1,stride=0,count=0
    function update(i:number){
        if(i<0||root.hidden)return
        current=i
        const vertical=axis.selectedIndex===1,step=vertical?1:r
        const start=vertical?i-i%r:i%r
        if(start!==first||stride!==step){
            first=start;stride=step;count=vertical?r:c
            const number=vertical?start/r+1:start+1
            slider.max=String(vertical?c:r)
            slider.value=String(number)
            slider.setAttribute('aria-valuetext',axis.value+' '+number+' sur '+slider.max)
            let lo=Infinity,hi=-Infinity
            for(let j=0,k=start;j<count;j++,k+=step){lo=Math.min(lo,z[k]);hi=Math.max(hi,z[k])}
            extent.textContent=number+' / '+slider.max+' · Z '+Number(lo.toPrecision(5))+' → '+Number(hi.toPrecision(5))
            let path=''
            for(let j=0,k=start;j<count;j++,k+=step){
                const y=lo===hi?50:94-88*((z[k]-lo)/(hi-lo))
                path+=(j?'L':'M')+(1000*j/(count-1)).toFixed(2)+' '+y.toFixed(2)
            }
            curve.setAttribute('d',path)
        }
        const x=String(1000*(i-first)/stride/(count-1))
        line.setAttribute('x1',x);line.setAttribute('x2',x)
    }
    slider.oninput=()=>{
        const s=slider.valueAsNumber-1
        go(axis.selectedIndex?s*r+current%r:current-current%r+s)
    }
    axis.onchange=()=>update(current)
    graph.onclick=e=>go(first+stride*Math.max(0,Math.min(count-1,Math.round((count-1)*(e.clientX-graph.getBoundingClientRect().left)/graph.clientWidth))))
    function* section(start:number,step:number,n:number){
        for(let j=0,k=start;j<n;j++,k+=step)yield [k%r+1,Math.floor(k/r)+1,model.x[k],model.y[k],z[k]]
    }
    root.querySelector('button')!.onclick=()=>measurements('coupe',['Ligne','Colonne','X','Y','Z'],section(first,stride,count))
    return update
}
