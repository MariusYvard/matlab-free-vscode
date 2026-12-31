import {damageBounds,normalize,surfaceKey,updateSurface} from './SurfaceFrame'
import {bindMatrix,extreme,gridLinks,sameXY,surfaceSection} from './ScientificInspection'
import {differencePanel} from './SurfaceDifference'
import {attachExport,measurements} from './Measurements'
import {bindAxes,type AxesData} from './Axes'
declare function acquireVsCodeApi():{postMessage(message:unknown):void}
const form=document.querySelector<HTMLFormElement>('#app-form')
if(form){
    const api=acquireVsCodeApi()
    for(const slider of Array.from(form.querySelectorAll<HTMLInputElement>('input[type=range]'))){
        slider.oninput=()=>{slider.nextElementSibling!.textContent=slider.value}
    }
    form.onsubmit=e=>{
        e.preventDefault()
        const id=(e.submitter as HTMLElement|null)?.dataset.actionApp
        if(!id)return
        const values:Record<string,number>=Object.create(null)
        for(const el of Array.from(form.querySelectorAll<HTMLInputElement>('[data-control]'))){
            values[el.dataset.control!]=el.type==='checkbox'?Number(el.checked):el.valueAsNumber
        }
        api.postMessage({type:'appAction',id,values})
    }
}
import { studio } from './Studio'
import { setupScope } from './Scope'
import { signalExplorer } from './SignalPath'
import { unpackPlots } from './PlotFrame'
import { charts, type Series, type Chart, surfaceTone, swatches, lineColor, limits } from './Charts'
import { drawBox, HorizontalPlane, packedEnd, clipCodes, orderCells, CloudOrder, type DepthBuffer } from './Projection'
import { createGpuLayer, type GpuLayer } from './GpuScatter'
const systems=document.querySelector<HTMLSelectElement>('#systems')
if(systems&&document.getElementById('builder'))studio(systems)
else if (systems) {
    const change=setupScope(systems)
    const select=()=>{
        change()
        document.querySelectorAll<HTMLElement>('.system').forEach((el,i)=>{el.hidden=i!==systems.selectedIndex})
    }
    select()
    systems.onchange=select
    document.querySelectorAll<SVGElement>('[data-target]').forEach(node=>{
        const open=()=>{systems.selectedIndex=Number(node.dataset.target);select()}
        node.onclick=open
        node.onkeydown=e=>{if(e.key==='Enter')open()}
    })
}

const mat=document.getElementById('mat-browser')
if(mat){
    const pagers=Array.from(mat.querySelectorAll<HTMLFormElement>('form[data-page]'))
    if(pagers.length){
        const api=acquireVsCodeApi()
        let pending:HTMLFormElement|undefined
        const disable=(state:boolean)=>pagers.forEach(p=>p.querySelectorAll('button').forEach(button=>button.disabled=state))
        for(const pager of pagers)pager.onsubmit=event=>{
            event.preventDefault()
            if(pending)return
            pending=pager
            const mode=(event.submitter as HTMLElement|null)?.dataset.import
            disable(true)
            pager.querySelector('output')!.textContent='…'
            const data=new FormData(pager)
            const origin={id:Number(pager.dataset.page),row:Number(data.get('row'))-1,col:Number(data.get('col'))-1}
            api.postMessage(mode?{type:'matImport',...origin,mode,dest:data.get('dest'),vector:data.get('vector'),productDest:data.get('productDest'),
                rows:Number(data.get('rows')),cols:Number(data.get('cols'))}:{type:'matPage',...origin})
        }
        window.addEventListener('message',({data})=>{
            if(!pending||data?.type!=='matResult'||data.id!==Number(pending.dataset.page))return
            pending.querySelector('output')!.textContent=data.status
            if(!data.imported)pending.parentElement!.querySelector('pre')!.textContent=data.preview??''
            disable(false)
            pending=undefined
        })
    }
    const search=mat.querySelector<HTMLInputElement>('#mat-search')!
    const mode=mat.querySelector<HTMLSelectElement>('#mat-mode')!
    const entries=Array.from(mat.querySelectorAll('article'),item=>({item,text:item.querySelector('h2')!.textContent!.toLowerCase()}))
    function filterMat(){
        let visible=0
        const word=search.value.toLowerCase().trim()
        for(const {item,text} of entries){
            item.hidden=!text.includes(word)||!item.dataset.mode!.includes(mode.value)
            if(!item.hidden)visible++
        }
        document.getElementById('mat-total')!.textContent=visible+' / '+entries.length+' variables'
    }
    search.oninput=mode.onchange=filterMat
    filterMat()
}

