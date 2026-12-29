import { catalog,encode,isStepped,makeBlock,ports,options,resizePorts,boundary,outputs,tableDefaults,type Model,type Block } from './BlockModel'
import { arrange } from './ImportModel'
import { attachLibrary,blockGlyph } from './Library'
import { setupScope } from './Scope'
declare function acquireVsCodeApi():{postMessage(message:unknown):void}

const field=(id:string)=>document.getElementById(id) as HTMLInputElement
const texts:Record<string,string>={Expr:'Expression de u',InputSignalNames:'Canaux',OutputSignals:'Canaux de sortie',Outputs:'Sorties',DelayLength:'Retard (pas)',Function:'Fonction',Operator:'Opérateur',const:'Seuil',relop:'Comparaison',Threshold:'Seuil',Criteria:'Critère',gainval:'Gain',X0:'État initial',Time:'Instant (s)',Before:'Avant',After:'Après',Value:'Valeur',Gain:'Gain',Inputs:'Signes',Numerator:'Numérateur',Denominator:'Dénominateur',InitialCondition:'État initial',NumInputPorts:'Entrées',SampleTime:'Période (s)',Amplitude:'Amplitude',Frequency:'Pulsation (rad/s)',Phase:'Phase (rad)',Bias:'Décalage',LowerValue:'Début de zone morte',UpperValue:'Fin de zone morte',LowerLimit:'Minimum',UpperLimit:'Maximum',P:'Proportionnel',I:'Intégral',D:'Dérivé',N:'Filtre N'}
const esc=(v:string)=>v.replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/"/g,'&quot;')
Object.assign(texts,{
    Zeros:'Zéros réels',Poles:'Pôles réels',
    ArmatureR:'Résistance (Ω)',ArmatureL:'Inductance (H)',MotorK:'Constante moteur (N·m/A)',
    Inertia:'Inertie (kg·m²)',Friction:'Frottement (N·m·s/rad)',InitialCurrent:'Courant initial (A)',
    InitialSpeed:'Vitesse initiale (rad/s)',MotorOutput:'Grandeur mesurée',LoadTorque:'Couple de charge (N·m)',
    BreakpointsForDimension1:'Axe 1 (lignes)',BreakpointsForDimension2:'Axe 2 (colonnes)',
    BreakpointsSpecification:'Définition des axes',BreakpointsForDimension1FirstPoint:'Début de l’axe 1',
    BreakpointsForDimension2FirstPoint:'Début de l’axe 2',BreakpointsForDimension1Spacing:'Pas de l’axe 1',
    BreakpointsForDimension2Spacing:'Pas de l’axe 2',
    Table:'Valeurs',InterpMethod:'Interpolation',ExtrapMethod:'Hors des axes',
    QuantizationInterval:'Pas de quantification',OnSwitchValue:'Seuil de montée',OffSwitchValue:'Seuil de descente',
    OnOutputValue:'Sortie active',OffOutputValue:'Sortie inactive',BacklashWidth:'Largeur du jeu',
    InitialOutput:'Sortie initiale',RisingSlewLimit:'Pente maximale',FallingSlewLimit:'Pente minimale',DelayTime:'Retard (s)'
})
const snap=(v:number)=>Math.max(0,Math.min(4000,Math.round(v/10)*10))
import {paintPath,type RouteMode} from './SignalPath'

