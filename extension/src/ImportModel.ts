import {catalog,editorKind,encode,isStepped,makeBlock,ports,tableDefaults,type Model,type Wire} from './BlockModel'
type RawBlock={ref?:string;id:string;type:string;name:string;params:Record<string,string>}
type Graph={blocks:RawBlock[];links:{from:string;to:string;physical?:boolean}[]}
type Source=Graph & {name?:string;expanded?:Graph;expansionError?:string;parameters?:string[]}

// Only the data understood by the simulator is copied. The source is never serialized back.
export function editableCopy(source:Source,systems?:Source[],depth=0,budget={left:100}):Model{
    if(depth>8)throw Error('Huit niveaux maximum dans la copie.')
    if(source.expansionError)throw Error(source.expansionError)
    const external=source.parameters?.filter(p=>!depth||!p.startsWith('In:'))
    if(external?.length)throw Error('Paramètres externes à remplacer par des nombres avant import · '+external.join(', '))
    const {blocks:raw,links}=systems?source:(source.expanded??source)
    budget.left-=raw.length
    if(budget.left<0)throw Error('Import limité à 100 blocs au total.')
    if(!raw.length||raw.length>100||links.length>256)throw Error('Import limité à 100 blocs et 256 liaisons.')
    const ids=new Map<string,number>(),names=new Set<string>()
    const blocks=raw.map(({id,type,name,params:p},i)=>{
        if(!id||ids.has(id))throw Error('Identifiant manquant ou dupliqué.')
        ids.set(id,i)
        const fail=(key:string):never=>{throw Error(`${name} · ${key} non pris en charge dans la copie modifiable.`)}
        let kind=editorKind(type,p)
        if(type==='Lookup_n-D'){
            const even=p.BreakpointsSpecification==='Even spacing'
            if(!p.Table||(!even&&(!p.BreakpointsForDimension1||(kind==='Lookup2D'&&!p.BreakpointsForDimension2))))fail('Table incomplète')
            if(p.SampleTime==='inf')fail('Période infinie')
        }
        if(kind==='ModelReference'&&systems)kind='SubSystem'
        if(kind==='Reference'){
            const path=p.SourceBlock?.replace(/\s/g,'')
            if(path==='simulink/Discontinuities/Quantizer'||path==='dspquant2/Quantizer')kind='Quantizer'
            else if(path==='simulink/MathOperations/RoundingFunction')kind='Rounding'
            else if(path==='simulink/MathOperations/TrigonometricFunction')kind='Trigonometry'
            else if(path==='simulink/MathOperations/MathFunction')kind='Math'
            else if(path==='simulink/MathOperations/Sqrt')kind='Sqrt'
            else if(p.SourceBlock?.endsWith('/PID Controller')||p.SourceBlock?.endsWith('/Discrete PID Controller'))
                kind=p.TimeDomain==='Discrete-time'||p.SourceBlock.includes('Discrete')?'DiscretePIDController':'PIDController'
            else if(p.SourceBlock?.replace(/\s/g,'').endsWith('/SaturationDynamic'))kind='SaturationDynamic'
            else if(p.SourceBlock?.replace(/\s/g,'').endsWith('/DeadZoneDynamic'))kind='DeadZoneDynamic'
            else if(p.SourceBlock?.replace(/\s/g,'').endsWith('/PulseGenerator'))kind='DiscretePulseGenerator'
            else if(p.SourceBlock?.endsWith('/Ramp'))kind='Ramp'
            else if(p.SourceBlock==='simulink/Discrete/Discrete Derivative')kind='DiscreteDerivative'
            else if(p.SourceBlock?.replace(/\s/g,'').endsWith('/CompareToConstant'))kind='CompareToConstant'
        }
        if(kind==='PulseGenerator')kind='DiscretePulseGenerator'
        if(kind==='Add')kind='Sum'
        if(kind==='SineWave')kind='Sin'
        if(kind==='RateTransition')kind='ZeroOrderHold'
        if(kind==='Outport'&&!depth)kind='Scope'
        if(kind==='Inport'&&!depth)fail('Entrée externe')
        if(kind==='SubSystem'&&!systems)fail('Référence absente')
        if(!Object.prototype.hasOwnProperty.call(catalog,kind))fail(type)
        const b=makeBlock(kind,0,0)
        if(type==='Lookup_n-D'&&p.BreakpointsSpecification==='Even spacing')b.params=tableDefaults(kind,true)
        if(kind==='SubSystem'){
            const child=systems?.find(s=>s.name===raw[i].ref)
            if(!raw[i].ref||!child)throw Error('Sous-système non résolu · '+name)
            b.child=editableCopy(child,systems,depth+1,budget)
        }
        if(depth&&['Inport','Outport'].includes(kind)&&p.Port&&p.Port!=='1')b.params.Port=p.Port
        const stem=name.replace(/[^\p{L}\d +_.-]+/gu,' ').trim().slice(0,36).trim()||b.name
        b.name=stem
        for(let n=2;names.has(b.name);n++)b.name=stem+' '+n
        names.add(b.name)
        // Defaults for missing serialized properties must match Rust, not the palette presets.
        const defaults:Record<string,string>={Value:'1',Gain:'1',Time:'1',Before:'0',After:'1',Frequency:'1',Phase:'0',Bias:'0',Amplitude:'1',
            LowerValue:'-0.5',UpperValue:'0.5',LowerLimit:'-0.5',UpperLimit:'0.5',InitialCondition:'0',SampleTime:'-1',P:'1',I:'0',D:'0',N:'100',gainval:'1',
            OnSwitchValue:String(Number.EPSILON),OffSwitchValue:String(Number.EPSILON),ExtrapMethod:isStepped(p.InterpMethod)?'Clip':'Linear',
            DelayLength:'1',A:'[1]',B:'[1]',C:'[1]',X0:'[0]',relop:'<=',Operator:b.params.Operator??'<=',Inputs:kind==='Product'?'**':'++'}
        const accept:Record<string,string[]>={Commented:['off'],ExternalReset:['none'],InitialConditionSource:['internal'],LimitOutput:['off'],
            Form:['Parallel'],InitialConditionForIntegrator:['0','0.0'],InitialConditionForFilter:['0','0.0'],IntegratorMethod:['Forward Euler','Integration: Forward Euler'],
            FilterMethod:['Forward Euler'],PortDimensions:['1','-1'],SineType:['Time based'],TimeSource:['Use simulation time'],
            DelayLengthSource:['Dialog'],UseKiTs:['off'],TrackingMode:['off'],LimitIntegrator:['off'],UseExternalTs:['off']}
        if(kind==='Trigonometry')Object.assign(accept,{AngleUnit:['radian'],ApproximationMethod:['None'],OutputSignalType:['real','auto']})
        if(kind==='Math'||kind==='Sqrt')Object.assign(accept,{AlgorithmType:['Exact'],OutputSignalType:['real','auto']})
        if(type==='Lookup_n-D')Object.assign(accept,{
            NumberOfTableDimensions:[p.NumberOfTableDimensions],DataSpecification:['Table and breakpoints'],
            BreakpointsSpecification:['Explicit values'],TableSource:['Dialog'],BreakpointsForDimension1Source:['Dialog'],
            BreakpointsForDimension2Source:['Dialog'],UseOneInputPortForAllInputData:['off'],
            DiagnosticForOutOfRangeInput:['None'],SupportTunableSize:['off']
        })
        for(const [key,value] of Object.entries(p)){
            if(Object.prototype.hasOwnProperty.call(b.params,key))continue
            if(Object.prototype.hasOwnProperty.call(accept,key)&&accept[key].includes(value))continue
            if(kind==='SubSystem'&&['ModelNameDialog','ModelName'].includes(key))continue
            if(['SourceType','SourceBlock','Port'].includes(key))continue
            if(key==='SampleTime'&&['-1','0','inf'].includes(value))continue
            if(kind.includes('PID')&&['Controller','TimeDomain','Kb','LowerSaturationLimit','UpperSaturationLimit','AntiWindupMode','SatLimitsSource'].includes(key))continue
            if(key==='OutPortSampleTime'&&kind==='ZeroOrderHold')continue
            if(key==='Inputs'&&['Logic','MinMax'].includes(kind)&&value==='2')continue
            fail(key)
        }
        for(const key of Object.keys(b.params)){
            let value=p[key]??defaults[key]??b.params[key]
            if(key==='Inputs'&&['Product','Sum'].includes(kind)){
                value=value.replace(/\|/g,'')
                if(/^[23]$/.test(value))value=(kind==='Product'?'*':'+').repeat(Number(value))
            }
            if(key==='SampleTime')value=p.OutPortSampleTime??value
            if(['Numerator','Denominator','Zeros','Poles','A','B','C','X0'].includes(key)&&!value.startsWith('['))value='['+value+']'
            if(kind.includes('PID')&&['P','I','D'].includes(key)&&p.Controller){
                if(!['P','I','PI','PID','PD'].includes(p.Controller))fail('Controller')
                if(!p.Controller.includes(key))value='0'
            }
            b.params[key]=value
        }
        return b
    })
    function endpoint(value:string,dir:string){
        const [id,suffix,...extra]=value.split('#')
        const index=ids.get(id)
        if(index===undefined||extra.length||suffix!==undefined&&!suffix.startsWith(dir+':'))throw Error('Connexion inconnue.')
        return [index,suffix===undefined?1:Number(suffix.slice(dir.length+1))]
    }
    const wires:Wire[]=links.map(l=>{
        const [a,out]=endpoint(l.from,'out'),[b,p]=endpoint(l.to,'in')
        if(l.physical)throw Error('Seules les liaisons scalaires et virtuelles sont modifiables.')
        return out===1?[a,b,p]:[a,b,p,out]
    })
    if(depth===0&&!blocks.some(b=>b.kind==='Scope')){
        const probes=blocks.flatMap((b,i)=>/Integrator|TransferFcn|ZeroPole|StateSpace|PIDController|UnitDelay|ZeroOrderHold|DiscreteDerivative/.test(b.kind)?[i]:[])
        if(!probes.length||probes.length>4)throw Error('Ajoutez un oscilloscope au modèle source.')
        const scope=makeBlock('Scope',0,0)
        for(let n=2;names.has(scope.name);n++)scope.name='Oscilloscope '+n
        scope.params.NumInputPorts=String(probes.length)
        probes.forEach((id,j)=>wires.push([id,blocks.length,j+1]))
        blocks.push(scope)
    }
    const model={blocks,wires}
    arrange(model)
    if(!depth)encode(model)
    return model
}

// Use the longest incoming path where possible. Break feedback loops at the first reachable input.
export function arrange({blocks,wires}:Model){
    const pending=new Set(blocks.map((_,i)=>i)),depth=new Map<number,number>()
    const rows:number[]=[]
    while(pending.size){
        const list=Array.from(pending)
        const parents=(i:number)=>wires.filter(w=>w[1]===i).map(w=>w[0])
        const index=list.find(i=>!ports(blocks[i])||parents(i).every(j=>depth.has(j)))??
            list.find(i=>parents(i).some(j=>depth.has(j)))??list[0]
        const col=Math.min(20,Math.max(0,...parents(index).map(j=>(depth.get(j)??-1)+1)))
        let slot=col
        while((rows[slot]??0)>=28)slot=(slot+1)%21
        const row=rows[slot]??0
        blocks[index].x=30+slot*190
        blocks[index].y=60+row*140
        rows[slot]=row+1
        depth.set(index,slot)
        pending.delete(index)
    }
}