type Camera={yaw:number;pitch:number;zoom:number;tx:number;ty:number}
const home=():Camera=>({yaw:-.72,pitch:.48,zoom:1,tx:0,ty:0})
type Refresh=(chart:Chart)=>void
function bindViews(signal:AbortSignal,refs?:unknown[],refresh?:Refresh[]){
const resolve=(id:string)=>refs?refs[Number(id)] as any:JSON.parse(id)
const observe=(observer:ResizeObserver|MutationObserver,target:Element,options?:MutationObserverInit)=>{
    signal.addEventListener('abort',()=>observer.disconnect(),{once:true})
    if(observer instanceof ResizeObserver)observer.observe(target)
    else observer.observe(target,options)
}
const figures=document.querySelector<HTMLElement>('.figures')
const cameras=new Map<HTMLElement,(camera:Camera)=>void>()
const probes=gridLinks(figures?.querySelector<HTMLButtonElement>('[data-action=inspect]')??null)
// At most one shared plane per gallery, scoped to a linked session. Match
// against one anchor in linear time, never compare all pairs of surfaces.
const planes=new Map<Chart,HorizontalPlane>()
function linkGrid(){
    planes.clear()
    const anchor=probes.peers.keys().next().value
    if(!anchor||anchor.x.length<256||anchor.x.length>262144)return
    for(const peer of probes.peers.keys()){
        if(peer===anchor||!sameXY(anchor,peer))continue
        let plane=planes.get(anchor)
        if(!plane)planes.set(anchor,plane=new HorizontalPlane(anchor.x.length))
        planes.set(peer,plane)
    }
}
let linked=false
let lastCamera=home()
if(figures){
    const byName=(key:string)=>figures.querySelector<HTMLButtonElement>(`[data-action="${key}"]`)
    const bounds=byName('linkAxes')
    const difference=byName('difference')
    let removePanel:(()=>void)|undefined
    if(difference)difference.onclick=()=>{
        if(removePanel){removePanel();removePanel=undefined}
        else removePanel=differencePanel(figures,probes.peers)
        difference.setAttribute('aria-expanded',String(!!removePanel))
    }
    if(bounds)bounds.onclick=()=>{
        const active=figures.classList.toggle('linked-axes')
        bounds.setAttribute('aria-pressed',String(active))
        if(active)figures.querySelector('svg[data-spectrum]')?.dispatchEvent(new Event('publish-x'))
    }
    const vertical=byName('linkY')
    if(vertical)vertical.onclick=()=>{
        const active=figures.classList.toggle('linked-y')
        vertical.setAttribute('aria-pressed',String(active))
        if(active)figures.querySelector('svg[data-spectrum]')?.dispatchEvent(new Event('publish-y'))
    }
    const follow=byName('follow')
    if(follow)follow.onclick=()=>{
        const active=follow.getAttribute('aria-pressed')!=='true'
        follow.setAttribute('aria-pressed',String(active))
        figures.classList.toggle('linked-x',active)
        if(!active)figures.dispatchEvent(new CustomEvent('follow-x'))
    }
    // SVG curves fill the panel. Keep markers circular when the aspect ratio changes.
    const sizeMarkers=new ResizeObserver(entries=>{
        for(const {target,contentRect:{width,height}} of entries){
            if(!width||!height)continue
            const svg=target as SVGSVGElement
            svg.style.setProperty('--marker-size',`scale(${670/width},${300/height})`)
        }
    })
    signal.addEventListener('abort',()=>sizeMarkers.disconnect(),{once:true})
    figures.querySelectorAll('.plane svg').forEach(svg=>sizeMarkers.observe(svg))
    const plots=Array.from(figures.querySelectorAll<HTMLElement>('.plot'))
    const grid=byName('grid'),column=byName('column'),link=byName('link'),help=byName('help')
    const aside=document.querySelector<HTMLElement>('#help')!
    const gallery=figures.querySelector<HTMLElement>('.gallery')!
    const cols=Number(gallery.style.getPropertyValue('--cols'))
    const responsive=()=>figures.classList.toggle('stack',cols>1&&figures.clientWidth<cols*370)
    if(cols>1){
        observe(new ResizeObserver(responsive),figures)
        responsive()
    }
    for(const button of [grid,column])if(button)button.onclick=()=>{
        figures.classList.toggle('column',button===column)
        grid!.setAttribute('aria-pressed',String(button===grid))
        column!.setAttribute('aria-pressed',String(button===column))
    }
    function closeHelp(){
        aside.hidden=true
        help?.setAttribute('aria-expanded','false')
    }
    if(help)help.onclick=()=>{
        aside.hidden=!aside.hidden
        help.setAttribute('aria-expanded',String(!aside.hidden))
    }
    document.addEventListener('pointerdown',e=>{
        if(!help?.contains(e.target as Node)&&!aside.contains(e.target as Node))closeHelp()
    },{signal})
    if(link)link.onclick=()=>{
        linked=!linked
        link.setAttribute('aria-pressed',String(linked))
        if(linked){
            linkGrid()
            cameras.forEach(apply=>apply(lastCamera))
        }else planes.clear()
    }
    let previous:HTMLButtonElement|undefined,scroll=0
    const restore=()=>{
        figures.classList.remove('solo')
        plots.forEach(p=>p.hidden=false)
        previous?.focus({preventScroll:true})
        previous=undefined
        window.scrollTo(0,scroll)
    }
    for(const plot of plots){
        const expand=plot.querySelector<HTMLButtonElement>('[data-action=expand]')
        const shrink=plot.querySelector<HTMLButtonElement>('[data-action=shrink]')
        if(!expand||!shrink)continue
        expand.onclick=()=>{
            previous=expand
            scroll=window.scrollY
            figures.classList.add('solo')
            plots.forEach(p=>p.hidden=p!==plot)
            window.scrollTo(0,0)
            const target=plot.querySelector('canvas')||shrink
            target.focus({preventScroll:true})
        }
        shrink.onclick=restore
    }
    document.addEventListener('keydown',e=>{
        if(e.key!=='Escape')return
        if(!aside.hidden){closeHelp();help?.focus()}
        else if(previous)restore()
    },{signal})
}

type Point={x:number;y:number;depth:number;z:number}
// A 24 CSS pixel grid covers the probe diameter. Build it on demand
// for dense scenes, never on a camera change without pointer inspection.
const probeRadius=12
const cellSize=2*probeRadius
type ProbeGrid={heads:Int32Array;next:Int32Array;cols:number;rows:number}
function indexPoints(points:Point[],w:number,h:number,previous?:ProbeGrid):ProbeGrid|undefined{
    const cols=Math.floor(w/cellSize)+3,rows=Math.floor(h/cellSize)+3
    if(points.length<2048||rows*cols>points.length*2)return
    const heads=previous?.heads.length===cols*rows?previous.heads:new Int32Array(cols*rows)
    const next=previous?.next.length===points.length?previous.next:new Int32Array(points.length)
    heads.fill(-1)
    // Keep an extra cell at each edge for centres just outside the canvas.
    for(let i=points.length-1;i>=0;i--){
        const p=points[i],x=Math.floor(p.x/cellSize)+1,y=Math.floor(p.y/cellSize)+1
        if(!(x>=0&&x<cols&&y>=0&&y<rows))continue
        const key=y*cols+x
        next[i]=heads[key]
        heads[key]=i
    }
    return {heads,next,cols,rows}
}
function nearestPoint(points:Point[],x:number,y:number,grid?:ProbeGrid){
    let distance=probeRadius**2,index=-1
    const visit=(i:number)=>{
        const p=points[i],d=(p.x-x)**2+(p.y-y)**2
        if(d<distance||(d===distance&&index>=0&&(p.depth<points[index].depth||
            (p.depth===points[index].depth&&i<index)))){
            index=i;distance=d
        }
    }
    if(!grid){
        for(let i=0;i<points.length;i++)visit(i)
    }else{
        const {heads,next,cols,rows}=grid
        const lowX=Math.max(0,Math.floor((x-probeRadius)/cellSize)+1)
        const highX=Math.min(cols-1,Math.floor((x+probeRadius)/cellSize)+1)
        const lowY=Math.max(0,Math.floor((y-probeRadius)/cellSize)+1)
        const highY=Math.min(rows-1,Math.floor((y+probeRadius)/cellSize)+1)
        for(let r=lowY;r<=highY;r++)for(let c=lowX;c<=highX;c++){
            for(let i=heads[r*cols+c];i!==-1;i=next[i])visit(i)
        }
    }
    return index
}
const shade=(z:number)=>swatches[Math.round((z+.5)*255)]
const fmt=(n:number,digits=4)=>String(+n.toPrecision(digits))

let patchLayer:CanvasRenderingContext2D|null=null
type Face={k:number;color:string;depth:number}
type Legend={height:number;lo:number;hi:number;tone:ReturnType<typeof surfaceTone>;gradient:CanvasGradient;labels:string[]}
type Geometry={legend?:Legend;edits?:number[];recolor?:boolean;orientation?:[number,number];track?:Float64Array;faces:Face[];order?:DepthBuffer<Face>;cloud?:CloudOrder;visible:Face[];codes?:Uint8Array;gpu?:GpuLayer;fallback?:()=>void;projectProbe?:()=>void}
function render(c:CanvasRenderingContext2D,model:Chart,xyz:Series[],camera:Camera,points:Point[],geometry:Geometry,range:number[],w:number,h:number) {
    const canvas=c.canvas
    geometry.projectProbe=undefined
    if(!w||!h)return []
    const ratio=Math.min(Math.max(1,window.devicePixelRatio),4096/Math.max(w,h))
    const width=Math.round(w*ratio),height=Math.round(h*ratio)
    if(canvas.width!==width||canvas.height!==height){canvas.width=width;canvas.height=height}
    c.setTransform(width/w,0,0,height/h,0,0)
    const style=getComputedStyle(canvas)
    const css=(key:string)=>style.getPropertyValue('--'+key).trim()
    const {yaw,pitch,tx,ty,zoom}=camera
    const co=Math.cos(yaw),si=Math.sin(yaw),cp=Math.cos(pitch),sp=Math.sin(pitch)
    const tone=surfaceTone(canvas.dataset.tone)
    const colored=model.kind!=='plot3'
    const legend=colored&&w>=315&&range[0]!==range[1]
    const room=w-(legend?66:0)
    const span=Math.abs(si)+Math.abs(co)
    // Keep the entire projected box in frame, even when the editor changes size.
    const zScale=.78
    const unit=zoom*Math.min((room-16)/span,(h-24)/(Math.abs(sp)*span+Math.abs(cp)*zScale))
    const cx=room/2+tx*w,cy=h/2+ty*h
    const project=(x:number,y:number,z:number)=>{
        const d=si*x+co*y
        return {x:cx+(co*x-si*y)*unit,y:cy-(sp*d+cp*z*zScale)*unit,depth:cp*d-sp*z*zScale,z}
    }
    // Clipping the path itself can change edge antialiasing. Rasterize
    // unclipped in the same coordinate system, then copy integer pixels.
    // Share one temporary layer (at most 6 MiB of RGBA) across the gallery.
    const target=c
    let damaged=geometry.edits&&width===w&&height===h&&w*h<=1572864&&points.length===model.x.length
        ?damageBounds(geometry.edits,points,model.rows!,model.cols!,i=>project(xyz[0][i],xyz[1][i],xyz[2][i]),w,h)
        :undefined
    geometry.edits=undefined
    if(damaged){
        patchLayer??=document.createElement('canvas').getContext('2d')
        if(!patchLayer||patchLayer.isContextLost?.()||target.isContextLost?.())damaged=undefined
        else{
            c=patchLayer
            if(c.canvas.width!==w||c.canvas.height!==h){c.canvas.width=w;c.canvas.height=h}
        }
    }
    c.clearRect(0,0,w,h)
    c.lineJoin=c.lineCap='round'
    c.strokeStyle=style.color
    c.lineWidth=.85
    const view={co,si,cp,sp,cx,cy,unit,zScale}
    drawBox(c,view,canvas.dataset.grid!=='off')
    // At home the whole bounding box fits. While zoomed/panned allow for
    // the largest marker radius (4 CSS px) and a rasterization fringe.
    // Keep continuous paths intact: even offscreen joins can affect the
    // rasterizer's antialiasing and the dash phase of later segments.
    const radius=Math.min(4,2.4*Math.sqrt(zoom))
    let rendered=false
    if(geometry.gpu){
        try{rendered=geometry.gpu.draw(c,{w,h,cx,cy,unit,radius,co,si,cp,sp,zScale,paper:css('paper')})}
        catch{rendered=false}
        if(!rendered)geometry.fallback?.()
    }
    // WebGL already projects all vertices. Only repeat that work on the CPU
    // when the pointer first requests a probe for this camera. Use the
    // original doubles for both the probe and the immediate Canvas fallback.
    const projectAll=()=>{
        const [xs,ys,zs]=xyz,n=xs.length
        if(points.length!==n){
            for(let i=0;i<n;i++)points[i]=project(xs[i],ys[i],zs[i])
            return
        }
        const plane=planes.get(model)
        if(plane){
            plane.rotate(xs,ys,yaw,co,si,{view,z:zs,points})
            return
        }
        // Keep the vertex loop monomorphic during gestures. Preserve the
        // order of floating-point operations used by project() and probes.
        for(let i=0;i<n;i++){
            const x=xs[i],y=ys[i],z=zs[i],d=si*x+co*y,p=points[i]
            p.x=cx+(co*x-si*y)*unit
            p.y=cy-(sp*d+cp*z*zScale)*unit
            p.depth=cp*d-sp*z*zScale
            p.z=z
        }
    }
    if(rendered||model.kind==='plot3')geometry.projectProbe=projectAll
    else projectAll()
    const codes=!rendered&&model.kind!=='plot3'&&(zoom>1||tx||ty)
        ?clipCodes(points,w,h,4+2/ratio,geometry.codes??=new Uint8Array(points.length))
        :undefined
    if(model.kind==='scatter3'){
        if(!rendered){
            const visible=(geometry.cloud??=new CloudOrder()).paint(points,codes)
            for(const {k} of visible){
                const p=points[k]
                c.beginPath();c.arc(p.x,p.y,radius,0,Math.PI*2);c.fillStyle=shade(p.z);c.fill()
            }
        }
    }else if(model.kind==='plot3'){
        c.beginPath()
        c.strokeStyle=lineColor(model.style||'',model.color)??css('accent');c.lineWidth=2.35
        if(model.style?.includes('-.'))c.setLineDash([9,4,2,4])
        else if(model.style?.includes('--'))c.setLineDash([9,5])
        else if(model.style?.includes(':'))c.setLineDash([2,4])
        // Bound rasterizer work on self-intersecting solid paths. Round caps
        // meet at the shared vertex. Keep the dash phase of patterned lines.
        // Keep only XY in a reusable flat array during rotation. A depth
        // sort and one JS object per sample are unnecessary for a polyline.
        // Materialize the exact probe vertices on demand, even if simplified.
        const [xs,ys,zs]=xyz,n=xs.length
        const xy=geometry.track??=new Float64Array(2*n)
        for(let i=0;i<n;i++){
            const x=xs[i],y=ys[i]
            xy[i*2]=cx+(co*x-si*y)*unit
            xy[i*2+1]=cy-(sp*(si*x+co*y)+cp*zs[i]*zScale)*unit
        }
        const split=n>512&&!c.getLineDash().length,tolerance=.18/Math.max(1,ratio)
        if(n)c.moveTo(xy[0],xy[1])
        let segments=0
        for(let i=0;i+1<n;){
            i=split?packedEnd(xy,i,tolerance):i+1
            const x=xy[2*i],y=xy[2*i+1]
            c.lineTo(x,y)
            if(split&&++segments%128===0&&i+1<n){
                c.stroke()
                c.beginPath()
                c.moveTo(x,y)
            }
        }
        c.stroke();c.setLineDash([])
        if(n===1){
            c.beginPath();c.arc(xy[0],xy[1],3,0,Math.PI*2);c.fillStyle=c.strokeStyle;c.fill()
        }
    }else if(!rendered){
        const {faces,visible}=geometry
        const r=model.rows!,cols=model.cols!
        const mesh=canvas.dataset.mesh==='true',paper=css('paper')
        if(!faces.length||geometry.recolor){
            const z=xyz[2]
            const color=(k:number)=>tone.canvas[Math.round(((z[k]+z[k+1]+z[k+r+1]+z[k+r])/4+.5)*255)]
            if(faces.length){
                for(const item of faces)item.color=color(item.k)
            }else{
                for(let j=0;j<cols-1;j++)for(let i=0;i<r-1;i++){
                    const k=i+j*r
                    faces.push({k,color:color(k),depth:0})
                }
            }
            geometry.recolor=false
        }
        // Orthographic zoom and pan preserve depth. Filter the sorted faces
        // without sorting again. Break ties by cell index across rotations.
        const last=geometry.orientation
        if(!last||last[0]!==yaw||last[1]!==pitch){
            let lo=Infinity,hi=-Infinity
            for(let i=0;i<faces.length;i++){
                const item=faces[i],k=item.k
                const depth=item.depth=points[k].depth+points[k+1].depth+points[k+r+1].depth+points[k+r].depth
                lo=Math.min(lo,depth);hi=Math.max(hi,depth)
            }
            geometry.order=orderCells(faces,geometry.order,true,lo,hi)
            geometry.orientation=[yaw,pitch]
        }
        const sorted=geometry.order?.sorted??faces
        if(codes){
            visible.length=0
            for(const item of sorted){
                const k=item.k
                if(!(codes[k]&codes[k+1]&codes[k+r+1]&codes[k+r]))visible.push(item)
            }
        }
        const ordered=codes?visible:sorted
        c.lineWidth=mesh?1.05:.65
        if(mesh)c.fillStyle=paper
        else c.strokeStyle='rgba(12,40,78,.32)'
        let painted:string|undefined
        for(const {k,color} of ordered){
            const a=points[k],b=points[k+1],d=points[k+r],e=points[k+r+1]
            if(damaged&&(Math.min(a.x,b.x,d.x,e.x)>damaged.right+3||Math.max(a.x,b.x,d.x,e.x)<damaged.left-3||
                Math.min(a.y,b.y,d.y,e.y)>damaged.bottom+3||Math.max(a.y,b.y,d.y,e.y)<damaged.top-3))continue
            c.beginPath();c.moveTo(a.x,a.y);c.lineTo(b.x,b.y);c.lineTo(e.x,e.y);c.lineTo(d.x,d.y);c.closePath()
            if(painted!==color){
                if(mesh)c.strokeStyle=color
                else c.fillStyle=color
                painted=color
            }
            c.fill();c.stroke()
        }
    }
    c.font='600 11px system-ui'
    c.textAlign='center';c.textBaseline='middle'
    if(zoom>1||tx||ty){
        c.fillStyle=css('paper')
        c.globalAlpha=.92
        c.beginPath();c.roundRect(6,h-76,76,70,10);c.fill()
        if(legend){c.beginPath();c.roundRect(w-76,h*.23,76,h*.54,10);c.fill()}
        c.globalAlpha=1
    }
    const axisColors=['#e46457',css('green'),css('accent')]
    for(const [i,p] of [project(1,0,0),project(0,1,0),project(0,0,1)].entries()){
        const dx=(p.x-cx)/unit*21,dy=(p.y-cy)/unit*21
        c.strokeStyle=c.fillStyle=axisColors[i];c.lineWidth=1.6
        c.beginPath();c.moveTo(44,h-39);c.lineTo(44+dx,h-39+dy);c.stroke()
        if(Math.hypot(dx,dy)>6)c.fillText('XYZ'[i],44+dx*1.52,h-39+dy*1.52)
    }
    if(legend){
        const [lo,hi]=range
        const x=w-68,len=Math.min(160,h*.46),top=(h-len)/2
        let key=geometry.legend
        if(!key||key.height!==h||key.lo!==lo||key.hi!==hi||key.tone!==tone){
            const gradient=c.createLinearGradient(0,top+len,0,top)
            tone.steps.forEach((color,i)=>gradient.addColorStop(i/(tone.steps.length-1),color))
            const labels=Array.from({length:5},(_,i)=>fmt(hi-(hi-lo)*i/4,3))
            geometry.legend=key={height:h,lo,hi,tone,gradient,labels}
        }
        c.fillStyle=key.gradient;c.beginPath();c.roundRect(x,top,8,len,4);c.fill()
        c.fillStyle=style.color;c.textAlign='left';c.font='11px system-ui'
        for(let i=0;i<=4;i++)c.fillText(key.labels[i],x+14,top+len*i/4,50)
    }
    if(damaged){
        const {left,top,right,bottom}=damaged
        const dx=right-left,dy=bottom-top
        target.clearRect(left,top,dx,dy)
        target.drawImage(c.canvas,left,top,dx,dy,left,top,dx,dy)
    }
    return points
}

// Paint linked cameras together, then publish their DOM changes. Reading a
// canvas after changing a sibling's caption would force a synchronous layout.
// Swap the two queues so a request from a callback targets the next frame.
type ViewUpdate=()=>void
let pending=new Map<ViewUpdate,ViewUpdate>(),painting=new Map<ViewUpdate,ViewUpdate>()
let animation=0
function flush(){
    animation=0
    if(signal.aborted)return
    const batch=pending
    pending=painting
    painting=batch
    try{
        for(const paint of batch.keys())paint()
        for(const publish of batch.values())publish()
    }finally{batch.clear()}
}
signal.addEventListener('abort',()=>{cancelAnimationFrame(animation);pending.clear()},{once:true})

for (const host of Array.from(document.querySelectorAll<HTMLElement>('.interactive'))) {
    const el=host.querySelector<HTMLElement>('canvas,svg[tabindex]')!
    const canvas=el instanceof HTMLCanvasElement ? el : undefined
    const model:Chart|undefined=canvas && resolve(canvas.dataset.plot!)
    const ctx=canvas?.getContext('2d')
    const diagram=host.querySelector<SVGGElement>('.diagram')
    const info=host.querySelector<HTMLElement>('.component-info')
    if(diagram && info){
        signalExplorer(host,diagram)
        const describe=(event:Event)=>{
            const block=(event.target as Element).closest<SVGGElement>('[data-component]')
            if(block)info.textContent=block.querySelector('title')?.textContent||block.dataset.component!
        }
        diagram.addEventListener('pointerover',describe)
        diagram.addEventListener('focusin',describe)
    }
    const view=host.querySelector<SVGSVGElement>('svg[tabindex]')?.viewBox.baseVal
    const range=model?limits(model.z!):[0,0] as [number,number]
    // A hidden tab may never be opened. Delay normalization until its first
    // projection and retain the same arrays for navigation and precise probes.
    let normalized:Series[]|undefined
    const coordinates3D=()=>normalized??=[normalize(model!.x),normalize(model!.y),normalize(model!.z!,range)]
    const geometry:Geometry={faces:[],visible:[]}
    const probe=host.querySelector<HTMLElement>('.probe')
    const marker=host.querySelector<HTMLElement>('.marker')
    const counter=host.querySelector('output')!
    let camera=home(),points:Point[]=[]
    let anchorIndex=-1,keyboardPoint=0
    const surface=model?.kind==='surf'||model?.kind==='mesh'
    let section:ReturnType<typeof surfaceSection>|undefined
    const anchor=document.createElement('i')
    anchor.className='datum'
    anchor.hidden=true
    const note=document.createElement('div')
    note.className='point-readout'
    note.setAttribute('role','status')
    note.hidden=true
    const pin=host.querySelector<HTMLButtonElement>('[data-action=pin]')
    function coordinates(index:number){
        return [model!.x,model!.y,model!.z!].map(a=>a[index])
    }
    function placeAnchor(){
        if(anchorIndex<0||!canvas)return
        geometry.projectProbe?.()
        geometry.projectProbe=undefined
        const p=points[anchorIndex]
        anchor.hidden=!p||p.x<0||p.y<0||p.x>drawnWidth||p.y>drawnHeight
        if(!anchor.hidden){
            anchor.style.left=p.x+'px';anchor.style.top=p.y+'px'
        }
        const text='A  ·  '+coordinates(anchorIndex).map((v,i)=>'XYZ'[i]+' '+fmt(v,6)).join('    ')+(anchor.hidden?' · hors vue':'')
        if(note.textContent!==text)note.textContent=text
    }
    function pinPoint(){
        if(!model||!pin||!model.x.length)return
        anchorIndex=anchorIndex<0?keyboardPoint:-1
        pin.setAttribute('aria-pressed',String(anchorIndex>=0))
        note.hidden=anchor.hidden=anchorIndex<0
        if(probe)probe.hidden=true
        lastProbe=-1
        placeAnchor()
    }
    let describeCamera:(()=>void)|undefined
    let probeGrid:ProbeGrid|undefined,probeCount=0,lastProbe=-1
    let drawnWidth=-1,drawnHeight=-1,drawnRatio=0
    function request(){
        if(probe&&!probe.hidden)probe.hidden=true
        if(pending.has(draw)||signal.aborted)return
        pending.set(draw,publish)
        if(!animation)animation=requestAnimationFrame(flush)
    }
    function update(){
        request()
        if(!canvas)return
        Object.assign(lastCamera,camera)
        if(linked)cameras.forEach((apply,other)=>{if(host!==other)apply(camera)})
    }
    function publish(){
        if(signal.aborted)return
        const caption=Math.round(camera.zoom*100)+' %'
        if(counter.value!==caption)counter.value=caption
        describeCamera?.()
        placeAnchor()
    }
    function draw(){
        if(signal.aborted)return
        if(diagram && view){
            const {tx,ty,zoom}=camera
            const x=view.x+view.width/2,y=view.y+view.height/2
            diagram.setAttribute('transform',`translate(${x+tx} ${y+ty}) scale(${zoom}) translate(${-x} ${-y})`)
        }else if(ctx&&model){
            probeCount=0
            lastProbe=-1
            drawnWidth=ctx.canvas.clientWidth
            drawnHeight=ctx.canvas.clientHeight
            drawnRatio=window.devicePixelRatio
            points=render(ctx,model,coordinates3D(),camera,points,geometry,range,drawnWidth,drawnHeight)
        }
    }
    if(canvas){
        if(pin){
            canvas.parentElement!.append(anchor,note)
            probe?.setAttribute('role','status')
            pin.onclick=()=>{pinPoint();canvas.focus({preventScroll:true})}
        }
        let saved:Camera|undefined
        const save=host.querySelector<HTMLButtonElement>('[data-action=remember]')!
        const restore=host.querySelector<HTMLButtonElement>('[data-action=restore]')!
        save.onclick=()=>{
            saved={...camera}
            restore.disabled=false
            restore.title='Rappeler · '+angles.textContent+' · '+Math.round(camera.zoom*100)+' %'
            restore.setAttribute('aria-label',restore.title)
        }
        restore.onclick=()=>{if(saved){camera={...saved};update()}}
        const presets:Record<string,[number,number]>={iso:[home().yaw,home().pitch],xy:[0,Math.PI/2],xz:[0,0],yz:[-Math.PI/2,0]}
        const viewButtons=Array.from(host.querySelectorAll<HTMLButtonElement>('[data-view]'))
        for(const btn of viewButtons){
            btn.onclick=()=>{
                const [yaw,pitch]=presets[btn.dataset.view!]
                camera={...home(),yaw,pitch}
                update()
            }
        }
        canvas.dataset.mesh=String(model?.kind==='mesh')
        if(surface&&model){
            const tones=host.querySelector<HTMLSelectElement>('.tone')!
            tones.onchange=()=>{
                canvas.dataset.tone=tones.value
                geometry.recolor=true
                request()
            }
            const cut=host.querySelector<HTMLButtonElement>('[data-action=section]')!
            const panel=host.querySelector<HTMLElement>('.slice')!
            cut.onclick=()=>{
                panel.hidden=!panel.hidden
                cut.setAttribute('aria-expanded',String(!panel.hidden))
                if(panel.hidden)return
                section??=surfaceSection(host,model,selectPoint)
                section(keyboardPoint)
            }
            probes.peers.set(model,showPoint)
            // Shape and controls still match. Any axis may have changed.
            // Keep the face topology but update all dependent geometry.
            refresh?.push(next=>{
                // Navigation is transient. A fresh command always returns to
                // the default view, even between a key press and its RAF.
                if(drag&&canvas.hasPointerCapture(drag.id))canvas.releasePointerCapture(drag.id)
                drag=undefined
                if(probe)probe.hidden=true
                keyboardPoint=0;lastProbe=-1
                const reset=home()
                const moved=pending.delete(draw)||camera.yaw!==reset.yaw||camera.pitch!==reset.pitch||
                    camera.tx!==0||camera.ty!==0||camera.zoom!==1
                camera=reset;lastCamera={...reset}
                const {changed,heights,smallEdit}=updateSurface(model,next,normalized,range,host)
                if(!changed&&!moved)return
                if(changed){
                    geometry.orientation=undefined
                    planes.clear()
                }
                if(heights)geometry.recolor=true
                if(smallEdit&&!moved&&!geometry.gpu&&drawnRatio===1&&window.devicePixelRatio===1&&
                    drawnWidth===canvas.clientWidth&&drawnHeight===canvas.clientHeight)geometry.edits=smallEdit
                publish()
                draw()
            })
        }
        for(const btn of Array.from(host.querySelectorAll<HTMLButtonElement>('.axis-tools [data-action]'))){
            if(btn.dataset.action!=='axes'&&btn.dataset.action!=='mesh')continue
            btn.onclick=()=>{
                const enabled=btn.getAttribute('aria-pressed')!=='true'
                btn.setAttribute('aria-pressed',String(enabled))
                if(btn.dataset.action==='axes')canvas.dataset.grid=enabled?'on':'off'
                else if(btn.dataset.action==='mesh')canvas.dataset.mesh=String(enabled)
                request()
            }
        }
        const angles=host.querySelector<HTMLElement>('.angles')!
        const angleText=document.createTextNode('')
        angles.replaceChildren(angleText)
        const orient=host.querySelector<HTMLButtonElement>('[data-action=orientation]')!
        const drawer=host.querySelector<HTMLElement>('.camera-settings')!
        const sliders=Array.from(drawer.querySelectorAll('input'))
        orient.onclick=()=>{
            drawer.hidden=!drawer.hidden
            orient.setAttribute('aria-expanded',String(!drawer.hidden))
            if(!drawer.hidden){
                describedYaw=NaN
                describe()
                sliders[0].focus()
            }
        }
        sliders.forEach((s,i)=>s.oninput=()=>{
            camera[i?'pitch':'yaw']=s.valueAsNumber*Math.PI/180
            update()
        })
        host.querySelector<HTMLButtonElement>('[data-action=exportData]')!.onclick=()=>{
            const rows=anchorIndex<0?[keyboardPoint]:[anchorIndex,keyboardPoint]
            measurements('sommets',['Sommet (indice 1)','X','Y','Z','Azimut (°)','Élévation (°)'],
                rows.map(i=>[i+1,...coordinates(i),camera.yaw*180/Math.PI,camera.pitch*180/Math.PI]))
        }
        let describedYaw=NaN,describedPitch=NaN
        const describe=()=>{
            if(camera.yaw===describedYaw&&camera.pitch===describedPitch)return
            describedYaw=camera.yaw;describedPitch=camera.pitch
            const yaw=Math.atan2(Math.sin(camera.yaw),Math.cos(camera.yaw))
            const pitch=Math.atan2(Math.sin(camera.pitch),Math.cos(camera.pitch))
            if(!drawer.hidden)sliders.forEach((s,i)=>{
                const value=String(Math.round((i?pitch:yaw)*180/Math.PI))
                if(s.value!==value)s.value=value
                if(s.nextElementSibling!.textContent!==value+'°'){
                    s.nextElementSibling!.textContent=value+'°'
                    s.setAttribute('aria-valuetext',value+' degrés')
                }
            })
            const caption=`Az ${Math.round(yaw*180/Math.PI)}° · Él ${Math.round(pitch*180/Math.PI)}°`
            if(angleText.data!==caption)angleText.data=caption
            for(const btn of viewButtons){
                const [a,b]=presets[btn.dataset.view!]
                const active=String(Math.abs(yaw-a)+Math.abs(pitch-b)<1e-6)
                if(btn.getAttribute('aria-pressed')!==active)btn.setAttribute('aria-pressed',active)
            }
        }
        describeCamera=describe
        const toggle=host.querySelector<HTMLButtonElement>('[data-action=webgl]')
        if(toggle&&model){
            const status=host.querySelector<HTMLElement>('.gpu-status')!
            const caption=()=>{
                toggle.setAttribute('aria-pressed',String(!!geometry.gpu))
                toggle.textContent='WebGL 2'
                toggle.title=geometry.gpu?'Revenir au rendu Canvas':'Activer le rendu WebGL 2 expérimental'
                status.textContent=geometry.gpu?'Rendu WebGL 2 activé':'Rendu Canvas activé'
            }
            const close=()=>{
                geometry.gpu?.dispose()
                geometry.gpu=undefined
            }
            geometry.fallback=()=>{
                close()
                caption()
                toggle.textContent='Canvas'
                toggle.title=status.textContent='WebGL 2 indisponible. Rendu Canvas actif. Réessayer WebGL 2.'
            }
            toggle.onclick=()=>{
                if(geometry.gpu)close()
                else{
                    geometry.gpu=createGpuLayer(model,coordinates3D(),()=>{geometry.fallback!();request()})
                    if(!geometry.gpu){geometry.fallback!();return}
                }
                caption()
                request()
            }
            signal.addEventListener('abort',close,{once:true})
        }
        cameras.set(host,next=>{
            if(camera.yaw===next.yaw&&camera.pitch===next.pitch&&camera.zoom===next.zoom&&
               camera.tx===next.tx&&camera.ty===next.ty)return
            Object.assign(camera,next)
            request()
        })
        observe(new ResizeObserver(()=>{
            if(drawnWidth!==canvas.clientWidth||drawnHeight!==canvas.clientHeight||
               drawnRatio!==window.devicePixelRatio)request()
        }),canvas)
        observe(new MutationObserver(request),document.body,{attributes:true,attributeFilter:['class','style']})
    }
    function action(name:string) {
        if(name==='reset')camera=home()
        else camera.zoom=Math.max(.15,Math.min(16,camera.zoom*(name==='in'?1.18:1/1.18)))
        update()
    }
    host.querySelectorAll<HTMLButtonElement>('[data-action=in],[data-action=out],[data-action=reset]').forEach(btn=>{
        btn.onclick=()=>action(btn.dataset.action!)
    })
    function inspect(x:number,y:number){
        if(!probe||!model||!canvas)return
        geometry.projectProbe?.()
        geometry.projectProbe=undefined
        // A single hover never needs to pay for a spatial index.
        if(++probeCount===2)probeGrid=indexPoints(points,drawnWidth,drawnHeight,probeGrid)
        const index=nearestPoint(points,x,y,probeCount>1?probeGrid:undefined)
        selectPoint(index)
    }
    function selectPoint(index:number){
        if(surface&&model)probes.publish(model,index)
        showPoint(index)
    }
    function showPoint(index:number,dz?:number){
        if(!probe||!model)return
        if(index===lastProbe&&!probe.hidden&&dz===undefined&&probe.dataset.delta===undefined)return
        if(dz===undefined)delete probe.dataset.delta
        else probe.dataset.delta=''
        lastProbe=index
        probe.hidden=index<0
        if(index<0)return
        geometry.projectProbe?.()
        geometry.projectProbe=undefined
        const p=points[index]
        if(!p){probe.hidden=true;return}
        keyboardPoint=index
        section?.(index)
        const values=coordinates(index),a=anchorIndex>=0?coordinates(anchorIndex):undefined
        const cell=surface?'L '+(index%model.rows!+1)+' · C '+(Math.floor(index/model.rows!)+1)+(dz===undefined?'':' · ΔZ source '+fmt(dz,6))+'\n':''
        probe.textContent=cell+values.map((v,i)=>'XYZ'[i]+'   '+fmt(v,6)+(a?'    Δ'+ 'XYZ'[i]+' '+fmt(v-a[i],6):'')).join('\n')
        // Read both dimensions together before moving the tooltip and dot.
        const width=probe.offsetWidth,height=probe.offsetHeight
        const left=Math.min(drawnWidth-width-2,p.x+16+width>drawnWidth?p.x-16-width:p.x+16)
        probe.style.left=Math.max(2,left)+'px'
        probe.style.top=Math.max(2,Math.min(drawnHeight-height-2,p.y-25))+'px'
        if(marker){marker.style.left=p.x+'px';marker.style.top=p.y+'px'}
    }
    function pan(dx:number,dy:number){
        const scale=view?Math.max(view.width/el.clientWidth,view.height/el.clientHeight):1
        camera.tx+=dx*scale/(canvas?canvas.clientWidth:1)
        camera.ty+=dy*scale/(canvas?canvas.clientHeight:1)
    }
    let drag:{id:number;x:number;y:number}|undefined
    el.onpointerdown=e=>{
        if(e.button!==0||drag)return
        if((e.target as Element).closest('[data-target]'))return
        if(diagram&&host.querySelector('.trace-panel[open]')&&(e.target as Element).closest('[data-node]'))return
        if(probe)probe.hidden=true
        el.focus({preventScroll:true});el.setPointerCapture(e.pointerId);drag={id:e.pointerId,x:e.clientX,y:e.clientY}
    }
    el.onpointerleave=()=>{if(probe)selectPoint(-1)}
    el.onpointermove=e=>{
        if(!drag){inspect(e.offsetX,e.offsetY);return}
        if(drag.id!==e.pointerId)return
        const dx=e.clientX-drag.x,dy=e.clientY-drag.y
        if(!dx&&!dy)return
        drag.x=e.clientX;drag.y=e.clientY
        if(canvas&&!e.shiftKey){camera.yaw+=dx*.012;camera.pitch+=dy*.012}
        else pan(dx,dy)
        update()
    }
    // A second pen or finger may go up before the pointer that owns the
    // rotation. Never terminate the primary gesture on its behalf.
    el.onpointerup=el.onpointercancel=el.onlostpointercapture=e=>{
        if(drag?.id===e.pointerId)drag=undefined
    }
    el.addEventListener('wheel',e=>{
        if(e.ctrlKey||!e.deltaY)return
        // Let the wheel scroll long galleries until the user selects a canvas.
        if(canvas&&document.documentElement.scrollHeight>innerHeight+2&&document.activeElement!==canvas)return
        e.preventDefault();action(e.deltaY<0?'in':'out')
    },{passive:false})
    el.ondblclick=()=>action('reset')
    let readings=0
    const linkControl=canvas&&figures?.querySelector<HTMLButtonElement>('[data-action=link]')
    if(canvas&&linkControl){
        canvas.setAttribute('aria-keyshortcuts',canvas.getAttribute('aria-keyshortcuts')+' L')
        canvas.setAttribute('aria-label',canvas.getAttribute('aria-label')+' L pour lier ou délier les vues.')
    }
    el.onkeydown=e=>{
        if(canvas&&!e.ctrlKey&&!e.metaKey&&!e.altKey&&
            (e.key.toLowerCase()==='r'||(linkControl&&e.key.toLowerCase()==='l'))){
            e.preventDefault()
            if(e.repeat)return
            if(e.key.toLowerCase()==='l')linkControl?.click()
            const degrees=(a:number)=>Math.round(Math.atan2(Math.sin(a),Math.cos(a))*180/Math.PI)
            const status=host.querySelector<HTMLElement>('.camera-reading')!
            status.textContent=(++readings%2?'Vue. ':'Lecture. ')+
                'Azimut '+degrees(camera.yaw)+' degrés. Élévation '+degrees(camera.pitch)+' degrés. Zoom '+
                Math.round(camera.zoom*100)+' %.'+(linkControl?(linked?' Vues liées.':' Vues indépendantes.'):'')
            return
        }
        const d:Record<string,string>={'+':'in','=':'in','-':'out','0':'reset','Home':'reset'}
        if(canvas&&model&&['[',']','{','}','PageUp','PageDown','End','h','b','H','B'].includes(e.key)){
            geometry.projectProbe?.()
            geometry.projectProbe=undefined
            const column=surface&&(['{','}'].includes(e.key)||e.shiftKey&&['[',']'].includes(e.key))
            const step=column?model.rows!:e.key==='PageUp'||e.key==='PageDown'?Math.max(1,Math.round(model.x.length/10)):1
            const next=e.key==='End'?model.x.length-1:/^[hb]$/i.test(e.key)?extreme(model.z!,e.key.toLowerCase()==='h'):
                keyboardPoint+(([']','}','PageDown'].includes(e.key))?step:-step)
            selectPoint(column&&(next<0||next>=model.x.length)?keyboardPoint:Math.max(0,Math.min(model.x.length-1,next)))
        }else if(canvas&&(e.key==='Enter'||(e.key==='Escape'&&anchorIndex>=0))){
            if(!e.repeat)pinPoint()
            e.stopPropagation()
        }else if(d[e.key])action(d[e.key])
        else if(['ArrowRight','ArrowLeft','ArrowUp','ArrowDown'].includes(e.key)){
            const x=Number(e.key==='ArrowRight')-Number(e.key==='ArrowLeft')
            const y=Number(e.key==='ArrowDown')-Number(e.key==='ArrowUp')
            if(canvas&&!e.shiftKey){camera.yaw+=x*.14;camera.pitch+=y*.14}
            else pan(x*28,y*28)
            update()
        }else return
        e.preventDefault()
    }
    publish()
    draw()
}
for(const svg of Array.from(document.querySelectorAll<SVGSVGElement>('svg[data-matrix]'))){
    bindMatrix(svg,resolve(svg.dataset.matrix!))
}

// The view rectangle stays in plot coordinates, including logarithmic axes.
for(const svg of Array.from(document.querySelectorAll<SVGSVGElement>('svg[data-spectrum]'))){
    const data:AxesData=resolve(svg.dataset.spectrum!)
    bindAxes(svg,data,signal)
}
}

