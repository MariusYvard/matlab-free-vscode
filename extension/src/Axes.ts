import {measurements} from './Measurements'
export type AxesData={x:number[],y:number[],coords:[number,number][],w?:number[],mirror?:boolean,spatial?:boolean,u?:number[],v?:number[],theta?:number[],radius?:number[],edges?:number[],bins?:number[];left:number;right:number;low:number;high:number;logX?:boolean;logY?:boolean}
const fmt=(x:number)=>String(+x.toPrecision(6))

export function bindAxes(svg:SVGSVGElement,data:AxesData,signal:AbortSignal){
    const parent=svg.parentElement!
    const section=parent.closest('.plot')!
    const action=(name:string)=>section.querySelector<HTMLButtonElement>(`[data-action="${name}"]`)!
    const pin=action('pin')
    const factor=section.querySelector<HTMLElement>('.factor')!
    const grid=action('axes')
    if(!pin||!data.coords.length)return
    grid.onclick=()=>{
        const visible=grid.getAttribute('aria-pressed')!=='true'
        grid.setAttribute('aria-pressed',String(visible))
        parent.classList.toggle('no-grid',!visible)
    }
    const label=document.createElement('div')
    label.setAttribute('role','status')
    const units=section.querySelector<HTMLElement>('div.units')!
    const fields=Array.from(units.querySelectorAll('input'))
    const unit=(axis:number)=>fields[axis].value.trim()?' '+fields[axis].value.trim():''
    const edit=action('units')
    edit.onclick=()=>{
        units.hidden=!units.hidden
        edit.setAttribute('aria-expanded',String(!units.hidden))
        if(!units.hidden)fields[0].focus()
    }
    label.className='probe'
    label.hidden=true
    const dot=document.createElement('i')
    dot.className='marker'
    const anchor=document.createElement('i')
    anchor.className='datum'
    anchor.hidden=true
    parent.append(label,dot,anchor)
    const v=svg.viewBox.baseVal
    const xt=Array.from(parent.querySelectorAll<HTMLElement>('.x'))
    const yt=Array.from(parent.querySelectorAll<HTMLElement>('.y'))
    const original=xt.concat(yt).map(t=>[t.textContent!,t.style.cssText])
    let selected=0,ref:number|undefined,refSign=1,selectedMirror=false
    let drag:{id:number;x:number;y:number;left:number;top:number;moved:boolean}|undefined
    const at=(index:number,mirror:boolean)=>{
        const [u,y]=data.coords[index]
        return [(u-v.x)/v.width,((mirror?360-y:y)-v.y)/v.height]
    }
    function positionAnchor(){
        if(ref===undefined){anchor.hidden=true;return}
        const [x,y]=at(ref,refSign<0)
        anchor.hidden=x<0||x>1||y<0||y>1
        anchor.style.left=x*100+'%'
        anchor.style.top=y*100+'%'
    }
    const gallery=section.closest<HTMLElement>('.figures')!
    const linked=!data.spatial&&!data.mirror&&!data.edges
    action('exportData').onclick=()=>{
        const labels=['X'+unit(0),'Y'+unit(1)]
        if(ref!==undefined)labels.push('ΔX'+unit(0),'ΔY'+unit(1))
        // The user can pan or move the anchor while the host asks for a filename.
        const {x:left,y:top,width,height}=v,reference=ref,referenceSign=refSign
        function* rows(){
            for(let i=0;i<data.coords.length;i++){
                for(const sign of data.mirror?[1,-1]:[1]){
                    const [u,p]=data.coords[i],h=sign<0?360-p:p
                    if(u<left||u>left+width||h<top||h>top+height)continue
                    const x=data.x[i],y=sign*data.y[i]
                    yield reference===undefined?[x,y]:[x,y,x-data.x[reference],y-referenceSign*data.y[reference]]
                }
            }
        }
        measurements('courbe',labels,rows())
    }
    const group=units.querySelector<HTMLSelectElement>('.y-group')
    const shareY=()=>linked&&!!group?.value&&gallery.classList.contains('linked-y')
    function publishY(){
        if(!shareY())return
        const dy=(data.high-data.low)/300
        const start=data.low+(330-v.y-v.height)*dy
        gallery.dispatchEvent(new CustomEvent('limits-y',{detail:{
            svg,group:group!.value,unit:unit(1),log:!!data.logY,home:v.height===300,start,end:start+v.height*dy
        }}))
    }
    function publish(){
        if(!linked||!gallery.classList.contains('linked-axes'))return
        const dx=(data.right-data.left)/670
        const start=data.left+(v.x-80)*dx
        gallery.dispatchEvent(new CustomEvent('limits-x',{detail:{svg,home:v.width===670,start,end:start+v.width*dx,unit:unit(0),log:!!data.logX}}))
    }
    if(linked){
        svg.addEventListener('publish-x',publish,{signal})
        svg.addEventListener('publish-y',publishY,{signal})
        gallery.addEventListener('limits-y',event=>{
            const src=(event as CustomEvent).detail
            if(!src||src.svg===svg||!shareY()||src.group!==group!.value||src.unit!==unit(1)||src.log!==!!data.logY)return
            if(src.home){v.height=300;v.y=30;redraw();return}
            const span=data.high-data.low
            const bottom=(src.start-data.low)/span,top=(src.end-data.low)/span
            if(!(bottom>=-1e-10&&top<=1+1e-10&&top-bottom>=1/64-1e-10))return
            v.height=Math.min(300,300*(top-bottom))
            v.y=30+300*Math.max(0,1-top)
            redraw()
        },{signal})
        gallery.addEventListener('limits-x',event=>{
            const src=(event as CustomEvent).detail
            if(!src||src.svg===svg||src.unit!==unit(0)||src.log!==!!data.logX)return
            if(src.home){
                v.width=670
                v.x=80
                redraw()
                return
            }
            const width=data.right-data.left
            const left=(src.start-data.left)/width,right=(src.end-data.left)/width
            // No extrapolation or clipping to a different interval.
            if(!(left>=-1e-10&&right<=1+1e-10&&right-left>=1/64-1e-10))return
            v.width=Math.min(670,670*(right-left))
            v.x=80+670*Math.max(0,left)
            redraw()
        },{signal})
    }
    function broadcast(x?:number){
        if(linked&&gallery.classList.contains('linked-x'))
            gallery.dispatchEvent(new CustomEvent('follow-x',{detail:{svg,x,unit:unit(0)}}))
    }
    if(linked)gallery.addEventListener('follow-x',event=>{
        const src=(event as CustomEvent).detail
        if(src?.svg===svg)return
        label.hidden=true
        if(src?.x===undefined||src.unit!==unit(0)||!svg.clientWidth)return
        // Search visible samples only. X need not be sorted or uniformly spaced.
        let best=-1,dist=Infinity,min=Infinity,max=-Infinity
        for(let i=0;i<data.x.length;i++){
            const [px,py]=data.coords[i]
            if(px<v.x||px>v.x+v.width||py<v.y||py>v.y+v.height)continue
            const x=data.x[i],dx=Math.abs(x-src.x)
            min=Math.min(min,x);max=Math.max(max,x)
            if(dx<dist){best=i;dist=dx}
        }
        if(best>=0&&src.x>=min&&src.x<=max)show(best,false,false)
    },{signal})
    function show(index:number,mirror=false,notify=true){
        selected=index
        selectedMirror=mirror
        const rect=svg.getBoundingClientRect()
        const [sx,sy]=at(index,mirror)
        if(sx<0||sx>1||sy<0||sy>1){label.hidden=true;if(notify)broadcast();return}
        const x=sx*rect.width,y=sy*rect.height
        const sign=mirror?-1:1
        label.textContent=data.w&&data.mirror?`ω  ${fmt(data.w[index]*sign)} rad/s\nRe  ${fmt(data.x[index])}    Im  ${fmt(data.y[index]*sign)}`:
            data.u&&data.v?`x  ${fmt(data.x[index])}   y  ${fmt(data.y[index])}\nu  ${fmt(data.u[index])}   v  ${fmt(data.v[index])}`:
            data.theta&&data.radius?`θ  ${fmt(data.theta[index])} rad\nr  ${fmt(data.radius[index])}`:
            data.edges?`${fmt(data.edges[index])} – ${fmt(data.edges[index+1])}\nValeur  ${fmt(data.y[index])}`:
            `X  ${fmt(data.x[index])}   Y  ${fmt(data.y[index])}`
        if(unit(0)||unit(1))label.textContent+='\nUnités · X'+(unit(0)||' —')+'   Y'+(unit(1)||' —')
        if(ref!==undefined)label.textContent+=`\nΔX  ${fmt(data.x[index]-data.x[ref])}   ΔY  ${fmt(sign*data.y[index]-refSign*data.y[ref])}`
        label.hidden=false
        label.style.left=Math.max(0,Math.min(x+10,rect.width-label.offsetWidth))+'px'
        label.style.top=Math.max(0,Math.min(rect.height-label.offsetHeight,y<65?y+12:y-label.offsetHeight-8))+'px'
        if(notify)broadcast(data.x[index])
        dot.style.left=x+'px';dot.style.top=y+'px'
        parent.style.setProperty('--probe-x',x+'px')
        parent.style.setProperty('--probe-y',y+'px')
    }
    function toggle(){
        if(ref===undefined){
            if(label.hidden){
                selected=data.coords.findIndex((_,i)=>at(i,false).every(x=>x>=0&&x<=1))
                if(selected<0){selected=0;return}
                selectedMirror=false
            }
            ref=selected
            refSign=selectedMirror?-1:1
        }else ref=undefined
        pin.setAttribute('aria-pressed',String(ref!==undefined))
        positionAnchor()
        show(selected,selectedMirror)
    }
    pin.onclick=()=>{toggle();svg.focus({preventScroll:true})}
    function redraw(){
        const zoom=670/v.width
        label.hidden=true
        broadcast()
        svg.classList.toggle('cropped',zoom>1||v.height<300)
        factor.textContent=Math.round(zoom*100)+' %'+(shareY()?' · Y '+Math.round(30000/v.height)+' %':'')
        positionAnchor()
        parent.style.setProperty('--grid-x',100/Math.max(1,xt.length-1)+'%')
        svg.style.setProperty('--zoom',String(1/zoom))
        if(zoom===1&&v.height===300){
            xt.concat(yt).forEach((el,i)=>{el.textContent=original[i][0];el.style.cssText=original[i][1]})
            return
        }
        // Keep the data path and tick labels in the same transformed space.
        const tick=(u:number,a:number,b:number,log?:boolean)=>fmt(log?10**(a+(b-a)*u):a+(b-a)*u)
        for(const [ticks,x] of [[xt,true],[yt,false]] as const)ticks.forEach((el,i)=>{
            const pos=ticks.length===1?.5:i/(ticks.length-1)
            if(x){
                el.style.left=pos*100+'%'
                el.textContent=tick((v.x-80+v.width*pos)/670,data.left,data.right,data.logX)
            }else el.textContent=tick((330-v.y-v.height*(1-pos))/300,data.low,data.high,data.logY)
        })
    }
    function move(left:number,top:number){
        v.x=Math.max(80,Math.min(750-v.width,left))
        v.y=Math.max(30,Math.min(330-v.height,top))
        redraw()
        publish()
        publishY()
    }
    function zoom(scale:number,x=.5,y=.5){
        const z=Math.min(64,Math.max(1,670/v.width*scale))
        const px=v.x+x*v.width,py=v.y+y*v.height
        const shareX=linked&&gallery.classList.contains('linked-axes')
        if(!scale||shareX||!shareY())v.width=670/z
        if(!scale||shareY()||!shareX)v.height=300/Math.min(64,Math.max(1,300/v.height*scale))
        move(px-x*v.width,py-y*v.height)
    }
    action('in').onclick=()=>zoom(1.5)
    action('out').onclick=()=>zoom(1/1.5)
    action('home').onclick=()=>zoom(0)
    svg.ondblclick=()=>zoom(0)
    svg.addEventListener('wheel',e=>{
        if(e.ctrlKey||!e.deltaY||document.activeElement!==svg)return
        e.preventDefault()
        const r=svg.getBoundingClientRect()
        zoom(e.deltaY<0?1.25:.8,(e.clientX-r.left)/r.width,(e.clientY-r.top)/r.height)
    },{passive:false,signal})
    svg.onpointerdown=e=>{
        if(e.button!==0||drag)return
        svg.focus({preventScroll:true})
        svg.setPointerCapture(e.pointerId)
        drag={id:e.pointerId,x:e.clientX,y:e.clientY,left:v.x,top:v.y,moved:false}
    }
    svg.onpointercancel=svg.onlostpointercapture=()=>{drag=undefined}
    svg.onpointerup=e=>{
        if(!drag||drag.id!==e.pointerId)return
        const click=!drag.moved
        drag=undefined
        if(click){inspect(e);if(ref===undefined)toggle()}
    }
    function inspect(e:PointerEvent){
        const rect=svg.getBoundingClientRect()
        if(drag){
            if(drag.id!==e.pointerId)return
            const dx=e.clientX-drag.x,dy=e.clientY-drag.y
            if(Math.hypot(dx,dy)>3)drag.moved=true
            if(drag.moved)move(drag.left-dx*v.width/rect.width,drag.top-dy*v.height/rect.height)
            return
        }
        let index=-1,distance=Infinity,mirror=false
        if(data.bins){
            const sx=v.x+(e.clientX-rect.left)*v.width/rect.width
            const i=data.bins.findIndex((x,j,a)=>j>0&&sx>=Math.min(x,a[j-1])&&sx<=Math.max(x,a[j-1]))
            if(i>0)show(i-1)
            else label.hidden=true
            return
        }
        for(let i=0;i<data.coords.length;i++){
            const [u,b]=data.coords[i]
            const dx=(u-v.x)*rect.width/v.width-(e.clientX-rect.left)
            if(u<v.x||u>v.x+v.width)continue
            for(let s=1;s>=(data.mirror?-1:1);s-=2){
                const y=s<0?360-b:b
                if(y<v.y||y>v.y+v.height)continue
                const dy=(y-v.y)*rect.height/v.height-(e.clientY-rect.top)
                const dist=dx*dx+(data.mirror||data.spatial?dy*dy:0)
                if(dist<distance){index=i;distance=dist;mirror=s<0}
            }
        }
        if(index>=0)show(index,mirror)
        else label.hidden=true
    }
    svg.onpointermove=inspect
    svg.onpointerleave=svg.onblur=()=>{label.hidden=true;broadcast()}
    fields.forEach(f=>f.oninput=()=>show(selected,selectedMirror))
    const size=new ResizeObserver(()=>{if(!label.hidden)show(selected,selectedMirror,false)})
    size.observe(svg)
    signal.addEventListener('abort',()=>size.disconnect(),{once:true})
    svg.onkeydown=e=>{
        if(e.key==='Escape'){
            if(ref!==undefined){toggle();e.stopPropagation()}
            label.hidden=true;broadcast()
            return
        }
        if(e.key==='Enter')toggle()
        else if(e.key==='+'||e.key==='=')zoom(1.5)
        else if(e.key==='-')zoom(1/1.5)
        else if(e.key==='0'||e.key==='Home')zoom(0)
        else if(e.key==='ArrowRight'||e.key==='ArrowLeft'){
            const step=e.key==='ArrowRight'?1:-1
            if(e.shiftKey)move(v.x+step*v.width/8,v.y)
            else show(Math.min(data.x.length-1,Math.max(0,selected+step)))
        }else if(e.key==='ArrowUp'||e.key==='ArrowDown')move(v.x,v.y+(e.key==='ArrowUp'?-1:1)*v.height/8)
        else return
        e.preventDefault()
    }
}
