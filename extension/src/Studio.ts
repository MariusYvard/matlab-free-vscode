import { catalog,encode,makeBlock,ports,type Model } from './BlockModel'
import { attachLibrary } from './Library'
import { setupScope } from './Scope'
declare function acquireVsCodeApi():{postMessage(message:unknown):void}

const field=(id:string)=>document.getElementById(id) as HTMLInputElement
const texts:Record<string,string>={gainval:'Gain',X0:'État initial',Time:'Instant (s)',Before:'Avant',After:'Après',Value:'Valeur',Gain:'Gain',Inputs:'Signes',Numerator:'Numérateur',Denominator:'Dénominateur',InitialCondition:'État initial',NumInputPorts:'Entrées',SampleTime:'Période (s)',Amplitude:'Amplitude',Frequency:'Pulsation (rad/s)',Phase:'Phase (rad)',Bias:'Décalage',LowerLimit:'Minimum',UpperLimit:'Maximum',P:'Proportionnel',I:'Intégral',D:'Dérivé',N:'Filtre N'}
const esc=(v:string)=>v.replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/"/g,'&quot;')
const snap=(v:number)=>Math.max(0,Math.min(4000,Math.round(v/10)*10))
export function studio(select:HTMLSelectElement){
    const api=acquireVsCodeApi()
    const area=field('board'),sheet=field('sheet'),tools=field('tools'),notice=field('notice')
    const save=field('save-model'),guide=field('guide')
    let model:Model={blocks:[],wires:[]}
    let selected=-1,from=-1,stamp=0,version=0,sent=0,saving=false,locked=true
    let zoom=1
    function magnify(ratio:number){
        zoom=Math.min(2,Math.max(.25,ratio))
        sheet.style.transform='scale('+zoom+')'
        field('fit-board').textContent=Math.round(zoom*100)+' %'
    }
    field('smaller').onclick=()=>magnify(zoom/1.2)
    field('bigger').onclick=()=>magnify(zoom*1.2)
    field('fit-board').onclick=()=>{
        magnify(Math.min(1,area.clientWidth/Math.max(1,...model.blocks.map(b=>b.x+170)),area.clientHeight/Math.max(1,...model.blocks.map(b=>b.y+130))))
        area.scrollTo(0,0)
    }
    const reset=setupScope(select,{postMessage(msg){api.postMessage({...msg,stamp,model})}},()=>stamp)
    const send=()=>{
        if(locked||sent)return
        sent=stamp
        notice.textContent='Modification…'
        api.postMessage({type:'edit',model,version,stamp})
    }
    const edit=(change:(m:Model)=>void)=>{
        if(locked)return
        const candidate=structuredClone(model)
        change(candidate)
        try{encode(candidate)}catch(e){
            inspect()
            guide.textContent=(e as Error).message+' Modification refusée.'
            return
        }
        model=candidate;stamp++;from=-1
        reset();render();send()
    }
    function add(kind:string,dropX?:number,dropY?:number){
        if(locked)return
        const x=snap(area.scrollLeft/zoom+40),y=snap(area.scrollTop/zoom+40)
        let i=0,left=dropX===undefined?x:snap(dropX),top=dropY===undefined?y:snap(dropY)
        const cols=Math.max(1,Math.floor(area.clientWidth/zoom/170))
        while(model.blocks.some(b=>Math.abs(b.x-left)<150&&Math.abs(b.y-top)<85)&&i<160){
            left=snap(x+i%cols*180);top=snap(y+Math.floor(i/cols)*100);i++
        }
        if(i===160||model.blocks.length>=100){guide.textContent='Espace insuffisant ou limite de 100 blocs atteinte.';return}
        const b=makeBlock(kind,left,top)
        let n=2
        while(model.blocks.some(other=>other.name===b.name))b.name=catalog[kind].label+' '+n++
        selected=model.blocks.length
        edit(m=>m.blocks.push(b))
        sheet.querySelector('.chosen')?.scrollIntoView({block:'nearest',inline:'nearest'})
    }
    attachLibrary(area,add,()=>zoom)
    function remove(){
        if(selected<0)return
        const i=selected
        selected=-1
        edit(m=>{
            m.blocks.splice(i,1)
            m.wires=m.wires.filter(([a,b])=>a!==i&&b!==i).map(([a,b,p])=>[a>i?a-1:a,b>i?b-1:b,p])
        })
    }
    function inspect(){
        const b=model.blocks[selected]
        if(!b){tools.innerHTML='<h3>Propriétés</h3><div class="placeholder">Sélectionnez un bloc pour changer son nom ou ses paramètres.</div>';return}
        const props=Object.entries({Name:b.name,...b.params})
        tools.innerHTML=`<h3>${catalog[b.kind].label}</h3>${props.map(([key,v])=>`<label>${texts[key]||'Nom'}${key==='Inputs'||key==='NumInputPorts'?`<select data-key="${key}">${(key==='Inputs'?['++','+-','-+','--']:['1','2','3','4']).map(t=>`<option ${t===v?'selected':''}>${t}</option>`).join('')}</select>`:`<input data-key="${key}" value="${esc(v)}" maxlength="${key==='Name'?40:120}">`}</label>`).join('')}<button id="remove-block">Supprimer le bloc</button>`
        field('remove-block').onclick=remove
        tools.querySelectorAll<HTMLInputElement>('[data-key]').forEach(input=>{
            input.onkeydown=e=>{if(e.key==='Enter')input.blur()}
            input.onchange=()=>{
                const k=input.dataset.key!,v=input.value.trim()
                edit(m=>{
                    const block=m.blocks[selected]
                    if(k==='Name')block.name=v
                    else block.params[k]=v
                    m.wires=m.wires.filter(([,to,p])=>to!==selected||p<=ports(block))
                })
            }
        })
    }
    const yPort=(n:number,p:number)=>64*p/(n+1)
    function lines(){
        const wires=field('wires')
        wires.innerHTML=`<defs><marker id="tip" markerWidth="7" markerHeight="7" refX="6" refY="3" orient="auto"><path fill="currentColor" d="M0 0L6 3L0 6Z"/></marker></defs>`+model.wires.map(([a,b,p],i)=>{
            const src=model.blocks[a],dst=model.blocks[b]
            const x=src.x+137,y=src.y+32,end=dst.x-9,py=dst.y+yPort(ports(dst),p)
            const bend=x+32<end?`H${(x+end)/2} V${py}`:`h18 V${Math.max(src.y,dst.y)+86+(i%4)*10} H${end-18} V${py}`
            const d=`M${x} ${y} ${bend} H${end}`
            return `<g data-wire="${i}" tabindex="0" role="button" aria-label="Déconnecter ${esc(src.name)} de ${esc(dst.name)}"><path class="wire" d="${d}" marker-end="url(#tip)"/><path class="hit" d="${d}"><title>Cliquer pour déconnecter</title></path></g>`
        }).join('')
    }
    function render(){
        const b=model.blocks
        sheet.style.width=Math.max(960,...b.map(x=>x.x+220))+'px'
        sheet.style.height=Math.max(350,...b.map(x=>x.y+165))+'px'
        guide.textContent=from<0?'Glissez un bloc sur la grille. Pour relier deux blocs, cliquez sur la sortie puis sur l’entrée.':'Départ · '+b[from].name+'   →   Choisissez une entrée ou appuyez sur Échap.'
        field('total').textContent=`${b.length} bloc${b.length===1?'':'s'} · ${model.wires.length} liaison${model.wires.length===1?'':'s'}`
        sheet.innerHTML='<svg id="wires"></svg>'+(b.length?'':'<div class="empty">Glissez un bloc ici ou double-cliquez sur la grille.</div>')+b.map((node,i)=>{
            const spec=catalog[node.kind],count=ports(node)
            const label=({Gain:'× '+node.params.Gain,Constant:node.params.Value,Sum:node.params.Inputs,TransferFcn:node.params.Numerator+' / '+node.params.Denominator,Step:'↱ '+node.params.After+' à '+node.params.Time+' s'} as Record<string,string>)[node.kind]||spec.symbol
            const pin=(p:number)=>`<button class="pin ${p?'in':'out'} ${(p?model.wires.some(([,to,k])=>to===i&&k===p):from===i)?'lit':''}" style="top:${p?yPort(count,p):32}px" aria-label="${p?'Entrée '+p:'Sortie'} · ${esc(node.name)}" data-pin="${p}"></button>`
            return `<div data-box="${i}" class="box ${selected===i?'chosen':''}" style="left:${node.x}px;top:${node.y}px">
            <button class="body" title="${esc(node.name)}" data-kind="${node.kind}"><strong>${esc(node.name)}</strong><span>${esc(label)}</span></button>
            ${Array.from({length:count},(_,j)=>pin(j+1)).join('')}${node.kind!=='Scope'?pin(0):''}</div>`
        }).join('')
        lines();inspect()
    }
    const focusBlock=()=>sheet.querySelector<HTMLButtonElement>('.chosen .body')?.focus({preventScroll:true})
    sheet.onclick=e=>{
        const target=e.target as Element
        const wire=target.closest<SVGElement>('[data-wire]')
        if(wire){edit(m=>m.wires.splice(Number(wire.dataset.wire),1));return}
        const box=target.closest<HTMLElement>('[data-box]')
        if(!box){
            from=selected=-1
            sheet.querySelector('.chosen')?.classList.remove('chosen')
            sheet.querySelector('.out.lit')?.classList.remove('lit')
            guide.textContent='Double-cliquez sur la grille pour ajouter un bloc à cet endroit.'
            inspect()
            return
        }
        const i=Number(box.dataset.box)
        const pin=target.closest<HTMLButtonElement>('[data-pin]')
        if(pin){
            const p=Number(pin.dataset.pin)
            if(!p){from=from===i?-1:i;render();sheet.querySelector<HTMLButtonElement>(`[data-box="${i}"] .out`)?.focus();return}
            if(from<0){guide.textContent='Sélectionnez d’abord une sortie à droite d’un bloc.';return}
            edit(m=>{
                m.wires=m.wires.filter(([,to,k])=>to!==i||k!==p)
                m.wires.push([from,i,p])
            })
            return
        }
        selected=i;from=-1;render();focusBlock()
    }
    sheet.onkeydown=e=>{
        const el=e.target as Element
        const wire=el.closest<SVGElement>('[data-wire]')
        if(wire&&['Enter',' ','Delete','Backspace'].includes(e.key)){e.preventDefault();edit(m=>m.wires.splice(Number(wire.dataset.wire),1));return}
        const box=el.closest<HTMLElement>('[data-box]')
        if(!box)return
        if(e.key==='Escape'){from=-1;render();return}
        if(e.key==='Delete'||e.key==='Backspace'){e.preventDefault();selected=Number(box.dataset.box);remove();return}
        if(e.key.startsWith('Arrow')){
            e.preventDefault();selected=Number(box.dataset.box)
            edit(m=>{
                const b=m.blocks[selected]
                b.x=snap(b.x+10*(Number(e.key==='ArrowRight')-Number(e.key==='ArrowLeft')))
                b.y=snap(b.y+10*(Number(e.key==='ArrowDown')-Number(e.key==='ArrowUp')))
            })
            focusBlock()
        }
    }
    sheet.onpointerdown=e=>{
        const body=(e.target as Element).closest<HTMLElement>('.body')
        if(!body||e.button!==0)return
        const box=body.parentElement!,i=Number(box.dataset.box)
        const b=model.blocks[i],x=b.x,y=b.y
        body.setPointerCapture(e.pointerId)
        body.onpointermove=event=>{
            b.x=snap(x+(event.clientX-e.clientX)/zoom);b.y=snap(y+(event.clientY-e.clientY)/zoom)
            box.style.left=b.x+'px';box.style.top=b.y+'px'
            lines()
        }
        body.onpointerup=body.onpointercancel=event=>{
            body.onpointermove=null
            if(event.type==='pointercancel'){b.x=x;b.y=y;render();return}
            if(x===b.x&&y===b.y)return
            selected=i
            edit(()=>{})
        }
    }
    document.addEventListener('keydown',e=>{
        if(e.key==='Escape'&&from>=0){from=-1;render()}
        if((e.ctrlKey||e.metaKey)&&e.key.toLowerCase()==='s'){
            e.preventDefault()
            if(document.activeElement instanceof HTMLInputElement)document.activeElement.blur()
            save.click()
        }
    })
    save.onclick=()=>{if(sent){saving=true;return}api.postMessage({type:'save'})}
    window.addEventListener('message',({data})=>{
        if(data.type==='load'){
            locked=false;sent=0;stamp++;version=data.version;model=data.model;selected=from=-1
            notice.textContent='Synchronisé';reset();render();if(zoom===1&&model.blocks.length&&area.clientWidth<800)field('fit-board').click()
        }else if(data.type==='ack'&&data.stamp===sent){
            version=data.version;sent=0
            if(stamp!==data.stamp){send();return}
            if(saving){saving=false;api.postMessage({type:'save'})}
            notice.textContent='Modifié'
        }else if(data.type==='locked'){
            locked=true;guide.textContent=data.error;notice.textContent='Lecture seule'
        }else if(data.type==='saved')notice.textContent=data.ok?'Enregistré':'Enregistrement annulé'
        for(const id of ['sheet','tools','library','save-model','simulate'])field(id).inert=locked
    })
    api.postMessage({type:'ready'})
}