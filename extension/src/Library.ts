import { catalog,makeBlock,ports,outputs } from './BlockModel'

// All paths use the same local 28 × 24 grid as the miniature signal previews.
const paths:Record<string,string>={
    SubSystem:'M3 3h22v18H3zM6 12h4V8h8v8h-8v-4M18 12h4',
    Mux:'M3 5h10M3 19h10M13 3v18M16 3v18M16 12h9',
    Demux:'M3 12h10M13 3v18M16 3v18M16 5h9M16 19h9',
    BusCreator:'M2 5h6l6 7h12M2 19h6l6-7M14 15h12',
    BusSelector:'M2 10h10l6-6h8M2 14h10l6 6h8',
    Clock:'M14 2a10 10 0 1 1-.01 0M14 5v7l5 3',
    Product:'M6 4l16 16M6 20L22 4',Abs:'M3 3l11 17L25 3',Signum:'M3 18h11V6h11',
    Bias:'M3 12h12M9 6v12M19 4v15M19 14a3 3 0 1 0 0-.1',
    MinMax:'M3 18L9 6l6 12 6-12M3 3h22M3 21h22',
    Quantizer:'M2 21H8V15H14V9H20V3H26',
    Lookup1D:'M3 3v18h22M4 17l7-9 5 5 8-10M9 8h4M14 13h4',
    Lookup2D:'M3 5h22v15H3ZM3 10h22M3 15h22M10 5v15M18 5v15',
    Rounding:'M3 4v16h6M19 20h6V4M9 15h5V9h5',
    Trigonometry:'M2 12C6 0 10 0 14 12S22 24 26 12',
    Math:'M2 20H26M4 17C13 17 20 15 24 3',
    Sqrt:'M2 13H6L10 20L15 4H26',
    Relay:'M2 19h17V5h7M19 5H9v14M6 9l3 3 3-3M16 15l3-3 3 3',
    Backlash:'M2 20h7L26 4h-7ZM6 16l4-4M18 12l4-4',
    RateLimiter:'M2 20h4L16 4h5l5 8M6 14V4h5',
    TransportDelay:'M2 20h5V4h7M12 20h7V4h7M8 13h8l-3-3',
    Logic:'M3 7h5M3 17h5M8 3h5a9 9 0 0 1 0 18H8ZM22 12h4',
    RelationalOperator:'M21 4L6 10l15 6M6 20h15',CompareToConstant:'M4 19L23 4M2 12h4m4 0h4m4 0h4',
    Switch:'M3 4h5M3 20h5M3 12h5M8 4l13 8h4',
    DiscreteDerivative:'M4 18L10 6l6 12ZM20 5v14M17 8l3-3 3 3',
    DiscretePulseGenerator:'M1 18H5V5H12V18H19V5H26',
    Ramp:'M2 19H9L26 4',
    Step:'M3 19H12V5H25',
    Constant:'M3 18V6M3 12H25',
    Sin:'M2 12Q8 -5 14 12T26 12',
    Sum:'M4 5H10M7 2V8M4 19H10M14 5L24 12L14 19Z',
    Fcn:'M3 19H26M6 22V2M7 17C15 17 10 5 18 5S20 13 26 13',
    Gain:'M5 3V21L24 12Z',
    Integrator:'M20 3C10 0 18 24 8 21',
    TransferFcn:'M5 12H23M12 5L14 3V9M10 16H14L10 21H14M19 16V21M16.5 18.5H21.5',
    ZeroPole:'M2 12H26M17 2V22M4 9L10 15M4 15L10 9M24 12a3 3 0 1 1-6 0a3 3 0 1 1 6 0',
    SaturationDynamic:'M2 19H8L20 5H26M4 3H14M14 21H24',
    DeadZone:'M2 21L10 12H18L26 3',
    DeadZoneDynamic:'M2 21L10 12H18L26 3M10 9V15M18 9V15',
    Saturate:'M2 19H8L20 5H26',
    PMSM:'M2 7h3M2 12h3M2 17h3M23 12a9 9 0 1 1-18 0a9 9 0 1 1 18 0M8 12q3-8 6 0t6 0M23 12h3',
    PWMBridge:'M2 18h3V5h6v13h6V5h6v13h3M2 12h24',
    PWMBuck:'M2 18h3V5h4v13h6V5h9v13h2',
    DCMotor:'M2 12h3M23 12h3M23 12a9 9 0 1 1-18 0a9 9 0 1 1 18 0M10 16V8l4 6 4-6v8',
    LoadedDCMotor:'M1 7h6M1 17h6M22 12h5M22 12a8 8 0 1 1-16 0a8 8 0 1 1 16 0M10 15V9l4 5 4-5v6M4 20l-3-3 3-3',
    AveragedHBridge:'M3 3h22M3 21h22M7 3v3l3 3M7 10v4l3 3M7 18v3M21 3v3l-3 3M21 10v4l-3 3M21 18v3M7 12h14',
    AveragedBuck:'M2 5h4l6-3M12 5h14M4 19h21M14 7v9l-4-4M14 16l4-4',
    UnitDelay:'M4 10H13L4 20H13M15 6H19M21 5L23 3V9',
    ZeroOrderHold:'M2 19H10V12H18V5H26',
    DiscreteIntegrator:'M20 5H8L15 12L8 19H20',
    Terminator:'M3 12H20M20 3V21M24 7V17',
    Scope:'M3 4H25V19H3ZM7 12L11 12L14 7L17 16L20 11M11 22H17',
    PIDController:'M2 20C6 20 7 3 12 3S16 13 20 10L26 10',
    StateSpace:'M9 4H5V20H9M19 4H23V20H19M10 9H12M16 9H18M10 15H12M16 15H18'
}
const groups=[
    ['Sources','Step','Ramp','DiscretePulseGenerator','Constant','Sin','Clock'],
    ['Calcul','Gain','Fcn','Math','Sqrt','Sum','Product','Bias','Abs','Signum','MinMax','Lookup1D','Lookup2D','Rounding','Trigonometry','Quantizer','Saturate','SaturationDynamic','DeadZone','DeadZoneDynamic','Backlash','RateLimiter'],
    ['Temps continu','Integrator','TransferFcn','ZeroPole','PIDController','StateSpace','TransportDelay'],
    ['Temps discret','UnitDelay','Delay','DigitalClock','DiscreteDerivative','ZeroOrderHold','DiscreteIntegrator','DiscreteTransferFcn','DiscreteZeroPole','DiscretePIDController','DiscreteStateSpace'],
    ['Électromécanique','DCMotor','LoadedDCMotor','AveragedHBridge','AveragedBuck','PMSM','PWMBuck','PWMBridge'],
    ['Décision','Switch','RelationalOperator','CompareToConstant','Logic','Relay'],
    ['Mesure','Scope','Terminator'],
    ['Routage','SubSystem','Mux','Demux','BusCreator','BusSelector']
]
const aliases:Record<string,string>={
    SubSystem:'sous systeme hierarchie groupe subsystem',Mux:'multiplexer vecteur',Demux:'demultiplexer separation vecteur',
    Product:'produit multiplication division quotient',Abs:'module absolute',Bias:'offset addition',
    Signum:'sign signe',MinMax:'minimum maximum',Clock:'temps time',DiscreteDerivative:'derivee variation',
    Quantizer:'quantification quantizer palier adc',Rounding:'rounding floor ceil fix round entier',
    Trigonometry:'trigonometric function sin cos tan asin acos atan atan2 sinh cosh tanh asinh acosh atanh hyperbolique radians',
    Math:'math function exp logarithme log log10 2^u 10^u puissance carre square conj reciprocal hypot hypotenuse rem mod modulo reste transpose hermitian',
    Sqrt:'sqrt racine carree signee reciproque signedSqrt rSqrt',
    Lookup1D:'lookup lut interpolation lineaire calibration etalonnage 1-d',Lookup2D:'lookup lut interpolation bilineaire calibration etalonnage 2-d',
    Relay:'relay hysteresis seuils',Backlash:'backlash jeu mecanique',
    RateLimiter:'rate limiter slew vitesse variation',TransportDelay:'transport delay retard pur',
    Switch:'switch condition si sinon selection',RelationalOperator:'compare egal inferieur superieur',
    CompareToConstant:'compare constante seuil condition',Logic:'et ou non booleen logique and or xor',
    Step:'marche transition instant',DiscretePulseGenerator:'pulse generator impulsion creneau pwm periode rapport cyclique',Ramp:'ramp rampe pente lineaire depart',Constant:'valeur fixe',Sin:'sinus sine wave onde',
    Fcn:'expression calcul personnalise function fcn',Gain:'multiplication multiplier scale',Sum:'add addition soustraction difference erreur',Saturate:'limite ecretage',SaturationDynamic:'saturation dynamic borne haute entree basse',DeadZone:'dead zone fixe seuils insensibilite',DeadZoneDynamic:'dead zone dynamic borne haute entree basse',
    Integrator:'integration 1/s',TransferFcn:'fonction de transfert filtre 1/s',PIDController:'controleur regulateur correcteur',
    ZeroPole:'zero-pole zero pole gain zpk racines',
    DiscreteZeroPole:'discrete zero-pole zero pole zpk racines filtre numérique',
    PMSM:'machine synchrone moteur triphase aimants permanents pmsm permanent magnet',
    PWMBridge:'hacheur mli modulation bipolaire',
    PWMBuck:'hacheur mli modulation unipolaire',
    DCMotor:'courant continu dc motor machine couple vitesse à vide',
    LoadedDCMotor:'courant continu dc motor charge couple resistant torque load vitesse fem',
    AveragedHBridge:'h bridge convertisseur puissance tension bipolaire',
    AveragedBuck:'buck convertisseur puissance tension hacheur',
    UnitDelay:'retard délai mémoire z-1',ZeroOrderHold:'échantillonneur zoh maintien',
    StateSpace:'representation matrices ss espace etat', Scope:'sortie afficher courbe graphe signal oscillo mesure'
}
const icons:Record<string,string>={DigitalClock:'Clock',Delay:'UnitDelay',DiscretePIDController:'PIDController',DiscreteTransferFcn:'TransferFcn',DiscreteZeroPole:'ZeroPole',DiscreteStateSpace:'StateSpace'}
const normalize=(v:string)=>v.normalize('NFD').replace(/[\u0300-\u036f]/g,'').toLowerCase().trim()
export function blockGlyph(kind:string){
    const path=paths[icons[kind]||kind]
    return path?`<svg class="glyph" viewBox="0 0 28 24" aria-hidden="true"><path d="${path}"/></svg>`:''
}
export function library(){
    return `<aside id="library" aria-label="Bibliothèque de blocs">
    <div class="find"><span>Bibliothèque</span><small id="matches" aria-live="polite">${groups.reduce((sum,g)=>sum+g.length-1,0)}</small>
    <label><svg width="16" height="16" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.7" aria-hidden="true"><circle cx="8" cy="8" r="5.5"/><path d="M12 12L17 17"/></svg><input id="query" type="search" aria-label="Rechercher un bloc" placeholder="Rechercher un bloc" autocomplete="off"><kbd>/</kbd></label></div>
    <div id="families">${groups.map(([group,...keys],index)=>`<details open class="family f${index}"><summary>${group}<small>${keys.length}</small></summary>
        ${keys.map(key=>{
            const spec=catalog[key],base=icons[key]||key
            return `<button type="button" class="tile" data-block="${key}" draggable="true" aria-label="Ajouter ${spec.label}" title="${spec.label} · ${key} · ${ports(makeBlock(key,0,0))} entrée(s) · ${outputs(makeBlock(key,0,0))} sortie(s)">
                <svg viewBox="0 0 28 24" aria-hidden="true"><path d="${paths[base]}"/>${index===3?'<path d="M1 22h2m2 0h2m2 0h2"/>':''}</svg><span>${spec.label}</span><b aria-hidden="true">+</b></button>`
        }).join('')}</details>`).join('')}
        <div id="no-block" hidden>Aucun bloc trouvé.<button id="clear-query">Voir tous les blocs</button></div>
    </div></aside>`
}
export function attachLibrary(area:HTMLElement,add:(kind:string,x?:number,y?:number)=>void,zoom:()=>number){
    const $=(key:string)=>document.getElementById(key)!
    const builder=$('builder'),query=$('query') as HTMLInputElement,toggle=$('toggle-library')
    const groups=Array.from(document.querySelectorAll<HTMLDetailsElement>('#families details'))
    const cards=Array.from(document.querySelectorAll<HTMLButtonElement>('.tile'))
    const mobile=matchMedia('(max-width:760px)')
    let point:number[]|undefined
    const open=(enabled:boolean)=>{
        builder.classList.toggle('no-library',!enabled)
        toggle.setAttribute('aria-expanded',String(enabled))
        if(!enabled)point=undefined
    }
    open(!mobile.matches)
    mobile.onchange=()=>open(!mobile.matches)
    const search=()=>{open(true);query.focus();query.select()}
    toggle.onclick=()=>builder.classList.contains('no-library')?search():open(false)
    const filter=()=>{
        const words=normalize(query.value).split(/\s+/)
        let n=0
        for(const group of groups){
            const name=group.querySelector('summary')!.firstChild!.textContent!
            let count=0
            for(const tile of Array.from(group.querySelectorAll<HTMLButtonElement>('.tile'))){
                const k=tile.dataset.block!,base=icons[k]||k
                const haystack=normalize([name,k,catalog[k].label,catalog[k].symbol,aliases[base]].join(' '))
                tile.hidden=!words.every(w=>haystack.includes(w))
                if(!tile.hidden)count++
            }
            n+=count
            group.hidden=!count
            group.open=true
            group.querySelector('summary small')!.textContent=String(count)
        }
        $('matches').textContent=String(n)
        $('no-block').hidden=n>0
        $('families').scrollTop=0
    }
    query.oninput=filter
    $('clear-query').onclick=()=>{query.value='';filter();query.focus()}
    function insert(k:string){
        add(k,point?.[0],point?.[1])
        point=undefined
        if(mobile.matches)open(false)
    }
    document.addEventListener('keydown',e=>{
        if(e.key==='/'&&!e.ctrlKey&&!e.metaKey&&!e.altKey&&!(e.target as Element).closest('input,select,textarea')){
            e.preventDefault();point=undefined;search();return
        }
        if(!(e.target as Element).closest('#library'))return
        const options=cards.filter(b=>!b.hidden&&b.closest('details')?.open)
        const i=options.indexOf(document.activeElement as HTMLButtonElement)
        if(e.key==='Enter'&&e.target===query){e.preventDefault();options[0]?.click()}
        if(e.key==='ArrowDown'){e.preventDefault();options[Math.min(i+1,options.length-1)]?.focus()}
        if(e.key==='ArrowUp'){e.preventDefault();if(i<=0)query.focus();else options[i-1].focus()}
        if(e.key==='Escape'){
            e.preventDefault();point=undefined;query.value='';filter();toggle.focus();if(mobile.matches)open(false)
        }
    })
    for(const tile of cards){
        const k=tile.dataset.block!
        tile.onclick=()=>insert(k)
        tile.ondragstart=e=>{
            if(!e.dataTransfer)return
            e.dataTransfer.effectAllowed='copy'
            e.dataTransfer.setData('application/x-mfv-block',k)
            area.classList.add('receiving')
        }
        tile.ondragend=()=>area.classList.remove('receiving')
    }
    const coords=(e:MouseEvent)=>{
        const rect=$('sheet').getBoundingClientRect()
        return [(e.clientX-rect.left)/zoom()-65,(e.clientY-rect.top)/zoom()-32]
    }
    area.ondragover=e=>{
        if(e.dataTransfer?.types.includes('application/x-mfv-block')){
            e.preventDefault();e.dataTransfer.dropEffect='copy'
        }
    }
    area.ondrop=e=>{
        e.preventDefault()
        area.classList.remove('receiving')
        const k=e.dataTransfer?.getData('application/x-mfv-block')
        if(!k||!Object.prototype.hasOwnProperty.call(catalog,k))return
        point=coords(e);insert(k)
    }
    area.ondblclick=e=>{
        if((e.target as Element).closest('[data-wire],.box'))return
        point=coords(e);query.value='';filter();search()
        $('guide').textContent='Choisissez un bloc pour le placer ici.'
    }
    area.addEventListener('pointerdown',()=>{point=undefined;if(mobile.matches)open(false)})
}
