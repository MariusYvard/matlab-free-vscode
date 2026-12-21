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
import { unpackPlots } from './PlotFrame'
import { charts, type Series, type Chart, ramp, swatches, lineColor, limits } from './Charts'
import { chordEnd, clipCodes } from './Projection'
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
            api.postMessage(mode?{type:'matImport',...origin,mode,dest:data.get('dest'),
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

function normalize(data:Series) {
    const [lo,hi]=limits(data),out=new Float64Array(data.length)
    if(hi!==lo)for(let i=0;i<data.length;i++)out[i]=(data[i]-lo)/(hi-lo)-.5
    return out
}

type Camera={yaw:number;pitch:number;zoom:number;tx:number;ty:number}
const home=():Camera=>({yaw:-.72,pitch:.48,zoom:1,tx:0,ty:0})
function bindViews(signal:AbortSignal,refs?:unknown[]){
const resolve=(id:string)=>refs?refs[Number(id)] as any:JSON.parse(id)
const observe=(observer:ResizeObserver|MutationObserver,target:Element,options?:MutationObserverInit)=>{
    signal.addEventListener('abort',()=>observer.disconnect(),{once:true})
    if(observer instanceof ResizeObserver)observer.observe(target)
    else observer.observe(target,options)
}
const figures=document.querySelector<HTMLElement>('.figures')
const cameras=new Map<HTMLElement,(camera:Camera)=>void>()
let linked=false
let lastCamera=home()
if(figures){
    const byName=(key:string)=>figures.querySelector<HTMLButtonElement>(`[data-action="${key}"]`)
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
    observe(new ResizeObserver(responsive),figures)
    responsive()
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
        if(linked) cameras.forEach(apply=>apply(lastCamera))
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

type Face={k:number;color:string;depth:number}
type Geometry={faces:Face[];visible:Face[];codes?:Uint8Array;gpu?:GpuLayer;fallback?:()=>void;projectProbe?:()=>void}
function render(c:CanvasRenderingContext2D,model:Chart,xyz:Series[],camera:Camera,points:Point[],geometry:Geometry,range:number[]) {
    const canvas=c.canvas,w=canvas.clientWidth,h=canvas.clientHeight
    geometry.projectProbe=undefined
    if(!w||!h)return []
    const ratio=Math.min(Math.max(1,window.devicePixelRatio),4096/Math.max(w,h))
    const width=Math.round(w*ratio),height=Math.round(h*ratio)
    if(canvas.width!==width||canvas.height!==height){canvas.width=width;canvas.height=height}
    c.setTransform(width/w,0,0,height/h,0,0)
    c.clearRect(0,0,w,h)
    const style=getComputedStyle(canvas)
    const css=(key:string)=>style.getPropertyValue('--'+key).trim()
    const {yaw,pitch,tx,ty,zoom}=camera
    const co=Math.cos(yaw),si=Math.sin(yaw),cp=Math.cos(pitch),sp=Math.sin(pitch)
    const colored=model.kind!=='plot3'
    const legend=colored&&w>=315&&range[0]!==range[1]
    const room=w-(legend?66:0)
    const span=Math.abs(si)+Math.abs(co)
    // Keep the entire projected box in frame, even when the editor changes size.
    const zScale=.78
    const unit=zoom*Math.min((room-16)/span,(h-24)/(Math.abs(sp)*span+Math.abs(cp)*zScale))
    const cx=room/2+tx*w,cy=h/2+ty*h
    const project=(x:number,y:number,z:number,out?:Point)=>{
        const d=si*x+co*y
        const p=out??{x:0,y:0,depth:0,z}
        p.x=cx+(co*x-si*y)*unit
        p.y=cy-(sp*d+cp*z*zScale)*unit
        p.depth=cp*d-sp*z*zScale
        return p
    }
    const segment=(a:Point,b:Point)=>{
        c.beginPath();c.moveTo(a.x,a.y);c.lineTo(b.x,b.y);c.stroke()
    }
    c.lineJoin=c.lineCap='round'
    c.strokeStyle=style.color
    c.lineWidth=.85
    // Draw only the three far faces of the bounding box.
    const far:number[]=[si*cp,co*cp,-sp].map(v=>v>=0?.5:-.5)
    for(let i=0;i<3;i++){
        const point=(u:number,v:number)=>{
            const q=far.slice()
            q[(i+1)%3]=u;q[(i+2)%3]=v
            return project(q[0],q[1],q[2])
        }
        for(let j=0;j<=5;j++){
            const t=j/5-.5
            c.globalAlpha=(j===0||j===5) ? .18 : .105
            segment(point(t,-.5),point(t,.5))
            segment(point(-.5,t),point(.5,t))
        }
    }
    c.globalAlpha=1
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
        for(let i=0;i<xyz[0].length;i++)points[i]=project(xyz[0][i],xyz[1][i],xyz[2][i],points[i])
    }
    if(rendered)geometry.projectProbe=projectAll
    else projectAll()
    const codes=!rendered&&model.kind!=='plot3'&&(zoom>1||tx||ty)
        ?clipCodes(points,w,h,4+2/ratio,geometry.codes??=new Uint8Array(points.length))
        :undefined
    if(model.kind==='scatter3'){
        if(!rendered){
            const visible=codes?points.filter((_,i)=>!codes[i]):points.slice()
            for(const p of visible.sort((a,b)=>b.depth-a.depth)){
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
        const split=points.length>512&&!c.getLineDash().length
        if(points.length)c.moveTo(points[0].x,points[0].y)
        let segments=0
        for(let i=0;i+1<points.length;){
            i=split?chordEnd(points,i,.18/Math.max(1,ratio)):i+1
            const p=points[i]
            c.lineTo(p.x,p.y)
            if(split&&++segments%128===0&&i+1<points.length){
                c.stroke()
                c.beginPath()
                c.moveTo(p.x,p.y)
            }
        }
        c.stroke();c.setLineDash([])
        if(points.length===1){
            c.beginPath();c.arc(points[0].x,points[0].y,3,0,Math.PI*2);c.fillStyle=c.strokeStyle;c.fill()
        }
    }else if(!rendered){
        const {faces,visible}=geometry
        const r=model.rows!,cols=model.cols!
        const mesh=model.kind==='mesh',paper=css('paper')
        if(!faces.length){
            for(let j=0;j<cols-1;j++)for(let i=0;i<r-1;i++){
                const k=i+j*r,z=xyz[2]
                const color=shade((z[k]+z[k+1]+z[k+r+1]+z[k+r])/4)
                faces.push({k,color,depth:0})
            }
        }
        visible.length=0
        for(const item of faces){
            const k=item.k
            if(codes){
                if(codes[k]&codes[k+1]&codes[k+r+1]&codes[k+r])continue
                visible.push(item)
            }
            item.depth=points[k].depth+points[k+1].depth+points[k+r+1].depth+points[k+r].depth
        }
        // Break ties by cell index, so reset is independent of past rotations.
        const ordered=codes?visible:faces
        ordered.sort((a,b)=>b.depth-a.depth||a.k-b.k)
        c.lineWidth=mesh?1.05:.65
        if(mesh)c.fillStyle=paper
        else c.strokeStyle='rgba(12,40,78,.32)'
        for(const {k,color} of ordered){
            const a=points[k],b=points[k+1],d=points[k+r],e=points[k+r+1]
            c.beginPath();c.moveTo(a.x,a.y);c.lineTo(b.x,b.y);c.lineTo(e.x,e.y);c.lineTo(d.x,d.y);c.closePath()
            if(mesh)c.strokeStyle=color
            else c.fillStyle=color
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
        const gradient=c.createLinearGradient(0,top+len,0,top)
        ramp.forEach((color,i)=>gradient.addColorStop(i/(ramp.length-1),color))
        c.fillStyle=gradient;c.beginPath();c.roundRect(x,top,8,len,4);c.fill()
        c.fillStyle=style.color;c.textAlign='left';c.font='11px system-ui'
        for(let i=0;i<=4;i++)c.fillText(fmt(hi-(hi-lo)*i/4,3),x+14,top+len*i/4,50)
    }
    return points
}

for (const host of Array.from(document.querySelectorAll<HTMLElement>('.interactive'))) {
    const el=host.querySelector<HTMLElement>('canvas,svg[tabindex]')!
    const canvas=el instanceof HTMLCanvasElement ? el : undefined
    const model:Chart|undefined=canvas && resolve(canvas.dataset.plot!)
    const ctx=canvas?.getContext('2d')
    const diagram=host.querySelector<SVGGElement>('.diagram')
    const info=host.querySelector<HTMLElement>('.component-info')
    if(diagram && info){
        const describe=(event:Event)=>{
            const block=(event.target as Element).closest<SVGGElement>('[data-component]')
            if(block)info.textContent=block.dataset.component!
        }
        diagram.addEventListener('pointerover',describe)
        diagram.addEventListener('focusin',describe)
    }
    const view=host.querySelector<SVGSVGElement>('svg[tabindex]')?.viewBox.baseVal
    const xyz=model? [model.x,model.y,model.z!].map(normalize):[]
    const geometry:Geometry={faces:[],visible:[]},range=model?limits(model.z!):[]
    const probe=host.querySelector<HTMLElement>('.probe')
    const marker=host.querySelector<HTMLElement>('.marker')
    const counter=host.querySelector('output')!
    let camera=home(),frame=0,points:Point[]=[]
    let probeGrid:ProbeGrid|undefined,probeCount=0,lastProbe=-1
    let drawnWidth=-1,drawnHeight=-1,drawnRatio=0
    function request(){
        if(probe)probe.hidden=true
        if(!frame&&!signal.aborted)frame=requestAnimationFrame(draw)
    }
    function update(){
        request()
        if(!canvas)return
        lastCamera={...camera}
        if(linked)cameras.forEach((apply,other)=>{if(host!==other)apply(camera)})
    }
    function draw(){
        frame=0
        if(signal.aborted)return
        const {tx,ty,zoom}=camera
        const caption=Math.round(zoom*100)+' %'
        if(counter.value!==caption)counter.value=caption
        if(diagram && view){
            const x=view.x+view.width/2,y=view.y+view.height/2
            diagram.setAttribute('transform',`translate(${x+tx} ${y+ty}) scale(${zoom}) translate(${-x} ${-y})`)
        }else if(ctx&&model){
            probeCount=0
            lastProbe=-1
            points=render(ctx,model,xyz,camera,points,geometry,range)
            drawnWidth=ctx.canvas.clientWidth
            drawnHeight=ctx.canvas.clientHeight
            drawnRatio=window.devicePixelRatio
        }
    }
    if(canvas){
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
                    geometry.gpu=createGpuLayer(model,xyz,()=>{geometry.fallback!();request()})
                    if(!geometry.gpu){geometry.fallback!();return}
                }
                caption()
                request()
            }
            signal.addEventListener('abort',close,{once:true})
        }
        cameras.set(host,next=>{camera={...next};request()})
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
        if(index===lastProbe&&!probe.hidden)return
        lastProbe=index
        probe.hidden=index<0
        if(index<0)return
        const p=points[index]
        probe.textContent=['X','Y','Z'].map((name,i)=>name+'   '+fmt([model.x,model.y,model.z!][i][index],6)).join('\n')
        // Read both dimensions together before moving the tooltip and dot.
        const width=probe.offsetWidth,height=probe.offsetHeight
        const left=p.x+16+width>drawnWidth?p.x-16-width:p.x+16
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
        if(probe)probe.hidden=true
        el.focus({preventScroll:true});el.setPointerCapture(e.pointerId);drag={id:e.pointerId,x:e.clientX,y:e.clientY}
    }
    el.onpointerleave=()=>{if(probe)probe.hidden=true}
    el.onpointermove=e=>{
        if(!drag){inspect(e.offsetX,e.offsetY);return}
        if(drag.id!==e.pointerId)return
        const dx=e.clientX-drag.x,dy=e.clientY-drag.y
        drag.x=e.clientX;drag.y=e.clientY
        if(canvas&&!e.shiftKey){camera.yaw+=dx*.012;camera.pitch+=dy*.012}
        else pan(dx,dy)
        update()
    }
    el.onpointerup=el.onpointercancel=el.onlostpointercapture=()=>{drag=undefined}
    el.addEventListener('wheel',e=>{
        if(e.ctrlKey||!e.deltaY)return
        // Let the wheel scroll long galleries until the user selects a canvas.
        if(canvas&&document.documentElement.scrollHeight>innerHeight+2&&document.activeElement!==canvas)return
        e.preventDefault();action(e.deltaY<0?'in':'out')
    },{passive:false})
    el.ondblclick=()=>action('reset')
    el.onkeydown=e=>{
        const d:Record<string,string>={'+':'in','=':'in','-':'out','0':'reset','Home':'reset'}
        if(d[e.key])action(d[e.key])
        else if(['ArrowRight','ArrowLeft','ArrowUp','ArrowDown'].includes(e.key)){
            const x=Number(e.key==='ArrowRight')-Number(e.key==='ArrowLeft')
            const y=Number(e.key==='ArrowDown')-Number(e.key==='ArrowUp')
            if(canvas&&!e.shiftKey){camera.yaw+=x*.14;camera.pitch+=y*.14}
            else pan(x*28,y*28)
            update()
        }else return
        e.preventDefault()
    }
    draw()
}

// Read the sampled response without evaluating expressions from chart labels.
for(const svg of Array.from(document.querySelectorAll<SVGSVGElement>('svg[data-spectrum]'))){
    const data:{x:number[],y:number[],coords:[number,number][],w?:number[],mirror?:boolean,spatial?:boolean,u?:number[],v?:number[],theta?:number[],radius?:number[],edges?:number[],bins?:number[]}=resolve(svg.dataset.spectrum!)
    const parent=svg.parentElement!
    const label=document.createElement('div')
    label.className='probe'
    label.hidden=true
    const dot=document.createElement('i')
    dot.className='marker'
    parent.append(label,dot)
    let selected=0
    const show=(index:number,mirror=false)=>{
        selected=index
        const rect=svg.getBoundingClientRect()
        const [u,v]=data.coords[index]
        const x=(u-80)/670*rect.width,y=((mirror?360-v:v)-30)/300*rect.height
        const sign=mirror?-1:1
        label.textContent=data.w?`ω  ${fmt(data.w[index]*sign)} rad/s\nRe  ${fmt(data.x[index])}    Im  ${fmt(data.y[index]*sign)}`:
            data.u&&data.v?`x  ${fmt(data.x[index])}   y  ${fmt(data.y[index])}\nu  ${fmt(data.u[index])}   v  ${fmt(data.v[index])}`:
            data.theta&&data.radius?`θ  ${fmt(data.theta[index])} rad\nr  ${fmt(data.radius[index])}`:
            data.edges?`${fmt(data.edges[index])} – ${fmt(data.edges[index+1])}\nValeur  ${fmt(data.y[index])}`:
            `${fmt(data.x[index])}  ·  ${fmt(data.y[index])}`
        label.hidden=false
        label.style.left=Math.max(0,Math.min(x+10,rect.width-label.offsetWidth))+'px'
        label.style.top=(y<65?y+12:y-label.offsetHeight-8)+'px'
        dot.style.left=x+'px';dot.style.top=y+'px'
    }
    svg.onpointermove=e=>{
        const rect=svg.getBoundingClientRect()
        let index=0,distance=Infinity,mirror=false
        if(data.bins){
            const sx=80+(e.clientX-rect.left)*670/rect.width
            const bins=data.bins
            const i=bins.findIndex((v,j)=>j>0&&sx>=Math.min(v,bins[j-1])&&sx<=Math.max(v,bins[j-1]))
            if(i>0)show(i-1)
            return
        }
        data.coords.forEach(([u,v],i)=>{
            const dx=(u-80)*rect.width/670-(e.clientX-rect.left)
            for(const sign of data.mirror?[1,-1]:[1]){
                const dy=((sign<0?360-v:v)-30)*rect.height/300-(e.clientY-rect.top)
                const d=dx*dx+(data.mirror||data.spatial?dy*dy:0)
                if(d<distance){index=i;distance=d;mirror=sign<0}
            }
        })
        show(index,mirror)
    }
    svg.onpointerleave=svg.onblur=()=>label.hidden=true
    svg.onkeydown=e=>{
        if(e.key==='Escape'){label.hidden=true;return}
        if(e.key==='ArrowRight'||e.key==='ArrowLeft'){
            e.preventDefault()
            show(Math.min(data.x.length-1,Math.max(0,selected+(e.key==='ArrowRight'?1:-1))))
        }
    }
}
}

let views=new AbortController()
const region=document.getElementById('plot-region')
if(region){
    const api=acquireVsCodeApi()
    let revision=-1
    window.addEventListener('message',({data})=>{
        if(data?.type!=='figures'||!Number.isSafeInteger(data.revision)||data.revision<=revision)return
        try{
            const plots=unpackPlots(data)
            const refs:unknown[]=[]
            const markup=charts(plots,data.file,data.reconstructed,refs)
            views.abort()
            views=new AbortController()
            region.innerHTML=markup
            bindViews(views.signal,refs)
            revision=data.revision
            region.removeAttribute('aria-busy')
        }catch{
            region.textContent='Impossible de lire les données des figures.'
            region.removeAttribute('aria-busy')
        }
    })
    api.postMessage({type:'figuresReady'})
}else bindViews(views.signal)
