// Deliberately small, lossless editing format. Foreign MDL stays in the reader.
export type Block={kind:string;name:string;x:number;y:number;params:Record<string,string>}
export type Wire=[number,number,number]
export type Model={blocks:Block[];wires:Wire[]}
interface Spec {label:string;symbol:string;inputs:number;params:Record<string,string>}
export const catalog:Record<string,Spec>={
    Step:{label:'Échelon',symbol:'↱',inputs:0,params:{Time:'0.5',Before:'0',After:'1'}},
    Constant:{label:'Constante',symbol:'1',inputs:0,params:{Value:'1'}},
    Sin:{label:'Sinusoïde',symbol:'∿',inputs:0,params:{Amplitude:'1',Frequency:'2',Phase:'0',Bias:'0'}},
    Gain:{label:'Gain',symbol:'×',inputs:1,params:{Gain:'2'}},
    Sum:{label:'Somme',symbol:'Σ',inputs:2,params:{Inputs:'+-'}},
    Integrator:{label:'Intégrateur',symbol:'∫',inputs:1,params:{InitialCondition:'0'}},
    TransferFcn:{label:'Transfert',symbol:'G(s)',inputs:1,params:{Numerator:'[1]',Denominator:'[1 1]'}},
    PIDController:{label:'PID continu',symbol:'PID',inputs:1,params:{P:'1',I:'0.2',D:'0',N:'10'}},
    DiscretePIDController:{label:'PID discret',symbol:'PID(z)',inputs:1,params:{P:'1',I:'0.2',D:'0',N:'10',SampleTime:'0.05'}},
    DiscreteIntegrator:{label:'Intégrateur discret',symbol:'Σ Ts',inputs:1,params:{gainval:'1',InitialCondition:'0',SampleTime:'0.05'}},
    DiscreteTransferFcn:{label:'Transfert discret',symbol:'G(z)',inputs:1,params:{Numerator:'[0.2]',Denominator:'[1 -0.8]',SampleTime:'0.05'}},
    StateSpace:{label:'État continu',symbol:'A B C D',inputs:1,params:{A:'[-1]',B:'[1]',C:'[1]',D:'0',X0:'[0]'}},
    DiscreteStateSpace:{label:'État discret',symbol:'A B C D',inputs:1,params:{A:'[0.8]',B:'[0.2]',C:'[1]',D:'0',X0:'[0]',SampleTime:'0.05'}},
    UnitDelay:{label:'Retard',symbol:'z⁻¹',inputs:1,params:{InitialCondition:'0',SampleTime:'0.05'}},
    ZeroOrderHold:{label:'Maintien',symbol:'ZOH',inputs:1,params:{SampleTime:'0.05'}},
    Saturate:{label:'Saturation',symbol:'⌇',inputs:1,params:{LowerLimit:'-1',UpperLimit:'1'}},
    Scope:{label:'Oscilloscope',symbol:'∿',inputs:1,params:{NumInputPorts:'1'}}
}
export function ports(b:Block){return b.kind==='Scope'?Number(b.params.NumInputPorts):catalog[b.kind].inputs}
export function makeBlock(kind:string,x:number,y:number):Block{
    const spec=catalog[kind]
    return {kind,x,y,name:spec.label,params:{...spec.params}}
}
export function starter():Model{
    return {blocks:['Step','Gain','TransferFcn','Scope'].map((k,i)=>makeBlock(k,50+i*195,100)),wires:[[0,1,1],[1,2,1],[2,3,1]]}
}
const preamble='Model {\n  Name "MATLABFreeDiagram"\n  System {\n'
const check=(ok:boolean)=>{if(!ok)throw Error('Bloc, paramètre ou connexion invalide. Vérifiez le schéma.')}
export function encode({blocks,wires}:Model){
    check(Array.isArray(blocks)&&blocks.length<=100&&Array.isArray(wires)&&wires.length<=256)
    const names=new Set<string>(),used=new Set<string>()
    let text=preamble
    for(const b of blocks){
        check(typeof b.kind==='string'&&Object.prototype.hasOwnProperty.call(catalog,b.kind))
        if(typeof b.name!=='string'||!/^[\p{L}\d +_.-]{1,40}$/u.test(b.name)||b.name.trim()!==b.name||names.has(b.name))
            throw Error('Chaque bloc doit avoir un nom distinct de 1 à 40 caractères, sans guillemets.')
        names.add(b.name)
        check([b.x,b.y].every(n=>Number.isInteger(n)&&n>=0&&n<=4000))
        text+=`    Block {\n      BlockType ${b.kind}\n      Name "${b.name}"\n      Position [${b.x}, ${b.y}, ${b.x+130}, ${b.y+64}]\n`
        for(const key of Object.keys(catalog[b.kind].params)){
            const value=b.params[key]
            if(typeof value!=='string'||value.length>120||!value.trim()||!(key==='Inputs'?/^[+-]{2}$/.test(value):
                key==='NumInputPorts'?/^[1-4]$/.test(value):
                ['A','B','C','X0'].includes(key)?/^\[[-+0-9eE.,; ]+\]$/.test(value):
                ['Numerator','Denominator'].includes(key)?/^\[[-+0-9eE., ]+\]$/.test(value):
                /^[-+.\deE]+$/.test(value)&&Number.isFinite(Number(value))))throw Error(`${b.name} · valeur incorrecte pour ${key}`)
            text+=`      ${key} "${value}"\n`
        }
        text+='    }\n'
    }
    for(const [a,b,p] of wires){
        check([a,b,p].every(Number.isInteger)&&!!blocks[a]&&!!blocks[b]&&blocks[a].kind!=='Scope'&&p>0&&p<=ports(blocks[b])&&!used.has(b+':'+p))
        used.add(b+':'+p)
        text+=`    Line {\n      SrcBlock "${blocks[a].name}"\n      SrcPort 1\n      DstBlock "${blocks[b].name}"\n      DstPort ${p}\n    }\n`
    }
    return text+'  }\n}\n'
}
export async function decode(text:string,diagram:(text:string)=>Promise<any>):Promise<Model>{
    const src=text.replace(/\r\n/g,'\n')
    if(!src.startsWith(preamble)||src.length>256*1024)throw Error('Cet éditeur accepte uniquement les schémas créés avec la commande Nouveau diagramme. Utilisez la visionneuse pour les autres modèles.')
    if(src===encode({blocks:[],wires:[]}))return {blocks:[],wires:[]}
    const {systems}=await diagram(src)
    const s=systems[0]
    const blocks:Block[]=s.blocks.map((b:any)=>({name:b.name,kind:b.type,x:b.pos[0],y:b.pos[1],params:b.params}))
    const index=(s:string)=>blocks.findIndex(b=>b.name===s.split('#')[0])
    const wires:Wire[]=s.links.map((l:any)=>[index(l.from),index(l.to),Number(l.to.split('#in:')[1])])
    const model={blocks,wires}
    if(encode(model)!==src)throw Error('Ce MDL contient des données supplémentaires. Édition suspendue pour les préserver.')
    return model
}