export function studio(select:HTMLSelectElement){
    let traceMode:RouteMode|null=null
    const api=acquireVsCodeApi()
    const area=field('board'),sheet=field('sheet'),tools=field('tools'),notice=field('notice')
    const save=field('save-model'),guide=field('guide')
    let model:Model={blocks:[],wires:[]}
    let selected=-1,from=-1,stamp=0,version=0,sent=0,saving=false,locked=true
    let root=model,route:number[]=[],sourcePort=1
    type Snapshot={root:Model;route:number[]}
    const past:Snapshot[]=[],future:Snapshot[]=[]
    const locate=(tree:Model)=>route.reduce((s,i)=>s.blocks[i].child!,tree)
    function navigate(path:number[]){
        route=path;model=locate(root);selected=from=-1
        render()
        field('fit-board').click()
    }
    function breadcrumb(){
        const nav=field('levels')
        nav.replaceChildren()
        let current=root
        const part=(name:string,depth:number)=>{
            const button=document.createElement('button')
            button.textContent=name
            button.disabled=depth===route.length
            button.onclick=()=>navigate(route.slice(0,depth))
            nav.append(button)
        }
        part('Modèle',0)
        route.forEach((index,level)=>{
            const b=current.blocks[index]
            nav.append('›')
            part(b.name,level+1)
            current=b.child!
        })
        if(route.length)nav.append('Simulation du modèle complet')
    }
    const undo=field('undo'),redo=field('redo')
    function historyButtons(){
        undo.disabled=locked||!past.length
        redo.disabled=locked||!future.length
    }
    function restore(source:Snapshot[],target:Snapshot[]){
        if(locked||!source.length)return
        target.push({root,route})
        const last=source.pop()!
        root=last.root;route=last.route;model=locate(root)
        selected=from=-1;stamp++
        reset();render();send()
    }
    undo.onclick=()=>restore(past,future)
    redo.onclick=()=>restore(future,past)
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
    const reset=setupScope(select,{postMessage(msg){api.postMessage(msg.type==='measurements'?msg:{...msg,stamp,model:root})}},()=>stamp)
    const send=()=>{
        if(locked||sent)return
        sent=stamp
        notice.textContent='Modification…'
        api.postMessage({type:'edit',model:root,version,stamp})
    }
    const edit=(change:(m:Model)=>void)=>{
        if(locked)return
        const candidate=structuredClone(root)
        try{change(locate(candidate));encode(candidate)}catch(e){
            inspect()
            guide.textContent=(e as Error).message+' Modification refusée.'
            return
        }
        if(encode(root)===encode(candidate))return
        past.push({root,route})
        if(past.length>80)past.shift()
        future.length=0
        root=candidate;model=locate(root);stamp++;from=-1
        reset();render();send()
    }
    function add(kind:string,dropX?:number,dropY?:number,copy?:Block){
        if(locked)return
        const x=snap(area.scrollLeft/zoom+40),y=snap(area.scrollTop/zoom+40)
        let i=0,left=dropX===undefined?x:snap(dropX),top=dropY===undefined?y:snap(dropY)
        const cols=Math.max(1,Math.floor(area.clientWidth/zoom/170))
        while(model.blocks.some(b=>Math.abs(b.x-left)<150&&Math.abs(b.y-top)<85)&&i<160){
            left=snap(x+i%cols*180);top=snap(y+Math.floor(i/cols)*100);i++
        }
        if(i===160||model.blocks.length>=100){guide.textContent='Espace insuffisant ou limite de 100 blocs atteinte.';return}
        const b=makeBlock(kind,left,top)
        if(copy){b.params={...copy.params};if(copy.child)b.child=structuredClone(copy.child)}
        const stem=copy?copy.name.slice(0,35).trim():catalog[kind].label
        b.name=stem
        let n=2
        while(model.blocks.some(other=>other.name===b.name))b.name=stem+' '+n++
        selected=model.blocks.length
        edit(m=>m.blocks.push(b))
        sheet.querySelector('.chosen')?.scrollIntoView({block:'nearest',inline:'nearest'})
    }
    field('arrange').onclick=()=>{edit(arrange);field('fit-board').click()}
    attachLibrary(area,add,()=>zoom)
    function duplicate(){
        const b=model.blocks[selected]
        if(b&&!boundary(b))add(b.kind,b.x,b.y+100,b)
    }
    function remove(){
        if(selected<0||!model.blocks[selected]||boundary(model.blocks[selected]))return
        const i=selected
        selected=-1
        edit(m=>{
            m.blocks.splice(i,1)
            m.wires=m.wires.filter(([a,b])=>a!==i&&b!==i).map(([a,b,p,q])=>q?[a>i?a-1:a,b>i?b-1:b,p,q]:[a>i?a-1:a,b>i?b-1:b,p])
        })
    }
    function inspect(){
        const b=model.blocks[selected]
        if(!b){tools.innerHTML='<h3>Propriétés</h3><div class="placeholder">Sélectionnez un bloc pour changer son nom ou ses paramètres.</div>';return}
        const lut=b.kind==='Lookup1D'||b.kind==='Lookup2D'
        const props=Object.entries({Name:b.name,...(lut?{BreakpointsSpecification:'Explicit values'}:{}),...b.params}).filter(([key])=>key!=='Port')
        tools.innerHTML=`<h3>${catalog[b.kind].label}</h3>${b.kind==='Switch'?'<div class="placeholder">De haut en bas, signal vrai, commande u2, signal faux.</div>':''}${props.map(([key,v])=>{
            const choices=options(b.kind,key)
            const control=choices?`<select data-key="${key}">${choices.map(t=>`<option ${t===v?'selected':''}>${esc(t)}</option>`).join('')}</select>`:
                `<input data-key="${key}" value="${esc(v)}" maxlength="${key==='Name'?40:b.kind.startsWith('Lookup')?1024:120}">`
            return `<label>${key==='Inputs'&&b.kind!=='Sum'?(b.kind==='Product'?'Opérations':'Entrées'):texts[key]||'Nom'}${control}</label>`
        }).join('')}<button id="copy-block" title="Dupliquer sans les fils (Ctrl+D)">Dupliquer</button><button id="remove-block">Supprimer le bloc</button>`
        if(lut){
            const hint=document.createElement('p')
            hint.className='placeholder'
            hint.textContent=b.kind==='Lookup1D'?'Une valeur par point de l’axe croissant.':'Entrée 1 pour les lignes et entrée 2 pour les colonnes. Séparez les lignes par un point-virgule.'
            hint.textContent+=' Changer la définition réinitialise les axes.'
            if(isStepped(b.params.InterpMethod)){
                tools.querySelector<HTMLSelectElement>('[data-key=ExtrapMethod]')!.disabled=true
                hint.textContent+=b.params.InterpMethod==='Flat'?' Flat conserve le palier inférieur.':' Nearest choisit le point le plus proche, le supérieur à égalité.'
            }
            tools.querySelector('h3')!.after(hint)
        }
        if(b.kind==='ZeroPole'||b.kind==='DiscreteZeroPole'){
            const hint=document.createElement('p')
            hint.className='placeholder'
            hint.textContent=b.kind==='DiscreteZeroPole'
                ?'Filtre discret dans le plan z. Exemple avec zéros [], pôles [0.8] et gain 0.2. Choisissez une période multiple du pas ou −1 pour hériter du pas.'
                :'Exemple de filtre du second ordre, zéros [] et pôles [-1 -1]. Utilisez au moins autant de pôles que de zéros, avec 16 pôles maximum.'
            tools.querySelector('h3')!.after(hint)
        }
        if(b.kind==='LoadedDCMotor'){
            const hint=document.createElement('p')
            hint.className='placeholder'
            hint.textContent='En haut, tension (V). En bas, couple de charge (N·m). Un couple positif freine la rotation positive.'
            tools.querySelector('h3')!.after(hint)
        }
        if(b.kind==='Fcn'){
            const hint=document.createElement('p')
            hint.className='placeholder'
            hint.textContent='Exemple · sin(u) + u^2. Utilisez u pour l’entrée scalaire.'
            tools.querySelector('h3')!.after(hint)
        }
        if(b.kind==='BusCreator'||b.kind==='BusSelector'){
            const hint=document.createElement('p')
            hint.className='placeholder'
            hint.textContent=b.kind==='BusCreator'?'Deux noms distincts, par exemple moteur,frein':'Chemins séparés par des virgules, par exemple moteur.vitesse,frein'
            tools.querySelector('h3')!.after(hint)
        }
        if(b.child){
            const open=document.createElement('button')
            open.id='open-child'
            open.textContent='Ouvrir le sous-système'
            open.onclick=()=>navigate([...route,selected])
            tools.querySelector('h3')!.after(open)
            for(const kind of ['Inport','Outport'] as const){
                const label=document.createElement('label')
                label.textContent=kind==='Inport'?'Entrées':'Sorties'
                const select=document.createElement('select')
                select.dataset.ports=kind
                for(const n of [1,2,3,4])select.add(new Option(String(n),String(n)))
                select.value=String(kind==='Inport'?ports(b):outputs(b))
                select.onchange=()=>edit(m=>resizePorts(m,selected,kind,Number(select.value)))
                label.append(select)
                tools.insertBefore(label,field('copy-block'))
            }
        }
        field('copy-block').hidden=field('remove-block').hidden=boundary(b)
        field('copy-block').onclick=duplicate
        field('remove-block').onclick=remove
        // Inspect one hop at a time, including branches and the actual port
        // numbers. Navigation changes neither the document nor its undo stack.
        const connections=document.createElement('div')
        connections.id='block-links'
        const heading=document.createElement('h3')
        const en=navigator.language.startsWith('en')
        heading.textContent=en?'Connections':'Connexions'
        connections.append(heading)
        const link=(to:number,incoming:boolean,port:number,other:number)=>{
            const button=document.createElement('button')
            button.type='button'
            button.dataset.neighbor=String(to)
            const input=en?'Input ':'Entrée ',output=en?'Output ':'Sortie '
            button.textContent=(incoming?input:output)+port+(incoming?' ← ':' → ')+model.blocks[to].name+' · '+(incoming?output:input)+other
            button.title=button.textContent
            button.onclick=()=>{
                selected=to
                from=-1
                render()
                focusBlock()
                sheet.querySelector('.chosen')?.scrollIntoView({block:'nearest',inline:'nearest'})
            }
            connections.append(button)
        }
        for(let i=1;i<=ports(b);i++){
            const edge=model.wires.find(([,dst,p])=>dst===selected&&p===i)
            if(edge)link(edge[0],true,i,edge[3]??1)
            else{
                const note=document.createElement('p')
                note.className='placeholder'
                note.textContent=(en?'Unconnected input ':'Entrée non reliée ')+i
                connections.append(note)
            }
        }
        for(const [src,dst,input,output=1] of model.wires){
            if(src===selected)link(dst,false,output,input)
        }
        if(connections.childElementCount>1)tools.append(connections)
        const routes=document.createElement('div')
        routes.className='studio-trace'
        routes.innerHTML='<label>Suivre le signal<select aria-label="Suivre le signal"><option value="">Connexions directes</option><option value="up">Tout en amont</option><option value="down">Tout en aval</option></select></label><small role="status"></small>'
        tools.append(routes)
        const mode=routes.querySelector('select')!
        mode.value=traceMode??''
        mode.onchange=()=>{traceMode=(mode.value||null) as RouteMode|null;highlight()}
        tools.querySelectorAll<HTMLInputElement>('[data-key]').forEach(input=>{
            input.onkeydown=e=>{if(e.key==='Enter')input.blur()}
            input.onchange=()=>{
                const k=input.dataset.key!,v=input.value.trim()
                edit(m=>{
                    const block=m.blocks[selected]
                    if(k==='Name')block.name=v
                    else if(k==='BreakpointsSpecification'){
                        const {Table,InterpMethod,ExtrapMethod}=block.params
                        block.params={...tableDefaults(block.kind,v==='Even spacing'),Table,InterpMethod,ExtrapMethod}
                    }
                    else block.params[k]=v
                    if(k==='InterpMethod'&&isStepped(v))block.params.ExtrapMethod='Clip'
                    m.wires=m.wires.filter(([a,to,p,q=1])=>(to!==selected||p<=ports(block))&&(a!==selected||q<=outputs(block)))
                })
            }
        })
    }
    const yPort=(n:number,p:number)=>64*p/(n+1)
    function highlight(){
        const active=selected>=0?traceMode:null
        const route=paintPath(Array.from(sheet.querySelectorAll('[data-box]')),Array.from(sheet.querySelectorAll('[data-wire]')),
            selected,model.wires.map(([from,to])=>({from,to})),active)
        const note=tools.querySelector('.studio-trace small')
        if(note)note.textContent=route?(route.distance.size-1)+' autres blocs · '+route.links.size+' liaisons · niveau courant':''
    }
    function lines(){
        const wires=field('wires')
        wires.innerHTML=`<defs><marker id="tip" markerWidth="7" markerHeight="7" refX="6" refY="3" orient="auto"><path fill="currentColor" d="M0 0L6 3L0 6Z"/></marker></defs>`+model.wires.map(([a,b,p,q=1],i)=>{
            const src=model.blocks[a],dst=model.blocks[b]
            const x=src.x+137,y=src.y+yPort(outputs(src),q),end=dst.x-9,py=dst.y+yPort(ports(dst),p)
            const between=model.blocks.filter((n,j)=>j!==a&&j!==b&&n.x+130>x&&n.x<end&&n.y<=Math.max(y,py)&&n.y+64>=Math.min(y,py))
            const lane=Math.max(9,Math.min(src.y,dst.y,...between.map(n=>n.y))-24-(i%3)*9)
            const bend=between.length&&end>x+40?`h16 V${lane} H${end-16} V${py}`:x+32<end?`H${(x+end)/2} V${py}`:`h18 V${Math.max(src.y,dst.y)+86+(i%4)*10} H${end-18} V${py}`
            const d=`M${x} ${y} ${bend} H${end}`
            return `<g class="${selected===a||selected===b?'connected':''}" data-wire="${i}" tabindex="0" role="button" aria-label="Déconnecter ${esc(src.name)} de ${esc(dst.name)}"><path class="wire" d="${d}" marker-end="url(#tip)"/><path class="hit" d="${d}"><title>Cliquer pour déconnecter</title></path></g>`
        }).join('')
    }
    function render(){
        historyButtons();breadcrumb()
        const b=model.blocks
        sheet.style.width=Math.max(960,...b.map(x=>x.x+220))+'px'
        sheet.style.height=Math.max(350,...b.map(x=>x.y+165))+'px'
        guide.textContent=from<0?'Glissez un bloc sur la grille. Pour relier deux blocs, cliquez sur la sortie puis sur l’entrée.':'Départ · '+b[from].name+'   →   Choisissez une entrée ou appuyez sur Échap.'
        field('total').textContent=`${b.length} bloc${b.length===1?'':'s'} · ${model.wires.length} liaison${model.wires.length===1?'':'s'}`
        sheet.innerHTML='<svg id="wires"></svg>'+(b.length?'':'<div class="empty">Glissez un bloc ici ou double-cliquez sur la grille.</div>')+b.map((node,i)=>{
            const spec=catalog[node.kind],count=ports(node)
            const label=({SubSystem:count+' → '+outputs(node)+' · Ouvrir ↗',Inport:'In '+(node.params.Port||1),Outport:'Out '+(node.params.Port||1),BusSelector:'bus → '+node.params.OutputSignals,Logic:node.params.Operator,MinMax:node.params.Function,CompareToConstant:node.params.relop+' '+node.params.const,
                Bias:'+ '+node.params.Bias,Product:node.params.Inputs,Delay:'z^−'+node.params.DelayLength,RelationalOperator:node.params.Operator,
                Rounding:node.params.Operator+'(u)',Quantizer:'q = '+node.params.QuantizationInterval,TransportDelay:'τ = '+node.params.DelayTime+' s',
                Trigonometry:node.params.Operator+(count===2?'(y, x)':'(u)'),
                Math:node.params.Operator?.includes('^')?node.params.Operator:node.params.Operator+(count===2?'(u, v)':'(u)'),
                Sqrt:node.params.Operator+'(u)',
                LoadedDCMotor:'M · '+({speed:'rad/s',current:'A',torque:'N·m',backEmf:'V'} as Record<string,string>)[node.params.MotorOutput],
                Fcn:node.params.Expr,Switch:node.params.Criteria?.replace('Threshold',node.params.Threshold),Gain:'× '+node.params.Gain,Constant:node.params.Value,Sum:node.params.Inputs,TransferFcn:node.params.Numerator+' / '+node.params.Denominator,Step:'↱ '+node.params.After+' à '+node.params.Time+' s'} as Record<string,string>)[node.kind]||spec.symbol
            const portLabel=(p:number,q:number)=>{
                const channel=node.child?.blocks.find(b=>b.kind===(p?'Inport':'Outport')&&Number(b.params.Port||1)===(p||q))
                return esc((p?'Entrée '+p:'Sortie '+q)+' · '+node.name+(channel?' · '+channel.name:''))
            }
            const pin=(p:number,q=1)=>`<button class="pin ${p?'in':'out'} ${(p?model.wires.some(([,to,k])=>to===i&&k===p):from===i&&sourcePort===q)?'lit':''}" style="top:${p?yPort(count,p):yPort(outputs(node),q)}px" title="${portLabel(p,q)}" aria-label="${portLabel(p,q)}" data-pin="${p}" data-output="${q}"></button>`
            return `<div data-box="${i}" class="box ${selected===i?'chosen':''}" style="left:${node.x}px;top:${node.y}px">
            <button class="body" title="${esc(node.name)}" data-kind="${node.kind}">${blockGlyph(node.kind)}<strong>${esc(node.name)}</strong><span>${esc(label)}</span></button>
            ${Array.from({length:count},(_,j)=>pin(j+1)).join('')}${Array.from({length:outputs(node)},(_,j)=>pin(0,j+1)).join('')}</div>`
        }).join('')
        lines();inspect()
        if(traceMode)highlight()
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
            lines()
            if(traceMode)highlight()
            sheet.querySelector('.out.lit')?.classList.remove('lit')
            guide.textContent='Double-cliquez sur la grille pour ajouter un bloc à cet endroit.'
            inspect()
            return
        }
        const i=Number(box.dataset.box)
        const pin=target.closest<HTMLButtonElement>('[data-pin]')
        if(pin){
            const p=Number(pin.dataset.pin)
            if(!p){
                const q=Number(pin.dataset.output)
                from=from===i&&sourcePort===q?-1:i
                sourcePort=q
                render()
                sheet.querySelector<HTMLButtonElement>(`[data-box="${i}"] .out[data-output="${q}"]`)?.focus()
                return
            }
            if(from<0){guide.textContent='Sélectionnez d’abord une sortie à droite d’un bloc.';return}
            edit(m=>{
                m.wires=m.wires.filter(([,to,k])=>to!==i||k!==p)
                m.wires.push(sourcePort===1?[from,i,p]:[from,i,p,sourcePort])
            })
            return
        }
        if(model.blocks[i].child&&selected===i){navigate([...route,i]);return}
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
            if(traceMode)highlight()
        }
        body.onpointerup=body.onpointercancel=event=>{
            body.onpointermove=null
            if(event.type==='pointercancel'){b.x=x;b.y=y;render();return}
            if(x===b.x&&y===b.y)return
            const nx=b.x,ny=b.y
            b.x=x;b.y=y
            selected=i
            edit(m=>{m.blocks[i].x=nx;m.blocks[i].y=ny})
        }
    }
    document.addEventListener('keydown',e=>{
        if((e.ctrlKey||e.metaKey)&&!e.altKey&&!(e.target as Element).closest('input,select,textarea')){
            const key=e.key.toLowerCase()
            if(key==='d'&&selected>=0){e.preventDefault();duplicate();return}
            if(key==='z'||key==='y'){e.preventDefault();(key==='y'||e.shiftKey?redo:undo).click();return}
        }
        if(e.key==='Escape'&&from>=0){from=-1;render()}
        if((e.ctrlKey||e.metaKey)&&e.key.toLowerCase()==='s'){
            e.preventDefault()
            if(document.activeElement instanceof HTMLInputElement)document.activeElement.blur()
            save.click()
        }
    })
    field('insert-module').onclick=()=>{if(!locked)api.postMessage({type:'insertModule',stamp})}
    field('export-slx').onclick=()=>{
        if(document.activeElement instanceof HTMLInputElement)document.activeElement.blur()
        if(!locked)api.postMessage({type:'exportSlx',model:root})
    }
    save.onclick=()=>{if(sent){saving=true;return}api.postMessage({type:'save'})}
    window.addEventListener('message',({data})=>{
        if(data.type==='module'&&data.stamp===stamp&&data.block&&Object.prototype.hasOwnProperty.call(catalog,data.block.kind)){
            add(data.block.kind,undefined,undefined,data.block)
        }else if(data.type==='load'){
            past.length=future.length=0;saving=false
            locked=false;sent=0;stamp++;version=data.version;root=model=data.model;route=[];selected=from=-1
            notice.textContent='Synchronisé';reset();render();if(zoom===1&&model.blocks.some(b=>b.x+160>area.clientWidth||b.y+100>area.clientHeight))field('fit-board').click()
        }else if(data.type==='ack'&&data.stamp===sent){
            version=data.version;sent=0
            if(stamp!==data.stamp){send();return}
            if(saving){saving=false;api.postMessage({type:'save'})}
            notice.textContent='Modifié'
        }else if(data.type==='exported'){guide.textContent=data.message
        }else if(data.type==='locked'){
            locked=true;historyButtons();guide.textContent=data.error;notice.textContent='Lecture seule'
        }else if(data.type==='saved')notice.textContent=data.ok?'Enregistré':'Enregistrement annulé'
        for(const id of ['sheet','tools','library','save-model','simulate','export-slx','levels'])field(id).inert=locked
    })
    api.postMessage({type:'ready'})
}
