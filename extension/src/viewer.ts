// Browser-only code. This webview has no VS Code bridge or network access.
import type { Chart } from './Charts'
const systems=document.querySelector<HTMLSelectElement>('#systems')
if (systems) {
    const select=()=>{
        document.querySelectorAll<HTMLElement>('.system').forEach((el,i)=>{el.hidden=i!==systems.selectedIndex})
    }
    systems.onchange=select
    document.querySelectorAll<SVGElement>('[data-target]').forEach(node=>{
        const open=()=>{systems.selectedIndex=Number(node.dataset.target);select()}
        node.onclick=open
        node.onkeydown=e=>{if(e.key==='Enter')open()}
    })
}

function normalizer(data:number[]) {
    const lo=Math.min(...data),hi=Math.max(...data)
    return (v:number)=>hi===lo?0:(v-lo)/(hi-lo)-.5
}

for (const host of Array.from(document.querySelectorAll<HTMLElement>('.interactive'))) {
    const el=host.querySelector<HTMLElement>('canvas,svg')!
    const canvas=el instanceof HTMLCanvasElement ? el : undefined
    const model:Chart|undefined=canvas && JSON.parse(canvas.dataset.plot!)
    const ctx=canvas?.getContext('2d')
    const diagram=host.querySelector<SVGGElement>('.diagram')
    const view=host.querySelector<SVGSVGElement>('svg')?.viewBox.baseVal
    const xyz=model? [model.x,model.y,model.z!].map(a=>a.map(normalizer(a))):[]
    let yaw=-.72,pitch=.58,zoom=1,tx=0,ty=0
    let frame=0
    function request(){if(!frame)frame=requestAnimationFrame(draw)}
    function draw(){
        frame=0
        if(diagram && view){
            const x=view.x+view.width/2,y=view.y+view.height/2
            diagram.setAttribute('transform',`translate(${x+tx} ${y+ty}) scale(${zoom}) translate(${-x} ${-y})`)
            return
        }
        if(!ctx||!canvas||!model)return
        const c=ctx
        c.clearRect(0,0,960,640)
        const co=Math.cos(yaw),si=Math.sin(yaw),cp=Math.cos(pitch),sp=Math.sin(pitch)
        const project=(x:number,y:number,z:number)=>{
            const d=si*x+co*y
            return {x:480+tx+(co*x-si*y)*480*zoom,y:320+ty-(sp*d+cp*z)*480*zoom,depth:cp*d-sp*z,z}
        }
        const points=xyz[0].map((x,i)=>project(x,xyz[1][i],xyz[2][i]))
        c.lineWidth=1.6
        if(model.kind==='scatter3'){
            for(const p of points.sort((a,b)=>b.depth-a.depth)){
                c.beginPath();c.arc(p.x,p.y,5,0,Math.PI*2);c.fillStyle=`hsl(${190-p.z*170} 78% 52%)`;c.fill()
            }
        }else if(model.kind==='plot3'){
            c.beginPath()
            points.forEach((p,i)=>i?c.lineTo(p.x,p.y):c.moveTo(p.x,p.y))
            c.strokeStyle='#3794ff';c.lineWidth=3;c.stroke()
        }else{
            const r=model.rows!,cols=model.cols!
            const faces=[]
            for(let j=0;j<cols-1;j++)for(let i=0;i<r-1;i++){
                const k=i+j*r
                const face=[points[k],points[k+1],points[k+r+1],points[k+r]]
                faces.push({face,depth:face.reduce((s,p)=>s+p.depth,0),h:face.reduce((s,p)=>s+p.z,0)/4+.5})
            }
            const mesh=model.kind==='mesh'
            const bg=getComputedStyle(document.body).getPropertyValue('--vscode-editor-background').trim()||'#172339'
            for(const {face,h} of faces.sort((a,b)=>b.depth-a.depth)){
                const color=`hsl(${235-190*h} 74% ${38+h*22}%)`
                c.beginPath();face.forEach((p,i)=>i?c.lineTo(p.x,p.y):c.moveTo(p.x,p.y));c.closePath()
                c.fillStyle=mesh?bg:color;c.fill()
                c.lineWidth=mesh?1.8:1;c.strokeStyle=mesh?color:'rgba(15,35,48,.26)';c.stroke()
            }
        }
        c.font='bold 17px sans-serif'
        for(const [i,p] of [project(1,0,0),project(0,1,0),project(0,0,1)].entries()){
            const dx=(p.x-480-tx)/zoom/11,dy=(p.y-320-ty)/zoom/11
            c.strokeStyle=c.fillStyle=['#da694a','#4daa6a','#468ae5'][i]
            c.beginPath();c.moveTo(68,560);c.lineTo(68+dx,560+dy);c.stroke()
            c.fillText('XYZ'[i],62+dx*1.35,566+dy*1.35)
        }
    }
    function action(name:string) {
        if(name==='reset'){yaw=-.72;pitch=.58;zoom=1;tx=0;ty=0}
        else zoom=Math.max(.15,Math.min(16,zoom*(name==='in'?1.18:1/1.18)))
        request()
    }
    host.querySelectorAll<HTMLButtonElement>('button').forEach(btn=>{btn.onclick=()=>action(btn.dataset.action!)})
    let drag:{id:number;x:number;y:number}|undefined
    el.onpointerdown=e=>{
        if(e.button!==0)return
        if((e.target as Element).closest('[data-target]'))return
        el.focus();el.setPointerCapture(e.pointerId);drag={id:e.pointerId,x:e.clientX,y:e.clientY}
    }
    el.onpointermove=e=>{
        if(!drag||drag.id!==e.pointerId)return
        const dx=e.clientX-drag.x,dy=e.clientY-drag.y
        drag.x=e.clientX;drag.y=e.clientY
        if(canvas&&!e.shiftKey){yaw+=dx*.012;pitch+=dy*.012}
        else{
            const scale=(view?.width||960)/Math.max(1,el.clientWidth)
            tx+=dx*scale;ty+=dy*scale
        }
        request()
    }
    el.onpointerup=el.onpointercancel=el.onlostpointercapture=()=>{drag=undefined}
    el.addEventListener('wheel',e=>{e.preventDefault();action(e.deltaY<0?'in':'out')},{passive:false})
    el.ondblclick=()=>action('reset')
    el.onkeydown=e=>{
        const d:Record<string,string>={'+':'in','=':'in','-':'out','0':'reset','Home':'reset'}
        if(d[e.key])action(d[e.key])
        else if(['ArrowRight','ArrowLeft','ArrowUp','ArrowDown'].includes(e.key)){
            const x=Number(e.key==='ArrowRight')-Number(e.key==='ArrowLeft')
            const y=Number(e.key==='ArrowDown')-Number(e.key==='ArrowUp')
            if(canvas&&!e.shiftKey){yaw+=x*.14;pitch+=y*.14}
            else{tx+=x*28;ty+=y*28}
            request()
        }else return
        e.preventDefault()
    }
    draw()
}