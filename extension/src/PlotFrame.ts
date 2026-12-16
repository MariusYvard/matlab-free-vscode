import type {Chart} from './Charts'

// Keep the field order identical to core/src/plot_frame.rs.
const axes=['x','y','z','u','v','theta','radius','omega','edges']
const bounds=['lower','upper']
const littleEndian=new Uint8Array(new Uint16Array([1]).buffer)[0]===1
export interface PlotPacket {spec:Record<string,any>[]; values:ArrayBuffer}

function transform(spec:Record<string,any>[], field:(value:any)=>unknown){
    function visit(meta:Record<string,any>,keys:string[]){
        const result={...meta}
        for(const k of keys)if(meta[k]!=null)result[k]=field(meta[k])
        return result
    }
    return spec.map(p=>{
        const item=visit(p,axes)
        if(p.intervals)item.intervals=visit(p.intervals,bounds)
        return item
    })
}

// Sequence replies still use their original transactional wire format.
export function packPlots(plots:Chart[]):PlotPacket {
    const arrays:ArrayLike<number>[]=[]
    let count=0
    const spec=transform(plots,a=>{arrays.push(a);count+=a.length;return a.length})
    const data=new Float64Array(count)
    let offset=0
    for(const a of arrays){data.set(a,offset);offset+=a.length}
    return {spec,values:data.buffer}
}

export function unpackPlots(packet:PlotPacket, plain=false):Chart[]{
    const {spec,values}=packet
    if(!Array.isArray(spec)||!(values instanceof ArrayBuffer)||values.byteLength%8)
        throw Error('Trame de figures incorrecte')
    let offset=0
    const plots=transform(spec,n=>{
        if(!Number.isSafeInteger(n)||n<0||n>(values.byteLength-offset)/8)
            throw Error('Longueur de série incorrecte')
        const view=new Float64Array(values,offset,n)
        offset+=8*n
        return plain?Array.from(view,x=>Number.isNaN(x)?null:x):view
    })
    if(offset!==values.byteLength)throw Error('Octets de figures excédentaires')
    return plots as Chart[]
}

interface SplitFigures {figureHeader:string; values:ArrayBuffer}
export function isFigureFrame(value:unknown):value is Uint8Array|SplitFigures {
    return value instanceof Uint8Array || (!!value && typeof value==='object' &&
        'figureHeader' in value && typeof value.figureHeader==='string' &&
        'values' in value && value.values instanceof ArrayBuffer)
}

export function readFigures(frame:Uint8Array|SplitFigures){
    if(!(frame instanceof Uint8Array)){
        if(!isFigureFrame(frame)||frame.values.byteLength%8)throw Error('Trame de figures incorrecte')
        return decode(frame.figureHeader,frame.values)
    }
    const header=new DataView(frame.buffer,frame.byteOffset,frame.byteLength)
    if(frame.byteLength<8||header.getUint32(0)!==0x4d465031)throw Error('En-tête de figures incorrect')
    const end=8+header.getUint32(4,true), start=Math.ceil(end/8)*8
    if(start>frame.length||frame.length%8)throw Error('Trame de figures tronquée')
    const meta=new TextDecoder().decode(frame.subarray(8,end))
    // Do not expose text, workspace descriptions or pooled pipe bytes to the page.
    return decode(meta,Uint8Array.from(frame.subarray(start)).buffer)
}

function decode(meta:string,values:ArrayBuffer){
    const {plots:spec,...report}=JSON.parse(meta)
    if(!littleEndian){
        const src=new DataView(values)
        for(let i=0;i<values.byteLength;i+=8)src.setFloat64(i,src.getFloat64(i,true),false)
    }
    const packet:PlotPacket={spec,values}
    let arrays:Chart[]|undefined
    Object.defineProperty(report,'plots',{enumerable:true,configurable:true,
        get:()=>arrays??=unpackPlots(packet,true), set:value=>{arrays=value}})
    return {report,packet}
}
