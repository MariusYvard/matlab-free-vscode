import { measurements } from './Measurements'
import { cycleStats,thresholdStats } from './ScopeThreshold'

type Vector=ArrayLike<number>
type Channel={source:string;scope:string;port:number;values:Vector}

// Integrate the polyline drawn by the Scope, not a series at a presumed
// constant sampling rate. Normalize both axes before forming products.
export function intervalStats(t:Vector,y:Vector,a:number,b:number){
    const first=Math.min(a,b),last=Math.max(a,b)
    const duration=t[last]-t[first]
    if(!(duration>0)||!Number.isFinite(duration))return
    let scale=0
    for(let i=first;i<=last;i++){
        if(!Number.isFinite(y[i])||!Number.isFinite(t[i])||(i>first&&t[i]<t[i-1]))return
        scale=Math.max(scale,Math.abs(y[i]))
    }
    const divisor=scale||1
    let mean=0,meanError=0,square=0,squareError=0
    for(let i=first;i<last;i++){
        const w=(t[i+1]-t[i])/duration,u=y[i]/divisor,v=y[i+1]/divisor
        // Integral of a linear segment squared, including zero crossings.
        const m=w*(u+v)/2-meanError,q=w*(u*u+u*v+v*v)/3-squareError
        const next=mean+m,nextQ=square+q
        meanError=next-mean-m;squareError=nextQ-square-q
        mean=next;square=nextQ
    }
    const average=scale*Math.max(-1,Math.min(1,mean))
    const rms=scale*Math.sqrt(Math.min(1,square))
    const diff=y[b]-y[a],dt=t[b]-t[a]
    const slope=Number.isFinite(diff)?diff/dt:y[b]/dt-y[a]/dt
    return {duration,average,rms,integral:average*duration,slope}
}

export function intervalInspector(root:HTMLElement,redraw:()=>void){
    const toggle=document.getElementById('interval-toggle')!
    const body=root.querySelector('tbody')!,caption=root.querySelector('caption')!
    const save=root.querySelector('button')!
    const mode=root.querySelector<HTMLSelectElement>('#interval-mode')!
    const threshold=root.querySelector<HTMLInputElement>('#interval-threshold')!
    const rule=root.querySelector<HTMLElement>('#interval-rule')!
    const headers=Array.from(root.querySelectorAll('th')).slice(1)
    const summary=headers.map(h=>h.textContent)
    const edges=['Montées','Descentes','Premier front (s)','Temps au-dessus (s)']
    const cycles=['Cycles complets','Période moyenne (s)','Fréquence (Hz)','Rapport cyclique (%)']
    const edgeRule=rule.textContent
    mode.onchange=()=>{
        const active=mode.value!=='summary'
        threshold.parentElement!.hidden=rule.hidden=!active
        const labels=mode.value==='cycles'?cycles:active?edges:summary
        rule.textContent=mode.value==='cycles'
            ?'Entre deux fronts montants. Le rapport cyclique mesure la part du temps au-dessus du seuil.'
            :edgeRule
        headers.forEach((h,i)=>h.textContent=labels[i])
        redraw()
    }
    threshold.oninput=redraw
    toggle.onclick=()=>{
        root.hidden=!root.hidden
        if(root.hidden){previous=undefined;save.onclick=null;body.replaceChildren()}
        toggle.setAttribute('aria-expanded',String(!root.hidden))
        redraw()
    }
    let previous:Channel[]|undefined,key=''
    const show=(v:number)=>Number.isFinite(v)?String(+v.toPrecision(8)):'hors plage'
    return (time:Vector,traces:Channel[],hidden:Set<number>,lo:number,hi:number,a:number|undefined,b:number,delta:boolean)=>{
        if(!time.length){previous=undefined;save.onclick=null;body.replaceChildren();return}
        if(root.hidden)return
        const left=a??lo,right=a===undefined?hi:b
        const crossings=mode.value!=='summary'
        const level=crossings?threshold.valueAsNumber:0
        const current=[left,right,a!==undefined,delta,mode.value,level,...hidden].join(':')
        if(previous===traces&&key===current)return
        key=current;previous=traces
        const title=(a===undefined?'Fenêtre visible':'Entre A et B')+(delta?' · écarts':'')
        const start=Math.min(left,right),end=Math.max(left,right)
        const message=title+' · '+show(time[start])+' à '+show(time[end])+' s · '+(end-start+1)+' points'
        body.replaceChildren()
        save.disabled=true
        if(crossings&&!Number.isFinite(level)){
            caption.textContent=message+' · saisissez un seuil fini'
            return
        }
        caption.textContent=message+(crossings?' · seuil '+show(level):'')+
            (time[start]===time[end]?' · écartez les bornes pour mesurer':'')
        traces.forEach((s,j)=>{
            if(hidden.has(j))return
            const row=body.insertRow(),name=s.scope+' / '+s.source+' · '+s.port
            row.insertCell().textContent=name
            const stats=mode.value==='cycles'?cycleStats(time,s.values,left,right,level):
                crossings?thresholdStats(time,s.values,left,right,level):intervalStats(time,s.values,left,right)
            if(!stats){
                const cell=row.insertCell()
                cell.colSpan=4;cell.textContent='Durée nulle ou données invalides'
                return
            }
            if('count' in stats&&!stats.count){
                row.insertCell().textContent='0'
                const cell=row.insertCell()
                cell.colSpan=3;cell.textContent='Deux fronts montants distincts requis'
                return
            }
            const values='count' in stats?[stats.count,stats.period,stats.frequency,stats.duty]:
                'up' in stats?[stats.up,stats.down,stats.firstEdge,stats.above]:
                [stats.average,stats.rms,stats.integral,stats.slope]
            for(const value of values)row.insertCell().textContent=value===undefined?'Aucun':show(value)
        })
        save.disabled=!Number.isFinite(time[end]-time[start])||time[end]<=time[start]
        const visible=traces.filter((_,i)=>!hidden.has(i))
        save.onclick=()=>{
            const headers=['Temps (s)',...visible.map(s=>(delta?'Écart ':'')+s.scope+' / '+s.source+' · '+s.port)]
            function* rows(){
                for(let i=start;i<=end;i++)yield [time[i],...visible.map(s=>s.values[i])]
            }
            measurements('intervalle',headers,rows())
        }
    }
}
