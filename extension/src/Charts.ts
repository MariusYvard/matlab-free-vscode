import { library } from './Library'
export type Series=number[]|Float64Array
export interface Chart {
    kind: 'quiver'|'plot'|'scatter'|'mesh'|'surf'|'stairs'|'area'|'stem'|'bar'|'histogram'|'plot3'|'scatter3'|'imagesc'|'heatmap'|'contour'
    x: Series
    y: Series
    u?: Series
    v?: Series
    edges?: Series
    polar?: boolean
    theta?: Series
    radius?: Series
    z?: Series
    rows?: number
    cols?: number
    layout?: [number,number,number]
    title?:string
    style?:string
    color?:string
    logX?:boolean
    logY?:boolean
    reverseX?:boolean
    reverseY?:boolean
    nyquist?:boolean
    omega?:number[]
    width?:number
    marker?:string
    markerSize?:number
    intervals?:{lower:Series,upper:Series}
    xlabel?:string
    ylabel?:string
    zlabel?:string
}

const html=(s:string)=>s.replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/>/g,'&gt;').replace(/"/g,'&quot;')
const label=(n:number)=>+n.toPrecision(4)
export const limits=(axis:Series)=>{
    let min=Infinity,max=-Infinity
    for(let i=0;i<axis.length;i++){min=Math.min(min,axis[i]);max=Math.max(max,axis[i])}
    return [min,max]
}
const scale=(v:number,a:number,b:number)=>a===b ? .5 : (v-a)/(b-a)
export const ramp=['#5439b7','#3759dc','#168ee4','#08b7c8','#22c6a0','#86d768','#ffe15a']
const interpolate=(ramp:string[])=>Array.from({length:256},(_,i)=>{
    const t=i/255*(ramp.length-1),k=Math.min(Math.floor(t),ramp.length-2)
    const channel=(j:number)=>parseInt(ramp[j].slice(1),16)
    return [16,8,0].map(shift=>{
        const a=channel(k)>>shift&255,b=channel(k+1)>>shift&255
        return Math.round(a+(b-a)*(t-k))
    })
})
const tone=(steps:string[])=>{
    const rgb=interpolate(steps)
    const canvas=rgb.map(([r,g,b])=>'#'+((1<<24)|(r<<16)|(g<<8)|b).toString(16).slice(1))
    return {steps,rgb,canvas,colors:rgb.map(value=>`rgb(${value.join(',')})`)}
}
const original=tone(ramp)
export const swatches=original.colors
export const swatchRGB=original.rgb
const tones=new Map([['base',original]])
export function surfaceTone(name='base'){
    const found=tones.get(name)
    if(found)return found
    const steps=name==='heat'?['#150e36','#511781','#a42f81','#e3534a','#fa9c24','#fff5a9']:
        name==='slate'?['#12263a','#346285','#7eaac1','#d2f2ef','#f9ffff']:undefined
    if(!steps)return original
    const mapped=tone(steps)
    tones.set(name,mapped)
    return mapped
}
const color=(h:number)=>swatches[Math.round(h*255)]
const palette:Record<string,string>={r:'#e34b56',b:'#318aec',g:'#26ad70',c:'#15b7c8',m:'#c855cd',y:'#d6af2d',k:'black',w:'white'}
export const lineColor=(style:string,rgb?:string)=>rgb&&/^#[a-f0-9]{6}$/i.test(rgb)?rgb:palette[style.match(/[rbgcmykw]/)?.[0]??'']
// Only explicit units. Never reinterpret arbitrary axis captions as units.
export function axisUnit(label=''){
    const s=label.trim()
    const m=/(?:\(([^()]{1,12})\)|\[([^\[\]]{1,12})\])$/.exec(s)
    const value=(m?.[1]??m?.[2]??s).trim()
    return m||/^(?:°[CF]|rad|deg|rpm|[kMGmunµ]?(?:s|Hz|V|A|K|N|W|J|Pa|m|Ω))$/.test(value)?value:''
}
const icons = {
    inspect:'M9 4H4v5 M15 4h5v5 M4 15v5h5 M15 20h5v-5 M12 7v10 M7 12h10',
    section:'M3 19h18 M4 15l4-7 6 6 6-10 M12 4v15',
    linkY:'M12 3v18 M8 7l4-4 4 4 M8 17l4 4 4-4 M4 3h2 M18 3h2 M4 21h2 M18 21h2',
    exportData:'M12 3v12M7 10l5 5 5-5M4 15v5h16v-5',
    orientation:'M4 7h16M4 17h16M9 4v6M15 14v6',
    linkAxes:'M3 12h18 M7 8l-4 4 4 4 M17 8l4 4-4 4 M3 4v2 M21 4v2 M3 18v2 M21 18v2',
    axes:'M4 3v17h17 M10 3v17M16 3v17M4 8h17M4 14h17',
    remember:'M4 3h12l4 4v14H4z M8 3v6h8V3 M8 21v-8h8v8',
    restore:'M4 11a8 8 0 1 1 2 7M4 5v6h6M12 7v5l3 2',
    units:'M3 5h18v14H3z M7 5v5M11 5v3M15 5v5M19 5v3',
    follow:'M3 7h18M3 17h18M12 2v20M9 10l3-3 3 3M9 14l3 3 3-3',
    pin:'M8 3h8l-1 7 4 4H5l4-4zM12 14v7',
    wholeMatrix:'M3 3h18v18H3zM3 9h18M3 15h18M9 3v18M15 3v18',
    home:'M3 11l9-8 9 8M6 9v11h12V9M10 20v-6h4v6',
    layers:'M2 7l10-5 10 5-10 5z M2 12l10 5 10-5 M2 17l10 5 10-5',
    grid:'M3 3h7v7H3z M14 3h7v7h-7z M3 14h7v7H3z M14 14h7v7h-7z',
    column:'M3 3h18v7H3z M3 14h18v7H3z',
    link:'M10 14l4-4 M8 10l-3 3a4.25 4.25 0 0 0 6 6l3-3 M16 14l3-3a4.25 4.25 0 0 0-6-6l-3 3',
    reset:'M4 10a8 8 0 1 1 1 6 M4 4v6h6',
    help:'M22 12a10 10 0 1 1-20 0 10 10 0 0 1 20 0 M9 9a3 3 0 1 1 5 2.2Q12 12 12 14 M12 17v.2',
    expand:'M4 9V4h5 M15 4h5v5 M20 15v5h-5 M9 20H4v-5',
    shrink:'M9 4v5H4 M20 9h-5V4 M15 20v-5h5 M4 15h5v5',
    in:'M5 12h14 M12 5v14',out:'M5 12h14',
    plot3:'M4 18c0-6 16-2 16-9S4 3 4 9s16 3 16 9c0 3-7 4-11 2',
    scatter:'M5 17h.1 M7 11h.1 M12 14h.1 M12 7h.1 M18 10h.1 M20 4h.1 M18 19h.1',
    surf:'M2 15Q6 1 12 9T22 9l-3 8q-5 6-10 0T2 15z M5 10q2-1 6 4t10-2',
    mesh:'M2 10l10-6 10 6v5l-10 6-10-6z M2 10l10 6 10-6 M7 7l10 6v5 M17 7L7 13v5 M12 16v5',
    line:'M2 18l6-9 5 5 8-10',bar:'M5 20V10 M12 20V4 M19 20v-7'
}
type Icon=keyof typeof icons
const icon=(name:Icon)=>`<svg class="icon ${name}" aria-hidden="true" viewBox="0 0 24 24"><path d="${icons[name]}"/></svg>`
const button=(name:Icon,title:string,text='',attrs='')=>`<button data-action="${name}" aria-label="${title}" title="${title}" ${attrs}>${icon(name)}${text?`<span>${text}</span>`:''}</button>`
const zoomTools=()=>`<div class="zoom">${button('out','Zoom arrière (−)')}<output>100 %</output>${button('in','Zoom avant (+)')}</div>`
const titles:Record<Chart['kind'],string>={
    bar:'Barres',stairs:'Escaliers',stem:'Tiges',histogram:'Histogramme',contour:'Courbes de niveau',
    quiver:'Champ de vecteurs',imagesc:'Matrice',heatmap:'Carte thermique',plot:'Courbe',area:'Aire',plot3:'Courbe 3D',
    scatter:'Nuage de points',scatter3:'Nuage de points 3D',mesh:'Maillage',surf:'Surface'
}
const is3D=(p:Chart)=>['plot3','scatter3','mesh','surf'].includes(p.kind)

// Keep a bound on the grid workload even with shared vertex attributes.
export function webglEligible(p:Chart){
    if(p.kind==='scatter3')return p.x.length>0&&p.x.length===p.y.length&&p.x.length===p.z?.length
    const r=p.rows??0,c=p.cols??0
    return (p.kind==='mesh'||p.kind==='surf')&&Number.isInteger(r)&&Number.isInteger(c)&&r>1&&c>1&&
        r*c===p.x.length&&r*c===p.y.length&&r*c===p.z?.length&&(r-1)*(c-1)<=262144
}

function bind(data:unknown,refs?:unknown[]){
    return refs?String(refs.push(data)-1):html(JSON.stringify(data))
}
function interactive(p:Chart,refs?:unknown[]) {
    const axes=[p.x,p.y,p.z!].map((v,i)=>{
        const name=html([p.xlabel,p.ylabel,p.zlabel][i]||'XYZ'[i])
        const [min,max]=limits(v).map(label)
        return `<span data-axis="${'xyz'[i]}"><b title="${name}">${name}</b> <data>${min}</data> <i>→</i> <data>${max}</data></span>`
    })
    return `<div class="stage"><canvas tabindex="0" aria-keyshortcuts="H B R Enter Escape" aria-label="Vue 3D. Flèches pour tourner, plus ou moins pour zoomer, zéro pour réinitialiser. Crochets pour parcourir les points, Page précédente ou suivante pour avancer par dixième, Fin pour le dernier point. H et B pour les extrema de Z. R pour relire les angles et le zoom." data-plot="${bind(p,refs)}"></canvas>
    <span class="camera-reading" role="status" aria-atomic="true"></span>
    <div class="probe" role="status" aria-atomic="true" hidden></div><i class="marker"></i>${zoomTools()}</div><footer>${axes.join('')}</footer>`
}
function grid(p:Chart,refs?:unknown[]) {
    const rows=p.rows!,cols=p.cols!,z=p.z!
    const [a,b]=limits(z)
    const w=660/cols,h=320/rows
    const shapes:string[]=[]
    for(let i=0;i<rows;i++) for(let j=0;j<cols;j++){
        const k=i+j*rows
        if(p.kind!=='contour'){
            shapes.push(`<rect x="${40+j*w}" y="${10+i*h}" width="${w+.2}" height="${h+.2}" fill="${color(scale(z[k],a,b))}"><title>${label(z[k])}</title></rect>`)
        } else if (i+1<rows && j+1<cols && a!==b){
            const vertices=[k,k+rows,k+rows+1,k+1]
            for(let s=1;s<11;s++){
                const v=a+(b-a)*s/11
                const pts:string[]=[]
                for(let l=0;l<4;l++){
                    const u=vertices[l],t=vertices[(l+1)%4]
                    if((z[u]<v)===(z[t]<v))continue
                    const f=(v-z[u])/(z[t]-z[u])
                    const x=(1-f)*Math.floor(u/rows)+f*Math.floor(t/rows)
                    const y=(1-f)*(u%rows)+f*(t%rows)
                    pts.push(`${40+x*660/(cols-1)},${330-y*320/(rows-1)}`)
                }
                while(pts.length>1)shapes.push(`<path d="M${pts.shift()} L${pts.shift()}" stroke="${color(s/11)}" stroke-width="1.6"><title>${label(v)}</title></path>`)
            }
        }
    }
    return `<svg role="img" ${p.kind==='contour'?'':`tabindex="0" data-matrix="${bind({rows,cols,z},refs)}"`} aria-label="${p.kind} · ${rows} × ${cols}${p.kind==='contour'?'':'. Flèches pour parcourir, H et B pour les extrema. A pour toute la matrice. Entrée ou Maj + flèche pour délimiter une zone, Échap pour la libérer.'}" class="raster" preserveAspectRatio="none" viewBox="40 10 660 320">${shapes.join('')}</svg>
    <div class="scale">Z ${label(a)}<i style="background:${a===b?color(.5):`linear-gradient(to right,${ramp.join(',')})`}"></i>${label(b)}</div>`
}
function plane(p:Chart,refs?:unknown[]) {
    const {kind,x,y,style='',color,nyquist}=p
    const bars=kind==='bar'||kind==='histogram'
    const origin=bars||kind==='area'||kind==='stem'
    const logX=p.logX&&x.every(v=>v>0)&&!bars
    const extent=p.intervals?[...p.intervals.lower,...p.intervals.upper]:y
    const logY=p.logY&&extent.every(v=>v>0)&&!origin
    const tx=(v:number)=>logX?Math.log10(v):v
    const ty=(v:number)=>logY?Math.log10(v):v
    let [left,right]=limits(x.map(tx)),[low,high]=limits(origin?[...y,0]:extent.map(ty))
    if(p.u&&p.v){
        ;[left,right]=limits([...x,...x.map((a,i)=>a+p.u![i])].map(tx))
        ;[low,high]=limits([...y,...y.map((b,i)=>b+p.v![i])].map(ty))
    }
    if(nyquist){
        left=Math.min(-1,left);right=Math.max(0,right)
        const pad=(right-left)*.07
        left-=pad;right+=pad
        high=Math.max(Math.abs(low),Math.abs(high),pad)*1.12;low=-high
    }
    const pad=bars?(right===left ? .5:(right-left)/(2*(x.length-1))):0
    left-=pad;right+=pad
    const edges=p.edges
    if(edges){left=edges[0];right=edges[edges.length-1]}
    if(p.reverseX)[left,right]=[right,left]
    if(p.reverseY)[low,high]=[high,low]
    const sx=(v:number)=>80+670*scale(tx(v),left,right)
    const sy=(v:number)=>330-300*scale(ty(v),low,high)
    const tick=(v:number,log?:boolean)=>label(log?10**v:v)
    const coords=Array.from(x,(v,i)=>[sx(v),sy(y[i])])
    const ticksY=Array.from({length:5},(_,i)=>`
        ${low!==high||i===2?`<span class="y" style="bottom:${i*25}%">${tick(low+(high-low)*i/4,logY)}</span>`:''}`).join('')
    const decades=logX&&right-left>=2&&right-left<=9
    const columns=decades?Array.from({length:Math.floor(right)-Math.ceil(left)+1},(_,i)=>scale(Math.ceil(left)+i,left,right)):[0,.25,.5,.75,1]
    const ticks=ticksY+columns.map((t,i)=>left!==right||i===2?`<span class="x${i%2&&columns.length>4?' minor':''}" style="left:${t*100}%">${tick(left+(right-left)*t,logX)}</span>`:'').join('')
    let grid=Array.from({length:5},(_,i)=>`<path stroke="currentColor" opacity=".16" d="M80 ${330-75*i}h670"/>`).join('')
    grid+=columns.map(t=>`<path stroke="currentColor" opacity=".2" d="M${80+t*670} 30v300"/>`).join('')
    if(decades)for(let k=Math.floor(left);k<right;k++)for(let n=2;n<10;n++){
        const t=scale(k+Math.log10(n),left,right)
        if(t>0&&t<1)grid+=`<path stroke="currentColor" opacity=".07" d="M${80+t*670} 30v300"/>`
    }
    const ink=lineColor(style,color)??'var(--trace,var(--vscode-charts-blue,#0072BD))'
    const marker=(a:number,b:number,i:number)=>{
        const title=`<title>${x[i]}, ${y[i]}</title>`
        const r=p.markerSize??(p.marker==='.'?2:4)
        if(!p.marker)return `<circle cx="${a}" cy="${b}" r="4" fill="${ink}">${title}</circle>`
        const shape=p.marker==='+'?`M-${r} 0H${r}M0 -${r}V${r}`:p.marker==='x'?`M-${r} -${r}L${r} ${r}M-${r} ${r}L${r} -${r}`:`M-${r} -${r}h${2*r}v${2*r}h-${2*r}Z`
        return p.marker==='o'||p.marker==='.'?`<circle cx="${a}" cy="${b}" r="${r}" fill="${p.marker==='o'?'var(--paper)':ink}" stroke="${ink}">${title}</circle>`:
            `<g transform="translate(${a} ${b})"><path class="symbol" d="${shape}" stroke="${ink}" fill="none">${title}</path></g>`
    }
    let data=''
    if(p.intervals){
        const {lower,upper}=p.intervals
        data=coords.map(([a],i)=>{
            const lo=sy(lower[i]),hi=sy(upper[i])
            return `<path class="interval" fill="none" stroke="${ink}" stroke-width="1.5" d="M${a} ${lo}V${hi}M${a-5} ${lo}h10M${a-5} ${hi}h10"><title>${label(y[i])} [${label(lower[i])}, ${label(upper[i])}]</title></path>`
        }).join('')
    }
    if(kind==='quiver'&&p.u&&p.v){
        data=coords.map(([a,b],i)=>{
            const u=p.u![i],v=p.v![i],c=sx(x[i]+u),d=sy(y[i]+v)
            const length=Math.hypot(c-a,d-b)
            if(!length)return `<circle cx="${a}" cy="${b}" r="2" fill="${ink}"/>`
            const scale=Math.min(8/length,.34),h=(c-a)*scale,k=(d-b)*scale
            return `<path class="vector" d="M${a} ${b}L${c} ${d}M${c-h-k*.5} ${d-k+h*.5}L${c} ${d}L${c-h+k*.5} ${d-k-h*.5}" stroke="${ink}" stroke-width="1.7" fill="none"><title>u ${u}, v ${v}</title></path>`
        }).join('')
    }else if (bars) {
        const w=670/x.length*(kind==='bar' ? .78:1)
        if(edges)data=coords.map(([,b],i)=>`<rect x="${Math.min(sx(edges[i]),sx(edges[i+1]))}" y="${Math.min(b,sy(0))}" width="${Math.abs(sx(edges[i+1])-sx(edges[i]))}" height="${Math.abs(b-sy(0))}" fill="${ink}"><title>${y[i]}</title></rect>`).join('')
        else data=coords.map(([a,b],i)=>`<rect x="${a-w/2}" y="${Math.min(b,sy(0))}" width="${w}" height="${Math.abs(b-sy(0))}" fill="${ink}"><title>${y[i]}</title></rect>`).join('')
    } else if(kind==='scatter'||kind==='stem'||x.length===1){
        data+=coords.map(([a,b],i)=>(kind==='stem'?`<path d="M${a} ${sy(0)} V${b}" stroke="${ink}"/>`:'')+
            marker(a,b,i)).join('')
    } else {
        const line=coords.map(([a,b],i)=>i===0?`M${a} ${b}`:kind==='stairs'?`H${a}V${b}`:`L${a} ${b}`).join('')
        const dash=style.includes('-.')?'9 4 2 4':style.includes('--')?'9 5':style.includes(':')?'2 4':'none'
        if(kind==='area')data+=`<path d="${line}V${sy(0)}H${sx(x[0])}Z" fill="${ink}" opacity=".28"/>`
        data+=`<path d="${line}" stroke="${ink}" stroke-dasharray="${dash}" stroke-width="${p.width??2}" fill="none"/>`
        if(p.marker)data+=coords.map(([a,b],i)=>marker(a,b,i)).join('')
        if(nyquist){
            const reflected=Array.from(x,(v,i)=>`${i?'L':'M'}${sx(v)} ${sy(-y[i])}`).join('')
            data=`<path d="M80 ${sy(0)}h670 M${sx(0)} 30v300" stroke="currentColor" opacity=".45"/>
                <text x="747" y="${sy(0)-7}" text-anchor="end" class="axis">Re</text>
                <text x="${sx(0)+7}" y="42" class="axis">Im</text>
                <path d="${reflected}" fill="none" stroke="var(--green)" stroke-width="1.8" stroke-dasharray="6 4"/>
                <g transform="translate(${sx(-1)} ${sy(0)})"><path class="symbol" d="M-5 -5L5 5M-5 5L5 -5" stroke="#e25345" stroke-width="2"><title>Point critique (−1, 0)</title></path></g>`+data
        }
    }
    const probe=p.omega||logX||x.length<=20000?`data-spectrum="${bind({x,y,coords,left,right,low,high,logX,logY,w:p.omega,mirror:nyquist,theta:p.theta,radius:p.radius,edges,bins:edges?.map(sx),u:p.u,v:p.v,spatial:kind==='quiver'||p.polar||kind==='scatter'},refs)}" tabindex="0"`:''
    return `<svg role="img" ${probe} aria-label="${kind} · ${x.length} points" preserveAspectRatio="none" viewBox="80 30 670 300"><g class="axis-grid">${grid}</g>${data}</svg>${ticks}`
}

export function charts(plots:Chart[], file='', reconstructed=false, refs?:unknown[]) {
    const frequency=plots.length===3&&plots[0].logX&&plots[1].logX&&plots[2].nyquist&&!plots.some(p=>p.layout)
    const cols=frequency?2:plots.length>1?(plots.find(p=>p.layout)?.layout?.[1]??1):1
    const cameras=plots.filter(is3D).length
    const surfaces=plots.filter(p=>p.kind==='surf'||p.kind==='mesh').length
    const linkable=plots.filter(p=>!is3D(p)&&!p.nyquist&&!p.polar&&
        !['heatmap','imagesc','contour','scatter','quiver','histogram'].includes(p.kind)&&
        (p.omega||p.logX||p.x.length<=20000)).length
    const panels=plots.map((p,i)=>{
        const slot=plots.length>1?p.layout?.[2]:undefined
        const pos=frequency?(i===2?'grid-row:1/3;grid-column:2':`grid-row:${i+1};grid-column:1`):slot ? `grid-row:${Math.ceil(slot/cols)};grid-column:${1+(slot-1)%cols}` : 'grid-column:1/-1'
        const raster=['heatmap','imagesc','contour'].includes(p.kind)
        const field=p.kind==='surf'||p.kind==='mesh'
        const caption=p.nyquist?'<span class="positive">ω &gt; 0</span><span class="negative">ω &lt; 0</span><span class="critical">× &nbsp;−1 + 0i</span>':html([p.xlabel,p.ylabel].filter(Boolean).join(' · '))
        const mark=p.kind==='scatter3'||p.kind==='scatter'?'scatter':p.kind==='bar'||p.kind==='histogram'?'bar':raster?'grid':is3D(p)?p.kind as Icon:'line'
        const count=(raster?p.z!:p.x).length
        const title=html(p.title||titles[p.kind]||p.kind)
        return `<section class="plot${is3D(p)?' interactive':''}" style="${pos}" aria-labelledby="name${i}">
        <header><span class="mark ${mark}">${icon(mark)}</span><h2 id="name${i}" title="${title}">${title}</h2>
        <small>${count.toLocaleString('fr-FR')} ${p.kind==='histogram'?'classe':'point'}${count>1?'s':''}</small><div class="actions">
        ${webglEligible(p)?'<button data-action="webgl" aria-pressed="false" aria-label="Rendu WebGL 2 expérimental" title="Activer le rendu WebGL 2 expérimental">WebGL 2</button><span class="gpu-status" role="status"></span>':''}
        ${is3D(p)?button('reset','Réinitialiser la vue (0)'):''}
        ${plots.length>1?button('expand','Agrandir la figure')+button('shrink','Revenir à la galerie (Échap)'):''}</div></header>
        ${is3D(p)?`<div class="axis-tools" role="group" aria-label="Caméra et axes">
        <button data-view="iso" aria-pressed="true" title="Vue 3D initiale">3D</button>
        <button data-view="xy" aria-pressed="false" title="Dessus">XY</button>
        <button data-view="xz" aria-pressed="false" title="Face">XZ</button>
        <button data-view="yz" aria-pressed="false" title="Côté">YZ</button>
        ${button('axes','Afficher le quadrillage','Grille','aria-pressed="true"')}
        ${p.kind==='surf'||p.kind==='mesh'?button('mesh','Mode filaire','Maillage','aria-pressed="'+(p.kind==='mesh')+'"'):''}
        ${field?`<select class="tone" aria-label="Palette de la surface" title="Palette de la surface"><option value="base">Océan</option><option value="heat">Chaleur</option><option value="slate">Glacier</option></select>${button('section','Inspecter une coupe de la surface','Coupe','aria-expanded="false"')}`:''}
        ${button('pin','Fixer un point 3D (Entrée)','Repère','aria-pressed="false"')}
        ${button('remember','Mémoriser le cadrage de cette figure','')}
        ${button('restore','Rappeler le cadrage mémorisé','','disabled')}
        ${button('orientation','Régler les angles en degrés','Angles','aria-expanded="false"')}
        ${button('exportData','Exporter le sommet courant et le repère en CSV')}
        <span class="angles"></span></div>
        <div class="camera-settings" hidden>
        <label>Azimut <input type="range" min="-180" max="180" aria-label="Azimut en degrés"><span class="degrees"></span></label>
        <label>Élévation <input type="range" min="-180" max="180" aria-label="Élévation en degrés"><span class="degrees"></span></label></div>`:!raster&&(p.omega||p.logX||p.x.length<=20000)?`<div class="axis-tools" role="group" aria-label="Échelle et mesures">
        ${button('home','Rétablir les limites (0)')}${button('in','Zoom avant (+)')}${button('out','Zoom arrière (−)')}
        ${button('axes','Afficher le quadrillage','Grille','aria-pressed="true"')}
        ${button('pin','Fixer ou libérer le point A (Entrée)','Mesurer','aria-pressed="false"')}${button('units','Unités de lecture (sans conversion)','','aria-expanded="false"')}
        ${button('exportData','Exporter les échantillons visibles en CSV')}
        <span class="factor">100 %</span></div>
        <div class="units" hidden><label>X <input maxlength="12" value="${html(axisUnit(p.xlabel))}" placeholder="s"></label><label>Y <input maxlength="12" value="${html(axisUnit(p.ylabel))}" placeholder="V"></label>${linkable>1?'<label>Groupe Y <select class="y-group" title="Partager les limites Y du groupe si les unités et les échelles correspondent"><option>A</option><option>B</option><option>C</option><option value="">Aucun</option></select></label>':''}<small>Libellés seuls</small></div>`:raster&&p.kind!=='contour'?`<div class="axis-tools">${button('pin','Délimiter une zone (Entrée)','Zone','aria-pressed="false"')}${button('wholeMatrix','Sélectionner toute la matrice (A)','Tout')}${button('exportData','Exporter la matrice ou la zone en CSV','CSV')}<span role="status" class="cell-readout">Flèches pour parcourir · H max · B min</span></div>`:''}
        ${field?'<div class="slice" hidden></div>':''}
        ${is3D(p)?interactive(p,refs):`<div class="plane${raster?' matrix':''}">${raster?grid(p,refs):plane(p,refs)}</div>${caption?`<footer>${caption}</footer>`:''}`}
        </section>`
    })
    const controls=cols>1?`<div class="layout" role="group" aria-label="Disposition">${button('grid','Grille','','aria-pressed="true"')}${button('column','Colonne','','aria-pressed="false"')}</div>`:''
    return `<main class="figures">
    <div class="topbar">${icon('layers')}<h1>Figures</h1>${file?`<span class="source" title="${html(file)}">${html(file)}</span>`:''}
    <div class="actions">${controls}${linkable>1?button('follow','Suivre la même abscisse sur les courbes','Curseur X','aria-pressed="false"')+button('linkAxes','Lier le zoom horizontal des axes compatibles','Axes X','aria-pressed="false"')+button('linkY','Lier les ordonnées par groupe et unité (réglages dans Unités)','Axes Y','aria-pressed="false"'):''}${cameras>1?button('link','Synchroniser les vues 3D','Synchroniser','aria-pressed="false"'):''}
    ${surfaces>1?button('inspect','Lier les sondes des surfaces de même grille XY','Sondes','aria-pressed="false"'):''}
    ${surfaces>1?'<button data-action="difference" aria-expanded="false" title="Comparer les hauteurs de deux surfaces">Carte ΔZ</button>':''}
    ${cameras?button('help','Commandes 3D','','aria-expanded="false" aria-controls="help"'):''}</div>
    <aside id="help" hidden><strong>Commandes 3D</strong>
    <dl><dt>Rotation</dt><dd>Glisser ou flèches</dd><dt>Déplacement</dt><dd>Maj + glisser</dd>
    <dt>Zoom</dt><dd>Molette ou + / −</dd><dt>Coordonnées</dt><dd>Survol ou [ et ] pour parcourir, Entrée pour fixer A, Échap pour effacer</dd><dt>Hauteur Z</dt><dd>H pour le maximum, B pour le minimum</dd><dt>Coupe</dt><dd>Sur une surface, Maj + [ ou ] change de colonne</dd><dt>Cadrage</dt><dd>Mémoriser puis rappeler une vue depuis la barre des axes</dd>
    <dt>Réinitialiser</dt><dd>Double-clic ou 0</dd>${cameras>1?'<dt>Synchroniser</dt><dd>Lier les caméras 3D</dd>':''}</dl></aside></div>
    ${reconstructed?'<p class="notice">Aperçu des séries numériques · Styles et axes reconstitués</p>':''}
    <div class="gallery" style="--cols:${cols};--rows:${frequency?2:Math.max(...plots.map(p=>p.layout?.[0]??plots.length),1)}">${panels.join('')}</div></main>`
}
interface Machine {
    initial:string
    states:{name:string,id:string,parent:string,default?:string,value?:number}[]
    edges:{src:string,dst:string,guard:string}[]
}
function stateList(m:Machine,name:string){
    const labels=new Map(m.states.map(s=>[s.id,s.name]))
    const rows=(parent:string,initial:string,depth:number):string=>depth>8?'':'<ul>'+m.states.filter(s=>s.parent===parent).map(s=>{
        const edges=m.edges.filter(e=>e.src===s.id).map(e=>' → '+html(labels.get(e.dst)??'?')+' · '+html(e.guard||'toujours'))
        const inner=s.default?rows(s.id,s.default,depth+1):' · sortie '+s.value
        return '<li><strong>'+html(s.name)+'</strong>'+(s.id===initial?' (initial)':'')+edges.join('')+inner+'</li>'
    }).join('')+'</ul>'
    return '<details open><summary>'+html(name)+' · États et transitions · '+m.states.length+' états</summary>'+rows('',m.initial,0)+'</details>'
}
interface Block {machine?:Machine;params?:Record<string,string>;id:string;name:string;type:string;pos?:number[];ref?:string}
interface System {name:string;parameters:string[];blocks:Block[];links:{from:string;to:string;physical:boolean}[]}
function systemGraph(s:System,index:number,systems:System[]) {
    const nodes=s.blocks.map((b,i)=>{
        const [x,y,x2,y2]=b.pos??[i%5*160,Math.floor(i/5)*100,i%5*160+100,Math.floor(i/5)*100+48]
        return {...b,x,y,w:Math.max(14,x2-x),h:Math.max(14,y2-y)}
    })
    const byId=new Map(nodes.map(b=>[b.id,b]))
    const compact=s.links.some(l=>l.physical)||nodes.length>12
    const symbols:Record<string,string>={
        'Open Circuit':'○','Voltage Sensor':'V','Current Sensor':'A','Mechanical Rotational Reference':'⊥',
        'Electrical Reference':'⏚','Ideal Angular Velocity Source':'ω','Controlled Voltage Source':'±',
        'Simulink-PS Converter':'→','PS-Simulink Converter':'→','Solver Configuration':'ƒ',
        'Mechanical Translational Reference':'⊥','Thermal Reference':'⊥','Thermal Mass':'m · c','Thermal Resistance':'R th',
        'Temperature Sensor':'T','Temperature Source':'T₀','Ideal Translational Motion Sensor':'v','Translational Spring':'k','Translational Damper':'D','Mass':'m',
        'Resistor':'R','Diode':'D','N-Channel MOSFET (Ideal)':'NMOS','P-Channel MOSFET (Ideal)':'PMOS','MOSFET (Ideal, Switching)':'NMOS','Capacitor':'C','Inductor':'L','PID 1dof':'PID'
    }
    const minX=Math.min(...nodes.map(b=>b.x))-100,minY=Math.min(...nodes.map(b=>b.y))-50
    const width=Math.max(...nodes.map(b=>b.x+b.w))+100-minX,height=Math.max(...nodes.map(b=>b.y+b.h))+70-minY
    // Keep distinct physical terminals on separate tracks, including the three motor phases.
    const counts=new Map<string,number>()
    for(const link of s.links){
        if(!link.physical)continue
        for(const pin of [link.from,link.to]){
            const match=pin.match(/^(.*#[lr]conn):(\d+)$/i)
            if(match&&Number(match[2])<=64)counts.set(match[1],Math.max(counts.get(match[1])||0,Number(match[2])))
        }
    }
    const terminal=(node:typeof nodes[number],pin:string)=>{
        const key=pin.slice(0,pin.lastIndexOf(':'))
        const ports=counts.get(key)||1
        const n=Number(pin.slice(pin.lastIndexOf(':')+1))
        return node.y+node.h*(n>=1&&n<=ports?n/(ports+1):.5)
    }
    let missed=0
    const lines=s.links.map(l=>{
        const a=byId.get(l.from.split('#')[0]),b=byId.get(l.to.split('#')[0])
        if(!a||!b){missed++;return ''}
        const trace=`data-from="${html(a.id)}" data-to="${html(b.id)}"`
        if(l.physical){
            const ax=a.x+a.w/2,ay=terminal(a,l.from),bx=b.x+b.w/2,by=terminal(b,l.to)
            const middle=(ax+bx)/2
            const route=Math.abs(ax-bx)>Math.abs(ay-by)?`H${middle}V${by}H${bx}`:`V${(ay+by)/2}H${bx}V${by}`
            return `<path d="M${ax} ${ay} ${route}" ${trace} data-physical fill="none" stroke="var(--green)" stroke-width="1.5"><title>${html(l.from)} ↔ ${html(l.to)}</title></path>`
        }
        const forward=a.x+a.w<=b.x
        const x2=b.x
        const x1=a.x+a.w,y1=a.y+a.h/2
        const signs=b.params?.Inputs?.replace(/\|/g,'')||'++'
        const ports=b.type==='Sum'||b.type==='Add'?Number(signs)||signs.length:Number(b.params?.NumInputPorts||1)
        const pin=Number(l.to.split('#in:')[1]||1)
        const y2=b.y+b.h*(pin>0&&pin<=ports?pin/(ports+1):.5)
        // Route long branches below intervening blocks, keeping the return path visible.
        const between=forward&&nodes.length<180?nodes.filter(n=>n.x>x1&&n.x+n.w<x2&&n.y<=y1&&n.y+n.h>=y1):[]
        const lane=Math.max(y2,...between.map(n=>n.y+n.h+28))
        const route=!forward?`h18 V${Math.max(a.y+a.h,b.y+b.h)+36} H${x2-18} V${y2}`:
            between.length?`h20 V${lane} H${x2-22} V${y2}`:`H${(x1+x2)/2} V${y2}`
        return `<path d="M${x1} ${y1} ${route} H${x2}" ${trace} fill="none" stroke="currentColor" stroke-width="1.3" marker-end="url(#arr${index})"><title>${html(l.from)} → ${html(l.to)}</title></path>`
    }).join('')
    const blocks=nodes.map(b=>{
        const cx=b.x+b.w/2
        const target=(b.type==='SubSystem'||b.type==='ModelReference')&&b.ref?systems.findIndex(t=>t.name===(b.ref||b.name)):-1
        const p=b.params||{}
        const component=(p.SourceType||b.type).replace(/\s+/g,' ')
        const name=b.name.replace(/\s+/g,' ')
        const description=name===component?name:`${name} · ${component}`
        const short=Object.prototype.hasOwnProperty.call(symbols,component)?symbols[component]:component
        const symbol=({EnablePort:'EN',TriggerPort:'↕',AveragedBuck:'DC ↓',AveragedHBridge:'± DC',PWMBridge:'± PWM',PWMBuck:'PWM ↓',PMSM:'M 3~',DCMotor:p.MotorOutput==='current'?'M · A':'M · rad/s',ModelReference:'↗ modèle',RateTransition:'Ts',UnitDelay:'z⁻¹',ZeroOrderHold:'ZOH',DiscreteTransferFcn:'G(z)',StateSpace:'A B C D',DiscreteStateSpace:'SS(z)',PIDController:'PID',DiscretePIDController:'PID(z)',Reference:compact?short:component,Gain:'× '+(p.Gain||'1'),Sum:p.Inputs||'++',Integrator:'1/s',Inport:'IN',Outport:'OUT',Scope:'∿',Constant:p.Value||'1',SubSystem:'⊞',Step:'↱',TransferFcn:(p.Numerator||'[1]')+' / '+(p.Denominator||'[1 1]')} as Record<string,string>)[b.type]
        const glyph=typeof symbol==='string'?symbol:b.type
        const max=Math.max(1,Math.floor((b.w-4)/7))
        const text=glyph.length<=max?glyph:max<3?glyph[0]:glyph.slice(0,max-1)+'…'
        const tag=target>=0&&target!==index?`data-target="${target}" role="button" style="cursor:pointer"`:'role="img"'
        return `<g ${tag} tabindex="0" data-component="${html(description)}" data-node="${html(b.id)}" aria-label="${html(description)}"><title>${html([description,...Object.entries(p).map(([k,v])=>k+' = '+v)].join(' · '))}</title>
        <rect x="${b.x}" y="${b.y}" rx="3" width="${b.w}" height="${b.h}" fill="var(--paper)" stroke="var(--accent)" stroke-width="1.6"/>
        <text x="${cx}" y="${b.y+b.h/2+3}" text-anchor="middle" font-size="12">${html(text)}</text>
        ${compact?'':`<text x="${cx}" y="${b.y+b.h+13}" text-anchor="middle" font-size="12">${html(name.slice(0,32))}</text>`}</g>`
    }).join('')
    return `<section class="interactive system" data-inport="${s.blocks.filter(b=>b.type==='Inport').length===1}" ${index?'hidden':''}><p>${nodes.length} blocs · ${s.links.length-missed} connexions${missed?' · '+missed+' non résolues':''}</p>
    ${s.blocks.map(b=>b.machine?stateList(b.machine,b.name):'').join('')}
    <nav>${zoomTools()}${button('reset','Réinitialiser la vue')}<small>Glisser pour déplacer · Molette pour zoomer</small></nav>
    ${nodes.length?`<details class="trace-panel"><summary>Parcourir les connexions · Espace sur un bloc</summary>
    <div><input type="search" aria-label="Filtrer les blocs" placeholder="Nom, type ou identifiant">
    <select aria-label="Bloc de départ"></select>
    <select aria-label="Sens de parcours"><option value="down">Vers les sorties</option><option value="up">Vers les entrées</option></select>
    <select aria-label="Profondeur du parcours"><option value="0">Tous les niveaux de liaison</option><option value="1">Voisins directs</option><option value="2">Deux liaisons</option><option value="3">Trois liaisons</option></select>
    <select aria-label="Repartir d’un bloc atteint" class="trace-jump"></select>
    <span role="status"></span></div></details>`:''}
    <svg tabindex="0" aria-label="Schéma ${html(s.name)}" viewBox="${minX} ${minY} ${width} ${height}"><defs><marker id="arr${index}" markerWidth="6" markerHeight="6" refX="6" refY="3" orient="auto"><path d="M0 0L6 3L0 6Z" fill="currentColor"/></marker></defs>
    <g class="diagram">${lines}${blocks}</g></svg>
    <div class="component-info" role="status">Survolez un bloc ou utilisez Tab pour lire ses paramètres.</div></section>`
}
export function diagrams(systems:System[],editing=false) {
    const builder=`<section class="builder" id="builder">
        <header><span class="mark">▦</span><h2>Diagramme de blocs</h2><small id="total"></small>
        <span id="notice"></span><div class="magnify"><button id="smaller" aria-label="Réduire">−</button><button id="fit-board" title="Ajuster au panneau">Ajuster</button><button id="bigger" aria-label="Agrandir">+</button></div><button id="export-slx" title="Archive expérimentale · compatibilité externe non vérifiée">Exporter SLX</button><button id="save-model">Enregistrer</button></header>
        <div class="bar"><button id="toggle-library" aria-controls="library" aria-expanded="true">▥ &nbsp; Bibliothèque</button>
        <div class="magnify"><button id="undo" aria-label="Annuler" title="Annuler (Ctrl+Z)" disabled>↶</button><button id="redo" aria-label="Rétablir" title="Rétablir (Ctrl+Y)" disabled>↷</button></div>
        <button id="arrange" title="Réorganiser les blocs et ajuster la vue">Disposer</button>
        <button id="insert-module" title="Copier un bloc ou sous-système depuis un fichier ou la toolbox active">+ Bloc externe</button>
        <span id="guide" role="status">Ouverture du fichier…</span></div>
        <nav id="levels" aria-label="Niveaux du modèle"></nav>
        <div class="work">${library()}<div id="board"><div id="sheet"></div></div><aside id="tools"></aside></div>
    </section>`
    return `<main class="models">${editing?builder:''}
    <div class="sim-controls"><label ${editing?'hidden':''}>Système<select id="systems">${editing?'<option>Modèle</option>':''}${systems.map((s,i)=>`<option value="${i}">${html(s.name)}</option>`).join('')}</select></label>
    <label>Durée (s)<input id="duration" type="number" value="5" min="0" step="any"></label>
    <label>Pas (s)<input id="step" type="number" value="0.01" min="0" step="any"></label>
    <label id="input-label">Entrée constante<input id="input" type="number" value="1" step="any"></label>
    <label>Intégration<select id="solver"><option value="fixed">Pas fixe</option><option value="adaptive">Adaptative</option><option value="stiff">Raide · implicite</option></select></label>
    ${editing?'':'<button id="pull-params" hidden>Lire les variables</button>'}
    <button id="simulate">▶ Simuler</button>
    ${editing?'':'<button id="store-traces" hidden>Importer les sorties</button>'}</div>
    ${editing?'<div class="bindings" hidden></div>':''}
    ${systems.map((s,i)=>`<div class="bindings" hidden data-system="${i}">${(s.parameters||[]).map(name=>name.startsWith('Matrix:')?`<label>${html(name.slice(7))} · matrice<input type="text" name="${html(name)}" required maxlength="8192" placeholder="0 1; -2 -3"></label>`:/^(Coeffs|LTI):/.test(name)?`<label>${html(name.split(':')[1])} · ${name.startsWith('LTI:')?'numérateur ; dénominateur':'coefficients'}<input type="text" name="${html(name)}" required maxlength="1024" placeholder="${name.startsWith('LTI:')?'1 ; 1 1':'1 0'}"></label>`:name.startsWith('Signal:')?`<label>${html(name.slice(7))} · scénario manuel (temps:valeur)<input type="text" name="${html(name)}" required maxlength="16384" placeholder="0:0 1:0 1:1 5:1"></label>`:`<label>${html(name)}<input type="number" step="any" name="${html(name)}" required></label>`).join('')}</div>`).join('')}
    <p id="status" role="status">Simulation locale · Pas fixe${editing?' · Cliquez sur un fil pour le déconnecter.':' · Schéma en lecture seule'}</p>
    <section id="scope" hidden>
    <header><span class="mark">${icon('line')}</span><h2>Oscilloscope</h2><small id="range"></small>
    <div class="actions"><button id="stack" aria-pressed="false" title="Échelle verticale propre à chaque signal, temps et curseurs communs">Voies séparées</button><button id="stats" aria-pressed="false" aria-controls="statistics">Statistiques</button><button id="night" aria-pressed="false">Fond noir</button><button id="measure" aria-pressed="false" title="Mesurer les écarts entre deux échantillons (M)">Mesurer</button><button id="anchor" hidden>Placer A sur B</button><button id="fit">Tout voir</button><button id="dismiss" aria-label="Fermer l’oscilloscope">×</button></div></header>
    <div id="compare-bar">
    <button id="keep-run" aria-pressed="false" title="Conserver ce résultat pour le comparer au prochain calcul">Garder la référence</button>
    <button id="error-view" hidden aria-pressed="false" title="Tracer la différence signée entre le calcul et sa référence">Écart seul</button>
    <button id="peak" hidden title="Aller au plus grand écart absolu visible">Pic |Δ|</button>
    <label hidden>Référence <select id="channel-ref" title="Comparer à une voie de même unité ou à l’essai mémorisé"></select></label>
    <span id="comparison" role="status"></span>
    <label>Temps <select id="time-unit"><option value="1">s</option><option value="1000">ms</option><option value="1000000">µs</option></select></label>
    </div>
    <div id="scope-info"><span id="step-counts" hidden></span><span id="peak-reading" hidden></span>
    <button id="interval-toggle" aria-expanded="false" aria-controls="interval-panel">Bilan temporel</button>
    <button id="scope-csv" title="Exporter les signaux visibles, la référence et les écarts en CSV">${icon('exportData')} Exporter CSV</button></div>
    <div id="signals"></div><canvas id="wave" tabindex="0" aria-keyshortcuts="M R J K Shift+J Shift+K ArrowLeft ArrowRight Shift+ArrowLeft Shift+ArrowRight" aria-label="Signaux simulés. Flèches pour déplacer le curseur. Page précédente ou suivante pour avancer par dixième, Fin pour le dernier point. H et B pour le maximum et le minimum de la première voie visible. N et P pour les pics suivant et précédent. J et K pour les fronts précédent et suivant au seuil du bilan temporel, zéro par défaut. Plus et moins pour zoomer." aria-describedby="scope-help"></canvas>
    <div id="statistics" hidden tabindex="0"><table><caption>Échantillons visibles</caption>
    <thead><tr><th>Signal</th><th>Min</th><th>Max</th><th>Crête à crête</th><th>Moyenne</th><th>RMS</th></tr></thead><tbody></tbody></table></div>
    <div id="interval-panel" hidden>
    <div class="interval-scroll" tabindex="0" role="region" aria-label="Mesures pondérées par la durée">
    <table><caption></caption><thead><tr><th>Signal</th><th>Moyenne</th><th>RMS</th><th>Intégrale (y · s)</th><th>Pente (y/s)</th></tr></thead><tbody></tbody></table></div>
    <div class="interval-options">
    <label>Mesure <select id="interval-mode"><option value="summary">Moyenne et RMS</option><option value="edges">Franchissements</option><option value="cycles">Cycles et fréquence</option></select></label>
    <label hidden>Seuil <input id="interval-threshold" type="number" step="any" value="0" required aria-describedby="interval-rule"></label>
    <span id="interval-rule" hidden>Un front marque l’entrée ou la sortie de la zone strictement au-dessus du seuil.</span>
    <small>Interpolation linéaire · Temps en secondes · M pour délimiter avec A et B</small>
    <button title="Exporter les échantillons de l’intervalle en secondes">CSV de l’intervalle</button></div></div>
    <div class="readings" role="status" aria-live="polite" aria-atomic="true"><strong id="time"></strong><div id="samples"></div></div>
    <span id="scope-repeat" role="status" aria-atomic="true" style="position:absolute;width:1px;height:1px;overflow:hidden;clip-path:inset(50%)"></span>
    <p id="scope-help">R pour relire les valeurs · Cliquez pour fixer le curseur · M pour mesurer · J et K pour les fronts · N et P pour les pics · Glissez pour zoomer · Double-clic pour réinitialiser</p></section>
    ${systems.map((s,i)=>systemGraph(s,i,systems)).join('')}</main>`
}
