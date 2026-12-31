import { axisUnit, type Chart, type Series } from './Charts'
import { measurements } from './Measurements'

export function extreme(z:Series,high:boolean){
    let best=-1
    for(let i=0;i<z.length;i++)if(Number.isFinite(z[i])&&(best<0||(high?z[i]>z[best]:z[i]<z[best])))best=i
    return Math.max(best,0)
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
// Traverse in MATLAB column order. Keep the CSV iterator for exports,
// without allocating a row array for each sample on every pointer event.
export function regionStats(z:Series,rows:number,r:number,s:number,c:number,d:number){
    let n=0,lo=Infinity,hi=-Infinity,mean=0,scale=0,squares=0,m2=0
    for(let j=c;j<=d;j++)for(let i=r+j*rows,end=s+j*rows;i<=end;i++){
        const v=z[i]
        if(!Number.isFinite(v))continue
        n++
        lo=Math.min(lo,v)
        hi=Math.max(hi,v)
        // Maintain dimensionless moments. Rebase the running mean and
        // centered sum when the scale changes, before taking differences.
        const a=Math.abs(v)
        if(a>scale){
            const ratio=scale/a
            squares=1+squares*ratio*ratio
            mean*=ratio
            m2*=ratio*ratio
            scale=a
        }else if(a)squares+=(a/scale)**2
        const x=scale?v/scale:0,delta=x-mean
        mean+=delta/n
        m2+=delta*(x-mean)
    }
    const std=n?scale*Math.sqrt(Math.max(0,m2)/Math.max(1,n-1)):NaN
    return {n,lo,hi,mean:mean*scale,rms:n?scale*Math.sqrt(squares/n):NaN,std}
}
export function bindMatrix(svg:SVGSVGElement,{rows,cols,z}:Matrix){
    if(!rows||!cols)return
    const panel=svg.closest('.plot')!
    const label=panel.querySelector<HTMLElement>('.cell-readout')!
    let index=0,previous:Element|undefined,anchor=-1
    const pin=panel.querySelector<HTMLButtonElement>('[data-action=pin]')!
    const box=document.createElementNS('http://www.w3.org/2000/svg','rect')
    box.setAttribute('class','matrix-region')
    box.setAttribute('pointer-events','none')
    const bounds=()=>[
        Math.min(anchor%rows,index%rows),Math.max(anchor%rows,index%rows),
        Math.floor(Math.min(anchor,index)/rows),Math.floor(Math.max(anchor,index)/rows)
    ]
    function toggle(){
        anchor=anchor<0?index:-1
        pin.setAttribute('aria-pressed',String(anchor>=0))
        if(anchor<0)box.remove()
        else svg.append(box)
        select(index,true)
    }
    pin.onclick=()=>{toggle();svg.focus()}
    function selectAll(){
        anchor=0
        pin.setAttribute('aria-pressed','true')
        svg.append(box)
        select(z.length-1,true)
    }
    const all=panel.querySelector<HTMLButtonElement>('[data-action=wholeMatrix]')
    if(all)all.onclick=()=>{selectAll();svg.focus()}
    svg.onclick=toggle
    function select(i:number,force=false){
        if(i===index&&previous&&!force)return
        index=i
        const row=i%rows,col=Math.floor(i/rows)
        previous?.removeAttribute('data-current')
        // SVG rectangles are row-major. Data and CSV use MATLAB column order.
        previous=svg.children[row*cols+col]
        previous.setAttribute('data-current','')
        label.textContent='Ligne '+(row+1)+' · Colonne '+(col+1)+' · Z = '+z[i]
        if(anchor>=0){
            const [r,s,c,d]=bounds()
            const {x,y,width,height}=svg.viewBox.baseVal
            box.setAttribute('x',String(x+width*c/cols))
            box.setAttribute('y',String(y+height*r/rows))
            box.setAttribute('width',String(width*(d-c+1)/cols))
            box.setAttribute('height',String(height*(s-r+1)/rows))
            const {n,lo,hi,mean,rms,std}=regionStats(z,rows,r,s,c,d)
            label.textContent+=' · Zone '+(s-r+1)+' × '+(d-c+1)+' · '+n+' valeurs finies'+
                (n?' · Min '+lo+' · Moy. '+Number(mean.toPrecision(8))+' · Max '+hi+' · RMS '+Number(rms.toPrecision(8))+
                    ' · Écart type (n − 1) '+Number(std.toPrecision(8)):'')
        }
    }
    svg.onfocus=()=>select(index)
    svg.onpointermove=e=>{
        const area=svg.getBoundingClientRect()
        const row=Math.floor((e.clientY-area.top)*rows/area.height),col=Math.floor((e.clientX-area.left)*cols/area.width)
        if(row>=0&&row<rows&&col>=0&&col<cols)select(row+col*rows)
    }
    svg.onkeydown=e=>{
        const row=index%rows
        if(anchor<0&&e.shiftKey&&/^Arrow(Up|Down|Left|Right)$/.test(e.key))toggle()
        switch(e.key.toLowerCase()){
            case 'a':if(e.ctrlKey||e.altKey||e.metaKey)return;selectAll();break
            case 'enter':if(!e.repeat)toggle();break
            case 'escape':if(anchor<0)return;toggle();e.stopPropagation();break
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
    // Snapshot bounds when export starts, before asynchronous CSV requests.
    function* cells([r,s,c,d]:number[]){
        for(let j=c;j<=d;j++)for(let i=r;i<=s;i++)yield [i+1,j+1,z[i+j*rows]]
    }
    panel.querySelector<HTMLButtonElement>('[data-action=exportData]')!.onclick=()=>measurements('matrice',['Ligne','Colonne','Z'],cells(anchor<0?[0,rows-1,0,cols-1]:bounds()))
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