let views=new AbortController()
const region=document.getElementById('plot-region')
if(region){
    const api=acquireVsCodeApi()
    attachExport(api)
    let revision=-1
    let current:{key:string;refresh:Refresh[]}|undefined
    const invalidate=()=>{current=undefined}
    // Pins and control changes alter more than the camera. Rebuild those
    // scenes. Ordinary hover, rotation, pan and zoom can be reset in place.
    function interaction(event:Event){
        if(event.target instanceof HTMLCanvasElement&&
            !(event instanceof KeyboardEvent&&event.key==='Enter'))return
        invalidate()
    }
    for(const action of ['keydown','input','change','click'])
        region.addEventListener(action,interaction,{capture:true,passive:true})
    window.addEventListener('message',({data})=>{
        if(data?.type!=='figures'||!Number.isSafeInteger(data.revision)||data.revision<=revision)return
        try{
            const plots=unpackPlots(data)
            const key=surfaceKey(data,plots)
            if(key&&current?.key===key&&current.refresh.length===plots.length){
                current.refresh.forEach((apply,i)=>apply(plots[i]))
            }else{
                invalidate()
                views.abort()
                views=new AbortController()
                const refs:unknown[]=[]
                region.innerHTML=charts(plots,data.file,data.reconstructed,refs)
                const refresh:Refresh[]=[]
                if(key)for(const p of plots){
                    p.x=p.x.slice();p.y=p.y.slice();p.z=p.z!.slice()
                }
                bindViews(views.signal,refs,key?refresh:undefined)
                if(key)current={key,refresh}
            }
            revision=data.revision
            region.removeAttribute('aria-busy')
        }catch{
            invalidate()
            views.abort()
            region.textContent='Impossible de lire les données des figures.'
            region.removeAttribute('aria-busy')
        }
    })
    api.postMessage({type:'figuresReady'})
}else bindViews(views.signal)
