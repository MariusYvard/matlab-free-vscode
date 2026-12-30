import { sampleKey } from './ScopeKeys'
import { findEdge } from './ScopeThreshold'
import { intervalInspector } from './ScopeInterval'
import {timeAxis,amplitudeAxis} from './ScopeGeometry'
import {attachExport,measurements} from './Measurements'
import { decodeTraces } from './Binary'
declare function acquireVsCodeApi():{postMessage(message:unknown):void}
type Samples=number[]|Float64Array
interface Trace {scope:string;port:number;source:string;values:Samples}
interface Result {method:string;time:Samples;traces:Trace[];states:number;stepCounts?:{active:number;idle:number}}

const byId=(id:string)=>document.getElementById(id)!
const fmt=(n:number)=>String(+n.toPrecision(5))
const precise=(n:number)=>String(+n.toPrecision(10))
const colors=['#3278ef','#0cad91','#ee8a31','#ab68e6','#e55470','#039ecb']

export function setupScope(select:HTMLSelectElement,api:{postMessage(msg:Record<string,unknown>):void}=acquireVsCodeApi(),stamp?:()=>number){
    attachExport(api)
    const status=byId('status'),scope=byId('scope'),run=byId('simulate') as HTMLButtonElement
    const canvas=byId('wave') as HTMLCanvasElement
    const c=canvas.getContext('2d')!
    const fields=['duration','step','input'].map(id=>byId(id) as HTMLInputElement)
    const hint=status.textContent
    let result:Result|undefined,lo=0,hi=0,cursor=0,drag:number|undefined,fixed=false
    // Both cursors are sample indices, even for irregular time grids. Zoom may
    // hide A but must never move it or change the value used for subtraction.
    let anchor:number|undefined
    const measure=byId('measure'),pin=byId('anchor'),help=byId('scope-help')
    const normalHelp=help.textContent
    function measuring(active:boolean){
        anchor=active?cursor:undefined
        measure.setAttribute('aria-pressed',String(active))
        pin.hidden=!active
        help.textContent=active
            ? 'Flèches pour B · J et K pour les fronts · Avec Maj pour A · R pour relire · Écarts B − A · Échap pour quitter'
            : normalHelp
    }
    measure.onclick=()=>{
        measuring(anchor===undefined)
        fixed=true
        draw()
    }
    pin.onclick=()=>{anchor=cursor;draw()}
    const keep=byId('keep-run') as HTMLButtonElement
    const comparison=byId('comparison')
    const unit=byId('time-unit') as HTMLSelectElement
    const seconds=(value:number,format=precise)=>format(value*Number(unit.value))+' '+unit.selectedOptions[0].text
    unit.onchange=()=>{statsKey='';peakKey='';draw()}
    // Hold one decoded result by reference. Never transfer it back to the engine.
    let saved:{data:Result;system:number;stamp?:number}|undefined
    const channel=byId('channel-ref') as HTMLSelectElement
    let refName=''
    let baseline:Trace[]|undefined
    const errors=byId('error-view'),peak=byId('peak'),summary=byId('peak-reading')
    let residuals:Trace[]|undefined
    let peakIndex=0
    function compare(){
        rangeKey=''
        residuals=undefined
        peakKey=''
        errors.hidden=peak.hidden=summary.hidden=true
        errors.setAttribute('aria-pressed','false')
        baseline=undefined
        comparison.dataset.ready='false'
        keep.setAttribute('aria-pressed',String(!!saved))
        keep.textContent=saved?'Libérer la référence':'Garder la référence'
        const current=result
        const picked=current&&channel.value!==''?current.traces[Number(channel.value)]:undefined
        if(current&&picked){
            refName=picked.scope+' / '+picked.source+' · '+picked.port
            baseline=current.traces.map(()=>picked)
            comparison.dataset.ready='true'
            comparison.textContent='Réf. '+refName+' en tirets · unités brutes'
            errors.hidden=peak.hidden=summary.hidden=false
            return
        }
        if(!saved||!current){comparison.textContent='';return}
        const prior=saved.data
        const title='Réf. '+prior.method
        if(current===prior){comparison.textContent=title+' · relancez une simulation';return}
        if(current.time.length!==prior.time.length||!current.time.every((t,i)=>t===prior.time[i])){
            comparison.textContent=title+' · instants différents, superposition désactivée'
            return
        }
        if(current.traces.length!==prior.traces.length||current.traces.some((s,j)=>{
            const a=prior.traces[j]
            return a.scope!==s.scope||a.source!==s.source||a.port!==s.port||a.values.length!==s.values.length
        })){
            comparison.textContent=title+' · voies différentes, superposition désactivée'
            return
        }
        comparison.dataset.ready='true'
        comparison.textContent=title+' en tirets · '+current.method+' en trait plein'
        refName=prior.method
        baseline=prior.traces
        errors.hidden=peak.hidden=summary.hidden=false
    }
    channel.onchange=()=>{
        statsKey=''
        compare()
        draw()
    }
    keep.onclick=()=>{
        channel.value=''
        if(!result)return
        saved=saved?undefined:{data:result,system:select.selectedIndex,stamp:stamp?.()}
        statsKey=''
        compare()
        draw()
    }
    const hidden=new Set<number>()
    errors.onclick=()=>{
        if(!baseline||!result)return
        const active=errors.getAttribute('aria-pressed')!=='true'
        if(active&&!residuals){
            const reference=baseline
            residuals=result.traces.map((s,j)=>({...s,values:Float64Array.from(s.values,(y,i)=>y-reference[j].values[i])}))
        }
        comparison.textContent=active?result.method+' − '+refName:'Réf. '+refName+' en tirets · '+result.method+' en trait plein'
        errors.setAttribute('aria-pressed',String(active))
        statsKey=''
        draw()
    }
    peak.onclick=()=>{
        if(!baseline)return
        cursor=peakIndex;fixed=true;draw();canvas.focus({preventScroll:true})
    }
    byId('scope-csv').onclick=()=>{
        if(!result)return
        const {traces,time,method}=result
        const headers=['Temps ('+unit.selectedOptions[0].text+')']
        const start=lo,end=hi,multiplier=Number(unit.value)
        const columns:Array<(i:number)=>number>=[i=>time[i]*multiplier]
        traces.forEach((s,j)=>{
            if(hidden.has(j))return
            const name=s.scope+' / '+s.source+' · '+s.port
            headers.push(name+' ('+method+')')
            columns.push(i=>s.values[i])
            const prior=baseline?.[j]
            if(prior){
                headers.push(name+' (réf. '+refName+')',name+' (écart)')
                columns.push(i=>prior.values[i],i=>s.values[i]-prior.values[i])
            }
        })
        function* rows(){
            for(let i=start;i<=end;i++)yield columns.map(col=>col(i))
        }
        measurements('signaux',headers,rows())
    }
    const stats=byId('statistics'),statsButton=byId('stats'),night=byId('night')
    let statsKey='',peakKey=''
    statsButton.onclick=()=>{
        stats.hidden=!stats.hidden
        statsButton.setAttribute('aria-pressed',String(!stats.hidden))
        draw()
    }
    night.onclick=()=>{
        const enabled=scope.classList.toggle('scope-dark')
        night.setAttribute('aria-pressed',String(enabled))
        draw()
    }
    function statistics(traces:Trace[],delta:boolean){
        const key=lo+':'+hi+':'+Array.from(hidden).join(',')
        if(statsKey===key)return
        if(baseline&&result&&peakKey!==key){
            peakKey=key
            let largest=-1,label=''
            peakIndex=lo
            for(const [j,s] of result.traces.entries()){
                if(hidden.has(j))continue
                for(let i=lo;i<=hi;i++){
                    const gap=Math.abs(s.values[i]-baseline[j].values[i])
                    if(gap>largest){largest=gap;peakIndex=i;label=s.source}
                }
            }
            summary.textContent='Max |Δ|  '+precise(largest)+' à '+seconds(result.time[peakIndex])+' · '+label
        }
        if(stats.hidden)return
        statsKey=key
        const body=stats.querySelector('tbody')!
        body.replaceChildren()
        const count=hi-lo+1
        const head=stats.querySelector('thead tr') as HTMLTableRowElement
        if(head.cells.length>6)head.deleteCell(-1)
        if(baseline&&!delta){
            const th=document.createElement('th')
            th.textContent='Max |écart réf.|'
            head.append(th)
        }
        stats.querySelector('caption')!.textContent=count+(delta?' écarts visibles par signal · calcul − référence':' échantillons visibles par signal')
        traces.forEach((s,j)=>{
            if(hidden.has(j))return
            let min=Infinity,max=-Infinity
            for(let i=lo;i<=hi;i++){
                min=Math.min(min,s.values[i])
                max=Math.max(max,s.values[i])
            }
            // Normalisation keeps RMS finite for large or very small signals.
            const scale=Math.max(Math.abs(min),Math.abs(max))||1
            let sum=0,squares=0
            for(let i=lo;i<=hi;i++){
                const v=s.values[i]/scale
                sum+=v;squares+=v*v
            }
            const row=body.insertRow()
            row.insertCell().textContent=s.source+' · '+s.port
            for(const v of [min,max,max-min,sum/count*scale,Math.sqrt(squares/count)*scale])
                row.insertCell().textContent=precise(v)
            if(baseline&&!delta){
                let error=0
                for(let i=lo;i<=hi;i++)error=Math.max(error,Math.abs(s.values[i]-baseline[j].values[i]))
                row.insertCell().textContent=precise(error)
            }
        })
    }
    const clamp=(i:number)=>Math.min(hi,Math.max(lo,i))
    function index(x:number){
        if(!result)return 0
        return timeAxis(result.time,lo,hi,canvas.clientWidth).nearest(x)
    }
    const interval=intervalInspector(byId('interval-panel'),draw)
    const stack=byId('stack')
    stack.onclick=()=>{
        stack.setAttribute('aria-pressed',String(stack.getAttribute('aria-pressed')!=='true'))
        draw()
    }
    let ranges:{min:number;max:number;index:number}[]=[],rangeKey=''
    // One viewport only. Path2D retains every sample including subpixel peaks.
    let pathSize=''
    const paths=new Map<number,Path2D>()
    function draw(){
        if(!result||scope.hidden||!canvas.clientWidth)return
        const {time}=result
        const delta=errors.getAttribute('aria-pressed')==='true'
        const traces=delta?residuals!:result.traces
        const overlay=delta?undefined:baseline
        scope.classList.toggle('residual',delta)
        statistics(traces,delta)
        interval(time,traces,hidden,lo,hi,anchor,cursor,delta)
        const count=traces.length-hidden.size
        const separate=stack.getAttribute('aria-pressed')==='true'&&count>1
        const height=separate?Math.min(3600,count*164+40)+'px':''
        if(canvas.style.height!==height)canvas.style.height=height
        // Cursor motion only changes the readouts. Reuse interval extrema.
        const key=[separate,delta,lo,hi,...hidden].join(':')
        if(rangeKey!==key){
            paths.clear()
            rangeKey=key
            ranges=[]
            traces.forEach((s,j)=>{
                if(hidden.has(j))return
                if(separate||!ranges.length)ranges.push({min:Infinity,max:-Infinity,index:separate?j:-1})
                const r=ranges[ranges.length-1],prior=overlay?.[j].values
                for(let i=lo;i<=hi;i++){
                    const value=s.values[i],other=prior?.[i]??value
                    r.min=Math.min(r.min,value,other)
                    r.max=Math.max(r.max,value,other)
                }
            })
        }
        const w=canvas.clientWidth,h=canvas.clientHeight
        const d=Math.min(2,4096/Math.max(w,h))
        if(canvas.width!==Math.round(w*d)||canvas.height!==Math.round(h*d)){
            canvas.width=Math.round(w*d);canvas.height=Math.round(h*d)
        }
        c.setTransform(d,0,0,d,0,0)
        c.clearRect(0,0,w,h)
        const ink=getComputedStyle(canvas).color
        const {x}=timeAxis(time,lo,hi,w)
        const palette=scope.classList.contains('scope-dark')?['#ffde54','#56cbfa','#ff895f','#aee48a','#ed96ff','#d6e0ff']:colors
        const ticks=w<480?2:5
        c.strokeStyle=c.fillStyle=ink
        c.font='11px system-ui';c.textBaseline='middle'
        c.lineWidth=1;c.setLineDash([])
        for(let i=0;i<=ticks;i++){
            const px=66+(w-100)*i/ticks
            c.globalAlpha=.16;c.beginPath();c.moveTo(px,18);c.lineTo(px,h-32);c.stroke()
            c.globalAlpha=1;c.textAlign='center'
            c.fillText(seconds(time[lo]+(time[hi]-time[lo])*i/ticks,fmt),px,h-13,60)
        }
        const axes=new Map<number,(value:number)=>number>()
        const gap=separate?25:0
        const laneHeight=(h-50+gap)/ranges.length-gap
        for(const [lane,r] of ranges.entries()){
            const top=18+lane*(laneHeight+gap)
            const {y,ticks}=amplitudeAxis(r.min,r.max,delta,top,laneHeight)
            axes.set(r.index,y)
            if(separate){
                c.fillStyle=palette[r.index%palette.length];c.textAlign='left'
                c.font='600 11px system-ui'
                c.fillText((delta?'Δ ':'')+traces[r.index].source+' · '+traces[r.index].port,70,top-9,w-118)
                c.font='11px system-ui';c.fillStyle=ink
            }
            for(const value of ticks){
                const py=y(value)
                c.globalAlpha=value===0?.45:.16
                c.beginPath();c.moveTo(66,py);c.lineTo(w-34,py);c.stroke()
                c.globalAlpha=1;c.textAlign='right';c.fillText(fmt(value),59,py,54)
            }
        }
        const size=w+':'+h
        if(pathSize!==size){paths.clear();pathSize=size}
        const cache=(hi-lo+1)*count*(overlay?2:1)<=500000&&typeof Path2D!=='undefined'
        function stroke(id:number,values:Samples,y:(v:number)=>number){
            if(!cache){
                c.beginPath()
                for(let i=lo;i<=hi;i++)c.lineTo(x(i),y(values[i]))
                c.stroke()
                return
            }
            let path=paths.get(id)
            if(!path){
                path=new Path2D()
                path.moveTo(x(lo),y(values[lo]))
                for(let i=lo+1;i<=hi;i++)path.lineTo(x(i),y(values[i]))
                paths.set(id,path)
            }
            c.stroke(path)
        }
        const samples=byId('samples')
        samples.replaceChildren()
        const a=anchor,visible=a!==undefined&&a>=lo&&a<=hi
        if(visible){
            c.fillStyle=ink;c.globalAlpha=.05
            c.fillRect(x(a),18,x(cursor)-x(a),h-50)
            c.globalAlpha=1
        }
        traces.forEach((s,j)=>{
            if(hidden.has(j))return
            const y=axes.get(separate?j:-1)!
            const color=palette[j%palette.length]
            const button=byId('signals').children[j] as HTMLElement|undefined
            if(button)button.style.borderLeftColor=color
            c.strokeStyle=color
            if(overlay){
                c.lineWidth=1.6;c.setLineDash([6,4]);c.globalAlpha=.72
                stroke(~j,overlay[j].values,y)
                c.globalAlpha=1
            }
            c.lineWidth=2;c.setLineDash(!baseline&&j%2?[6,4]:[])
            stroke(j,s.values,y)
            if(visible){
                c.setLineDash([])
                c.strokeRect(x(a)-5,y(s.values[a])-5,10,10)
            }
            c.fillStyle=color;c.beginPath();c.arc(x(cursor),y(s.values[cursor]),4,0,Math.PI*2);c.fill()
            const readout=document.createElement('span')
            if(a===undefined)readout.textContent=s.source+'  '+fmt(s.values[cursor])
            else{
                const start=s.values[a],end=s.values[cursor]
                readout.textContent=`${s.source} · A ${precise(start)} · B ${precise(end)}`
                const diff=document.createElement('b')
                diff.className='difference'
                diff.textContent='Δy = '+precise(end-start)
                readout.append(document.createTextNode(' '),diff)
            }
            if(delta)readout.prepend('Δ ')
            if(overlay){
                const delta=document.createElement('b')
                delta.className='error-sample'
                delta.textContent='Écart réf. '+precise(s.values[cursor]-overlay[j].values[cursor])
                readout.append(delta)
            }
            readout.style.borderColor=color
            samples.append(readout)
        })
        c.lineWidth=1;c.strokeStyle=c.fillStyle=ink
        if(a!==undefined){
            c.font='bold 11px system-ui'
            if(visible){
                c.setLineDash([4,3]);c.beginPath();c.moveTo(x(a),18);c.lineTo(x(a),h-32);c.stroke()
                c.textAlign=a<=cursor?'right':'left'
                c.fillText('A',x(a)+(a<=cursor?-3:3),10)
            }
            c.textAlign=a<=cursor?'left':'right'
            c.fillText('B',x(cursor)+(a<=cursor?3:-3),10)
        }
        c.setLineDash([]);c.globalAlpha=.6
        c.beginPath();c.moveTo(x(cursor),18);c.lineTo(x(cursor),h-32);c.stroke()
        if(drag!==undefined){
            c.globalAlpha=.15;c.fillStyle=colors[0];c.fillRect(x(drag),18,x(cursor)-x(drag),h-50)
        }
        c.globalAlpha=1
        byId('range').textContent=fmt(time[lo]*Number(unit.value))+' – '+seconds(time[hi],fmt)
        byId('time').textContent=a===undefined
            ? `t = ${seconds(time[cursor],fmt)}`+(fixed?' · fixé':'')
            : `A ${seconds(time[a])}${visible?'':' (hors vue)'} · B ${seconds(time[cursor])} · Δt = ${seconds(time[cursor]-time[a])}`
    }
    function fit(){
        if(!result)return
        lo=0;hi=result.time.length-1;cursor=hi;fixed=false;drag=undefined
        measuring(false)
        draw()
    }
    function display(data:Result){
        result=data
        channel.replaceChildren(new Option('Essai mémorisé ou aucun',''))
        channel.parentElement!.hidden=data.traces.length<2
        data.traces.forEach((s,i)=>channel.add(new Option(s.scope+' / '+s.source+' · '+s.port,String(i))))
        stack.hidden=data.traces.length<2||data.traces.length>22
        if(stack.hidden)stack.setAttribute('aria-pressed','false')
        const counts=data.stepCounts,info=byId('step-counts')
        info.hidden=!counts
        info.textContent=counts?counts.active+' pas actifs · '+counts.idle+' au repos':''
        compare()
        statsKey=''
        scope.hidden=false
        hidden.clear()
        const signals=byId('signals')
        signals.replaceChildren()
        data.traces.forEach((s,j)=>{
            const button=document.createElement('button')
            button.textContent=`${s.scope} · ${s.port}  /  ${s.source}`
            button.style.borderLeftColor=colors[j%colors.length]
            button.setAttribute('aria-pressed','true')
            button.onclick=()=>{
                if(hidden.has(j))hidden.delete(j)
                else if(hidden.size+1<data.traces.length)hidden.add(j)
                button.setAttribute('aria-pressed',String(!hidden.has(j)))
                draw()
            }
            signals.append(button)
        })
        fit()
    }
    byId('fit').onclick=fit
    byId('dismiss').onclick=()=>scope.hidden=true
    canvas.ondblclick=fit
    canvas.onpointerdown=e=>{
        if(e.button!==0)return
        if(e.shiftKey&&anchor!==undefined){
            anchor=index(e.offsetX);draw();return
        }
        canvas.setPointerCapture(e.pointerId)
        drag=cursor=index(e.offsetX);draw()
    }
    canvas.onpointermove=e=>{
        if(!fixed||drag!==undefined){cursor=index(e.offsetX);draw()}
    }
    canvas.onpointerup=e=>{
        if(drag===undefined)return
        cursor=index(e.offsetX)
        if(cursor!==drag){
            lo=Math.min(cursor,drag);hi=Math.max(cursor,drag);fixed=anchor!==undefined
        }else fixed=anchor!==undefined||!fixed
        drag=undefined;draw()
    }
    canvas.onpointercancel=()=>{drag=undefined;draw()}
    let repeats=0
    canvas.onkeydown=e=>{
        if(!result||e.ctrlKey||e.altKey||e.metaKey)return
        const key=e.key.toLowerCase()
        if(key==='r'){
            e.preventDefault()
            if(!e.repeat){
                const values=Array.from(byId('samples').children,node=>node.textContent).join('. ')
                const text=byId('time').textContent+'. '+values
                byId('scope-repeat').textContent=(++repeats%2?'Mesure. ':'Lecture. ')+text
                    .replace(/Δt =/g,'écart de temps').replace(/Δy =/g,'écart de valeur')
            }
            return
        }
        if(key==='home'||key==='0')fit()
        else if(key==='m'||(key==='escape'&&anchor!==undefined)){
            if(!e.repeat)measure.click()
            e.preventDefault();return
        }else if(['+','=','-'].includes(key)){
            if(result.time.length===1)return
            const end=result.time.length-1
            const size=Math.max(1,Math.min(end,Math.round((hi-lo)*(key==='-'?2:.5))))
            lo=Math.max(0,Math.min(end-size,cursor-Math.floor(size/2)));hi=lo+size
        }else{
            const traces=errors.getAttribute('aria-pressed')==='true'?residuals!:result.traces
            const trace=traces.find((_,i)=>!hidden.has(i))
            if(!trace)return
            const moveA=e.shiftKey&&anchor!==undefined
            if(key==='j'||key==='k'){
                e.preventDefault()
                const active=!byId('interval-panel').hidden &&
                    (byId('interval-mode') as HTMLSelectElement).value!=='summary'
                const threshold=active?(byId('interval-threshold') as HTMLInputElement).valueAsNumber:0
                const edge=findEdge(result.time,trace.values,moveA?anchor!:cursor,moveA?0:lo,
                    moveA?result.time.length-1:hi,key==='k'?1:-1,threshold)
                if(edge){
                    fixed=true
                    if(moveA)anchor=edge.index
                    else cursor=edge.index
                }
                draw()
                const message=!Number.isFinite(threshold)?'Saisissez un seuil fini':!edge?
                    (key==='j'?'Aucun front précédent':'Aucun front suivant'):
                    (edge.rising?'Front montant':'Front descendant')+' à '+seconds(edge.time)+' · '+trace.source+
                        ' · seuil '+precise(threshold)
                byId('time').append(' · '+message)
                return
            }
            const next=sampleKey(key,moveA?anchor!:cursor,moveA?0:lo,moveA?result.time.length-1:hi,trace.values)
            if(next===undefined)return
            fixed=true
            if(moveA)anchor=next
            else cursor=next
        }
        e.preventDefault();draw()
    }
    new ResizeObserver(draw).observe(canvas)
    new MutationObserver(draw).observe(document.body,{attributes:true})
    const groups=Array.from(document.querySelectorAll<HTMLElement>('.bindings'))
    const parameters=Array.from(document.querySelectorAll<HTMLInputElement>('.bindings input'))
    const solver=byId('solver') as HTMLSelectElement
    const pull=document.getElementById('pull-params') as HTMLButtonElement|null
    const store=document.getElementById('store-traces') as HTMLButtonElement|null
    const busy=(value:boolean)=>{
        if(pull)pull.disabled=value
        if(store)store.disabled=value
        solver.disabled=value
        run.disabled=select.disabled=value
        fields.concat(parameters).forEach(input=>input.disabled=value)
    }
    const reset=()=>{
        interval([],[],hidden,0,0,undefined,0,false)
        byId('input-label').hidden=document.querySelectorAll<HTMLElement>('.system')[select.selectedIndex]?.dataset.inport!=='true'
        result=undefined;scope.hidden=true
        if(saved&&(saved.system!==select.selectedIndex||saved.stamp!==stamp?.()))saved=undefined
        baseline=undefined;residuals=undefined
        groups.forEach((g,i)=>g.hidden=i!==select.selectedIndex||!g.childElementCount)
        if(pull)pull.hidden=groups[select.selectedIndex].hidden
        if(store)store.hidden=true
        status.textContent=groups[select.selectedIndex].hidden?hint:'Renseignez les paramètres du système. Ces valeurs restent dans ce panneau.'
    }
    fields.concat(parameters).forEach(field=>field.oninput=reset)
    solver.onchange=reset
    run.onclick=()=>{
        const [duration,step,input]=fields.map(field=>field.valueAsNumber)
        if(![duration,step,input].every(Number.isFinite)||duration<=0||step<=0||step>duration||duration/step>20000){
            status.textContent='Vérifiez les valeurs. Le pas doit être positif et donner entre 1 et 20 000 intervalles.'
            return
        }
        const values=[]
        for(const field of Array.from(groups[select.selectedIndex].querySelectorAll('input'))){
            if(/^(Signal|Coeffs|LTI|Matrix):/.test(field.name)){values.push(field.value.trim());continue}
            if(!Number.isFinite(field.valueAsNumber)){
                status.textContent='Valeur numérique requise pour '+field.name
                field.focus()
                return
            }
            values.push(field.valueAsNumber)
        }
        if(store)store.hidden=true
        busy(true);status.textContent='Simulation en cours…'
        api.postMessage({type:'simulate',index:select.selectedIndex,duration,step,input,values,solver:solver.value})
    }
    window.addEventListener('message',({data})=>{
        if(data?.type==='workspace'&&pull&&store){
            busy(false)
            if(data.index!==select.selectedIndex)return
            if(data.bindings){
                reset()
                for(const field of Array.from(groups[data.index].querySelectorAll('input'))){
                    if(Object.prototype.hasOwnProperty.call(data.bindings,field.name))field.value=String(data.bindings[field.name])
                }
            }
            if(data.stored)store.hidden=true
            status.textContent=data.message
            return
        }
        if(data?.type!=='result')return
        busy(false)
        if(data.index!==select.selectedIndex||(stamp&&stamp()!==data.stamp))return
        if(data.error){
            scope.hidden=true
            status.textContent='Simulation indisponible · '+data.error
            return
        }
        try {
            const report=data.frame===undefined ? data.result : decodeTraces(new Uint8Array(data.frame),true)
            if(store)store.hidden=!report.traces.some((tr:{variable?:string})=>tr.variable)
            display(report)
            status.textContent=`${report.method} · ${report.states} état${report.states===1?'':'s'} · ${report.time.length} échantillons par signal`
        } catch {
            result=undefined
            scope.hidden=true
            if(store)store.hidden=true
            status.textContent='Résultat de simulation invalide. Relancez le calcul.'
        }
    })
    if(pull)pull.onclick=()=>{busy(true);api.postMessage({type:'pullBindings',index:select.selectedIndex})}
    if(store)store.onclick=()=>{busy(true);api.postMessage({type:'storeTraces',index:select.selectedIndex})}
    return reset
}
