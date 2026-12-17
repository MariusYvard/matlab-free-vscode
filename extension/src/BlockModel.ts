// Deliberately small, lossless editing format. Foreign MDL stays in the reader.
export type Block={kind:string;name:string;x:number;y:number;params:Record<string,string>;child?:Model}
export type Wire=[number,number,number,number?]
export type Model={blocks:Block[];wires:Wire[]}
interface Spec {label:string;symbol:string;inputs:number;params:Record<string,string>}
export const catalog:Record<string,Spec>={
    Inport:{label:'Entrée',symbol:'In 1',inputs:0,params:{}},
    Outport:{label:'Sortie',symbol:'Out 1',inputs:1,params:{}},
    SubSystem:{label:'Sous-système',symbol:'Ouvrir ↗',inputs:1,params:{}},
    Mux:{label:'Multiplexeur',symbol:'2 → 1',inputs:2,params:{Inputs:'2'}},
    Demux:{label:'Démultiplexeur',symbol:'1 → 2',inputs:1,params:{Outputs:'2'}},
    BusCreator:{label:'Créateur de bus',symbol:'A, B → bus',inputs:2,params:{Inputs:'2',InputSignalNames:'A,B'}},
    BusSelector:{label:'Sélecteur de bus',symbol:'bus → A, B',inputs:1,params:{OutputSignals:'A,B'}},
    Clock:{label:'Horloge',symbol:'t',inputs:0,params:{}},
    DigitalClock:{label:'Horloge discrète',symbol:'k Ts',inputs:0,params:{SampleTime:'0.05'}},
    Product:{label:'Produit',symbol:'×',inputs:2,params:{Inputs:'**'}},
    Bias:{label:'Décalage',symbol:'+ b',inputs:1,params:{Bias:'1'}},
    Abs:{label:'Valeur absolue',symbol:'|u|',inputs:1,params:{}},
    Quantizer:{label:'Quantificateur',symbol:'Q(u)',inputs:1,params:{QuantizationInterval:'0.5'}},
    Lookup1D:{label:'Table 1D',symbol:'f(u)',inputs:1,params:{BreakpointsForDimension1:'[0 1 2]',Table:'[0 1 4]',InterpMethod:'Linear point-slope',ExtrapMethod:'Clip'}},
    Lookup2D:{label:'Table 2D',symbol:'f(u₁, u₂)',inputs:2,params:{BreakpointsForDimension1:'[0 1 2]',BreakpointsForDimension2:'[0 1]',Table:'[0 1; 1 2; 2 3]',InterpMethod:'Linear point-slope',ExtrapMethod:'Clip'}},
    Rounding:{label:'Arrondi',symbol:'⌊u⌋',inputs:1,params:{Operator:'floor'}},
    Trigonometry:{label:'Trigonométrie',symbol:'sin(u)',inputs:1,params:{Operator:'sin'}},
    Math:{label:'Fonction mathématique',symbol:'exp(u)',inputs:1,params:{Operator:'exp'}},
    Sqrt:{label:'Racine carrée',symbol:'√u',inputs:1,params:{Operator:'sqrt'}},
    Relay:{label:'Relais à hystérésis',symbol:'⇄',inputs:1,params:{OnSwitchValue:'1',OffSwitchValue:'0',OnOutputValue:'1',OffOutputValue:'0'}},
    Backlash:{label:'Jeu mécanique',symbol:'↗ ↙',inputs:1,params:{BacklashWidth:'1',InitialOutput:'0'}},
    RateLimiter:{label:'Limiteur de pente',symbol:'Δu / Δt',inputs:1,params:{RisingSlewLimit:'1',FallingSlewLimit:'-1'}},
    TransportDelay:{label:'Retard de transport',symbol:'u(t − τ)',inputs:1,params:{DelayTime:'1',InitialOutput:'0'}},
    Signum:{label:'Signe',symbol:'sgn(u)',inputs:1,params:{}},
    MinMax:{label:'Minimum ou maximum',symbol:'min / max',inputs:2,params:{Function:'min'}},
    Logic:{label:'Porte logique',symbol:'∧',inputs:2,params:{Operator:'AND'}},
    RelationalOperator:{label:'Comparateur',symbol:'≤',inputs:2,params:{Operator:'<='}},
    CompareToConstant:{label:'Comparaison à un seuil',symbol:'≥ c',inputs:1,params:{relop:'>=',const:'0'}},
    Switch:{label:'Commutateur',symbol:'u₂ > 0',inputs:3,params:{Criteria:'u2 > Threshold',Threshold:'0'}},
    Delay:{label:'Retard multiple',symbol:'z⁻ⁿ',inputs:1,params:{DelayLength:'3',InitialCondition:'0'}},
    DiscreteDerivative:{label:'Dérivée discrète',symbol:'Δu / Ts',inputs:1,params:{gainval:'1',SampleTime:'0.05'}},
    DiscretePulseGenerator:{label:'Impulsions périodiques',symbol:'▔▁',inputs:0,params:{Amplitude:'1',Period:'10',PulseWidth:'5',PhaseDelay:'0',PulseType:'Time based',SampleTime:'1'}},
    Ramp:{label:'Rampe',symbol:'↗',inputs:0,params:{slope:'1',start:'0',InitialOutput:'0'}},
    Step:{label:'Échelon',symbol:'↱',inputs:0,params:{Time:'0.5',Before:'0',After:'1'}},
    Constant:{label:'Constante',symbol:'1',inputs:0,params:{Value:'1'}},
    Sin:{label:'Sinusoïde',symbol:'∿',inputs:0,params:{Amplitude:'1',Frequency:'2',Phase:'0',Bias:'0'}},
    Fcn:{label:'Fonction',symbol:'f(u)',inputs:1,params:{Expr:'u^2'}},
    Gain:{label:'Gain',symbol:'×',inputs:1,params:{Gain:'2'}},
    Sum:{label:'Somme',symbol:'Σ',inputs:2,params:{Inputs:'+-'}},
    Integrator:{label:'Intégrateur',symbol:'∫',inputs:1,params:{InitialCondition:'0'}},
    TransferFcn:{label:'Transfert',symbol:'G(s)',inputs:1,params:{Numerator:'[1]',Denominator:'[1 1]'}},
    ZeroPole:{label:'Zéros et pôles',symbol:'ZPK',inputs:1,params:{Zeros:'[1]',Poles:'[0 -1]',Gain:'1'}},
    PIDController:{label:'PID continu',symbol:'PID',inputs:1,params:{P:'1',I:'0.2',D:'0',N:'10'}},
    DiscretePIDController:{label:'PID discret',symbol:'PID(z)',inputs:1,params:{P:'1',I:'0.2',D:'0',N:'10',SampleTime:'0.05'}},
    DiscreteIntegrator:{label:'Intégrateur discret',symbol:'Σ Ts',inputs:1,params:{gainval:'1',InitialCondition:'0',SampleTime:'0.05'}},
    DiscreteTransferFcn:{label:'Transfert discret',symbol:'G(z)',inputs:1,params:{Numerator:'[0.2]',Denominator:'[1 -0.8]',SampleTime:'0.05'}},
    DiscreteZeroPole:{label:'Zéros et pôles discrets',symbol:'ZPK(z)',inputs:1,params:{Zeros:'[1]',Poles:'[0 0.5]',Gain:'1',SampleTime:'-1'}},
    StateSpace:{label:'État continu',symbol:'A B C D',inputs:1,params:{A:'[-1]',B:'[1]',C:'[1]',D:'0',X0:'[0]'}},
    DiscreteStateSpace:{label:'État discret',symbol:'A B C D',inputs:1,params:{A:'[0.8]',B:'[0.2]',C:'[1]',D:'0',X0:'[0]',SampleTime:'0.05'}},
    PMSM:{label:'Machine synchrone triphasée',symbol:'M 3~',inputs:3,params:{PolePairs:'2',StatorR:'1',StatorL:'0.05',MagnetFlux:'0.1',Inertia:'0.01',Friction:'0.01',LoadTorque:'0',InitialD:'0',InitialQ:'0',InitialSpeed:'0',InitialAngle:'0',MotorOutput:'speed'}},
    PWMBridge:{label:'Pont bipolaire PWM',symbol:'± PWM',inputs:1,params:{DCBus:'24',SwitchingFrequency:'10'}},
    PWMBuck:{label:'Abaisseur PWM',symbol:'PWM ↓',inputs:1,params:{DCBus:'24',SwitchingFrequency:'10'}},
    DCMotor:{label:'Moteur CC',symbol:'M',inputs:1,params:{ArmatureR:'1',ArmatureL:'0.1',MotorK:'0.1',Inertia:'0.01',Friction:'0.01',InitialCurrent:'0',InitialSpeed:'0',MotorOutput:'speed'}},
    LoadedDCMotor:{label:'Moteur CC en charge',symbol:'M · τ',inputs:2,params:{ArmatureR:'1',ArmatureL:'0.1',MotorK:'0.1',Inertia:'0.01',Friction:'0.01',InitialCurrent:'0',InitialSpeed:'0',MotorOutput:'speed'}},
    AveragedHBridge:{label:'Pont en H moyenné',symbol:'± DC',inputs:1,params:{DCBus:'24'}},
    AveragedBuck:{label:'Abaisseur moyenné',symbol:'DC ↓',inputs:1,params:{DCBus:'24'}},
    UnitDelay:{label:'Retard',symbol:'z⁻¹',inputs:1,params:{InitialCondition:'0',SampleTime:'0.05'}},
    ZeroOrderHold:{label:'Maintien',symbol:'ZOH',inputs:1,params:{SampleTime:'0.05'}},
    SaturationDynamic:{label:'Saturation dynamique',symbol:'min / max',inputs:3,params:{}},
    DeadZone:{label:'Zone morte',symbol:'Δ u',inputs:1,params:{LowerValue:'-0.5',UpperValue:'0.5'}},
    DeadZoneDynamic:{label:'Zone morte dynamique',symbol:'Δ u',inputs:3,params:{}},
    Saturate:{label:'Saturation',symbol:'⌇',inputs:1,params:{LowerLimit:'-1',UpperLimit:'1'}},
    Terminator:{label:'Terminaison',symbol:'⊣',inputs:1,params:{}},
    Scope:{label:'Oscilloscope',symbol:'∿',inputs:1,params:{NumInputPorts:'1'}}
}
const relations=['<','<=','==','~=','>=','>']
export function options(kind:string,key:string):string[]|undefined {

    if((key==='Inputs'&&['Mux','BusCreator'].includes(kind))||key==='Outputs')return ['2']
    if(key==='Inputs')return kind==='Product'?['**','*/','/*','//']:['++','+-','-+','--','+++','++-','+-+','+--','-++','-+-','--+','---']
    if(key==='MotorOutput'&&kind==='LoadedDCMotor')return ['speed','current','torque','backEmf']
    if(key==='MotorOutput')return kind==='PMSM'?['speed','angle','currentA','id','iq','torque']:['speed','current']
    if(key==='PulseType')return ['Time based','Sample based']
    if(key==='InterpMethod')return ['Linear point-slope','Linear Lagrange','Flat','Nearest']
    if(key==='BreakpointsSpecification')return ['Explicit values','Even spacing']
    if(key==='ExtrapMethod')return ['Clip','Linear']
    if(key==='Operator'&&kind==='Rounding')return ['floor','ceil','fix','round']
    if(key==='Operator'&&kind==='Trigonometry')return ['sin','cos','tan','asin','acos','atan','atan2','sinh','cosh','tanh','asinh','acosh','atanh']
    if(key==='Operator'&&kind==='Math')return ['exp','log','2^u','10^u','log10','magnitude^2','square','conj','reciprocal','hypot','rem','mod','transpose','hermitian']
    if(key==='Operator'&&kind==='Sqrt')return ['sqrt','signedSqrt','rSqrt']
    if(key==='Operator')return kind==='Logic'?['AND','OR','XOR','NOT','NAND','NOR','NXOR']:relations
    if(key==='relop')return relations
    if(key==='Criteria')return ['u2 > Threshold','u2 >= Threshold','u2 ~= 0']
    if(key==='NumInputPorts')return ['1','2','3','4']
    if(key==='Function')return ['min','max']
}
export const hasOutput=(kind:string)=>kind!=='Scope'&&kind!=='Terminator'&&kind!=='Outport'
export const isStepped=(method:string)=>method==='Flat'||method==='Nearest'
export function tableDefaults(kind:string,even:boolean):Record<string,string>{
    const params=catalog[kind].params
    if(!even)return {...params}
    const axes:Record<string,string>={BreakpointsSpecification:'Even spacing'}
    for(let i=1;i<=catalog[kind].inputs;i++){
        axes['BreakpointsForDimension'+i+'FirstPoint']='1'
        axes['BreakpointsForDimension'+i+'Spacing']='1'
    }
    return {...axes,Table:params.Table,InterpMethod:params.InterpMethod,ExtrapMethod:params.ExtrapMethod}
}
const width=(b:Block,k:string)=>b.child?.blocks.filter(p=>p.kind===k).length??0
export const outputs=(b:Block)=>b.kind==='SubSystem'?width(b,'Outport'):b.kind==='Demux'?2:b.kind==='BusSelector'?b.params.OutputSignals.split(',').length:Number(hasOutput(b.kind))
export const boundary=(b:Block)=>['Inport','Outport'].includes(b.kind)
export function ports(b:Block){
    if(b.kind==='SubSystem')return width(b,'Inport')
    if(b.kind==='Scope')return Number(b.params.NumInputPorts)
    if(b.kind==='Sum')return b.params.Inputs.length
    if(b.kind==='Logic'&&b.params.Operator==='NOT')return 1
    if(b.kind==='Trigonometry'&&b.params.Operator==='atan2')return 2
    if(b.kind==='Math'&&['hypot','rem','mod'].includes(b.params.Operator))return 2
    return catalog[b.kind].inputs
}
export function feedback():Model{
    const blocks=['Step','Sum','PIDController','TransferFcn','Scope'].map((k,i)=>makeBlock(k,30+i*180,90))
    blocks[1].name='Erreur'
    blocks[2].params.P='2'
    blocks[2].params.I='1'
    blocks[4].params.NumInputPorts='2'
    return {blocks,wires:[[0,1,1],[1,2,1],[2,3,1],[3,1,2],[0,4,1],[3,4,2]]}
}
export function makeBlock(kind:string,x:number,y:number):Block{
    const spec=catalog[kind]
    const b:Block={kind,x,y,name:spec.label,params:{...spec.params}}
    if(kind==='SubSystem'){
        b.child={blocks:['Inport','Gain','Outport'].map((k,i)=>makeBlock(k,50+i*195,100)),wires:[[0,1,1],[1,2,1]]}
        b.child.blocks[1].params.Gain='1'
    }
    return b
}
// Keep port numbers stable. Shrinking a connected interface must never discard wires.
export function resizePorts(parent:Model,index:number,kind:'Inport'|'Outport',count:number){
    const block=parent.blocks[index],child=block.child
    check(!!child&&Number.isInteger(count)&&count>=1&&count<=4)
    if(!child)return
    const input=kind==='Inport'
    const remove=new Set<number>()
    child.blocks.forEach((b,i)=>{if(b.kind===kind&&Number(b.params.Port||1)>count)remove.add(i)})
    if(parent.wires.some(([a,b,p,q=1])=>input?b===index&&p>count:a===index&&q>count)||
       child.wires.some(([a,b])=>remove.has(a)||remove.has(b)))
        throw Error('Débranchez les ports à retirer dans le modèle et le sous-système.')
    for(const i of [...remove].reverse()){
        child.blocks.splice(i,1)
        for(const wire of child.wires){
            if(wire[0]>i)wire[0]--
            if(wire[1]>i)wire[1]--
        }
    }
    const first=child.blocks.find(b=>b.kind===kind)!
    for(let i=width(block,kind)+1;i<=count;i++){
        const b=makeBlock(kind,first.x,first.y)
        b.params.Port=String(i)
        let n=i
        do{b.name=catalog[kind].label+' '+n++}while(child.blocks.some(p=>p.name===b.name))
        while(child.blocks.some(p=>Math.abs(p.x-b.x)<150&&Math.abs(p.y-b.y)<85))b.y+=100
        child.blocks.push(b)
    }
}
export function mixer():Model{
    const blocks=['Step','Constant','SubSystem','Scope'].map((k,i)=>makeBlock(k,[50,50,290,540][i],[60,200,130,130][i]))
    blocks[1].params.Value='0.25'
    blocks[2].name='Mélangeur'
    blocks[3].params.NumInputPorts='2'
    const inner=['Inport','Inport','Sum','Sum','Outport','Outport'].map((k,i)=>makeBlock(k,50+Math.floor(i/2)*230,60+i%2*140))
    for(const i of [1,5]){inner[i].params.Port='2';inner[i].name+=' 2'}
    inner[2].name='Addition';inner[2].params.Inputs='++'
    inner[3].name='Différence';inner[3].params.Inputs='+-'
    blocks[2].child={blocks:inner,wires:[[0,2,1],[1,2,2],[0,3,1],[1,3,2],[2,4,1],[3,5,1]]}
    return {blocks,wires:[[0,2,1],[1,2,2],[2,3,1],[2,3,2,2]]}
}
export function cascade():Model{
    const chain=(kinds:string[])=>({
        blocks:kinds.map((k,i)=>makeBlock(k,40+i*184,110)),
        wires:kinds.slice(1).map((_,i):Wire=>[i,i+1,1])
    })
    const model=chain(['Step','SubSystem','Scope'])
    const stage=model.blocks[1]
    stage.name='Commande'
    stage.child=chain(['Inport','Gain','SubSystem','Outport'])
    const plant=stage.child.blocks[2]
    plant.name='Procédé'
    plant.child=chain(['Inport','TransferFcn','Outport'])
    return model
}
export function starter():Model{
    return {blocks:['Step','Gain','TransferFcn','Scope'].map((k,i)=>makeBlock(k,50+i*195,100)),wires:[[0,1,1],[1,2,1],[2,3,1]]}
}
const preamble='Model {\n  Name "MATLABFreeDiagram"\n  System {\n'
const check=(ok:boolean)=>{if(!ok)throw Error('Bloc, paramètre ou connexion invalide. Vérifiez le schéma.')}
function rootCount(row:string){
    if(typeof row!=='string'||!/^\[[-+0-9eE., ]*\]$/.test(row))return -1
    const body=row.slice(1,-1).trim()
    if(!body)return 0
    const values=body.split(/ *, *| +/)
    return values.every(v=>v!==''&&Number.isFinite(Number(v)))?values.length:-1
}
export function encode(model:Model){
    let total=0
    function system({blocks,wires}:Model,depth:number):string{
    check(depth<=8&&Array.isArray(blocks)&&(total+=blocks.length)<=100)
    for(const k of ['Inport','Outport']){
        const pins=blocks.filter(b=>b.kind===k).map(b=>b.params.Port??'1').sort()
        check((depth>0?pins.length>=1&&pins.length<=4:pins.length===0)&&pins.every((v,i)=>v===String(i+1)))
    }
    check(Array.isArray(blocks)&&blocks.length<=100&&Array.isArray(wires)&&wires.length<=256)
    const names=new Set<string>(),used=new Set<string>()
    let text=''
    for(const b of blocks){
        check(typeof b.kind==='string'&&Object.prototype.hasOwnProperty.call(catalog,b.kind))
        if(typeof b.name!=='string'||!/^[\p{L}\d +_.-]{1,40}$/u.test(b.name)||b.name.trim()!==b.name||names.has(b.name))
            throw Error('Chaque bloc doit avoir un nom distinct de 1 à 40 caractères, sans guillemets.')
        names.add(b.name)
        check([b.x,b.y].every(n=>Number.isInteger(n)&&n>=0&&n<=4000))
        const lut=b.kind==='Lookup1D'||b.kind==='Lookup2D'
        text+=`    Block {\n      BlockType ${lut?'Lookup_n-D':b.kind}\n      Name "${b.name}"\n      Position [${b.x}, ${b.y}, ${b.x+130}, ${b.y+64}]\n`
        if(lut)text+=`      NumberOfTableDimensions "${catalog[b.kind].inputs}"\n`
        if(boundary(b)&&b.params.Port)text+='      Port "'+b.params.Port+'"\n'
        if(lut&&isStepped(b.params.InterpMethod)&&b.params.ExtrapMethod!=='Clip')
            throw Error(`${b.name} · Flat et Nearest exigent Clip`)
        const defaults=lut?tableDefaults(b.kind,b.params.BreakpointsSpecification==='Even spacing'):catalog[b.kind].params
        const zpk=b.kind==='ZeroPole'||b.kind==='DiscreteZeroPole'
        if(zpk){
            const zeros=rootCount(b.params.Zeros),poles=rootCount(b.params.Poles)
            if(zeros<0||poles<zeros||poles>16)throw Error(b.name+' · vecteurs lignes réels attendus avec au moins autant de pôles que de zéros et 16 pôles maximum')
        }
        for(const key of Object.keys(defaults)){
            const value=b.params[key]
            const choices=options(b.kind,key)
            if(typeof value!=='string'||value.length>(lut?1024:120)||!value.trim()||!(choices?choices.includes(value):
                lut&&/^(Table|BreakpointsForDimension[12])$/.test(key)?/^\[[-+0-9eE.,;: ]+\]$/.test(value):
                key==='Expr'?/^[A-Za-z0-9+*/().^ -]+$/.test(value):
                key==='InputSignalNames'?/^[A-Za-z]\w*,[A-Za-z]\w*$/.test(value)&&new Set(value.split(',')).size===2:
                key==='OutputSignals'?value.split(',').length<=4&&value.split(',').every(path=>path.split('.').every(part=>/^[A-Za-z]\w*$/.test(part))):
                key==='DelayLength'?/^\d+$/.test(value)&&Number(value)<=1024:
                ['A','B','C','X0'].includes(key)?/^\[[-+0-9eE.,; ]+\]$/.test(value):
                key==='Zeros'||key==='Poles'?rootCount(value)>=0:
                zpk&&key==='Gain'&&value.startsWith('[')?rootCount(value)===1:
                ['Numerator','Denominator'].includes(key)?/^\[[-+0-9eE., ]+\]$/.test(value):
                /^[-+.\deE]+$/.test(value)&&Number.isFinite(Number(value))))throw Error(`${b.name} · valeur incorrecte pour ${key}`)
            if(b.kind==='DiscreteZeroPole'&&key==='SampleTime'&&Number(value)!==-1&&Number(value)<=0)
                throw Error(b.name+' · période positive ou −1 pour hériter du pas')
            if(key==='QuantizationInterval'&&Number(value)<=0)throw Error(`${b.name} · pas de quantification strictement positif requis`)
            if(key.endsWith('Spacing')&&Number(value)<=0)throw Error(`${b.name} · pas d’axe strictement positif requis`)
            text+=`      ${key} "${value}"\n`
        }
        if(b.kind==='SubSystem'){
            check(!!b.child)
            const inner=system(b.child!,depth+1).trimEnd().split('\n').map(s=>'    '+s).join('\n')
            text+='      System {\n'+inner+'\n      }\n'
        }else check(!b.child)
        text+='    }\n'
    }
    for(const [a,b,p,q=1] of wires){
        check([a,b,p,q].every(Number.isInteger)&&!!blocks[a]&&!!blocks[b]&&q>0&&q<=outputs(blocks[a])&&p>0&&p<=ports(blocks[b])&&!used.has(b+':'+p))
        used.add(b+':'+p)
        text+=`    Line {\n      SrcBlock "${blocks[a].name}"\n      SrcPort ${q}\n      DstBlock "${blocks[b].name}"\n      DstPort ${p}\n    }\n`
    }
    return text
    }
    const text=preamble+system(model,0)+'  }\n}\n'
    check(text.length<=256*1024)
    return text
}
export async function decode(text:string,diagram:(text:string)=>Promise<any>):Promise<Model>{
    const src=text.replace(/\r\n/g,'\n')
    if(!src.startsWith(preamble)||src.length>256*1024)throw Error('Cet éditeur accepte uniquement les schémas créés avec la commande Nouveau diagramme. Utilisez la visionneuse pour les autres modèles.')
    if(src===encode({blocks:[],wires:[]}))return {blocks:[],wires:[]}
    const {systems}=await diagram(src)
    const model=readTree(systems)
    if(encode(model)!==src)throw Error('Ce MDL contient des données supplémentaires. Édition suspendue pour les préserver.')
    return model
}
export function editorKind(type:string,p:Record<string,string>) {
    if(type!=='Lookup_n-D')return type
    if(p.NumberOfTableDimensions==='1')return 'Lookup1D'
    if(p.NumberOfTableDimensions==='2')return 'Lookup2D'
    throw Error('Seules les tables explicites à une ou deux dimensions sont modifiables.')
}
export function readTree(systems:any[],s=systems[0],seen=new Set()):Model{
    if(!s||seen.has(s)||seen.size>=128)throw Error('Hiérarchie incomplète ou cyclique.')
    seen.add(s)
    const blocks:Block[]=s.blocks.map((b:any)=>{
        const params={...b.params},kind=editorKind(b.type,params)
        if(b.type==='Lookup_n-D')delete params.NumberOfTableDimensions
        return {name:b.name,kind,x:b.pos[0],y:b.pos[1],params,...(b.ref?{child:readTree(systems,systems.find(x=>x.name===b.ref)??null,seen)}:{})}
    })
    const syst=s
    const index=(s:string)=>syst.blocks.findIndex((b:any)=>b.id===s.split('#')[0])
    const wires:Wire[]=s.links.map((l:any)=>{
        const port=Number(l.from.split('#out:')[1]||1)
        const wire:Wire=[index(l.from),index(l.to),Number(l.to.split('#in:')[1]||1)]
        if(port!==1)wire.push(port)
        return wire
    })
    return {blocks,wires}
}
