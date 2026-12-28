import {limits,type Chart,type Series} from './Charts'
import type {PlotPacket} from './PlotFrame'

// Only metadata is the identity of a reusable set of controls. It includes
// shape, topology, layout, labels, styles, file and reconstruction notice.
// Coordinates are always compared independently, never inferred from the key.
export function surfaceKey(packet:PlotPacket & {file?:string;reconstructed?:boolean},plots:Chart[]){
    if(packet.values.byteLength>2*1024*1024||!plots.length)return
    for(const p of plots){
        const rows=p.rows??0,cols=p.cols??0
        if((p.kind!=='surf'&&p.kind!=='mesh')||!Number.isSafeInteger(rows)||!Number.isSafeInteger(cols)||
            rows<2||cols<2||rows*cols!==p.x.length||p.x.length!==p.y.length||p.x.length!==p.z?.length)return
    }
    return JSON.stringify([packet.file,packet.reconstructed,packet.spec])
}

export function normalize(data:Series,[lo,hi]=limits(data),out:Series=new Float64Array(data.length)){
    if(hi===lo)out.fill(0)
    else for(let i=0;i<data.length;i++)out[i]=(data[i]-lo)/(hi-lo)-.5
    return out
}

// Compare before writing to preserve signed zero and unchanged normalized
// arrays. Even a single changed extremum can rescale every vertex on an axis.
function replace(target:Series,next:Series){
    for(let i=0;i<target.length;i++){
        if(Object.is(target[i],next[i]))continue
        if(target instanceof Float64Array)target.set(next)
        else for(;i<target.length;i++)target[i]=next[i]
        return true
    }
    return false
}

const axes=['x','y','z'] as const
export function updateSurface(model:Chart,next:Chart,normalized:Series[]|undefined,range:number[],host:HTMLElement){
    let changed=false,heights=false
    for(let i=0;i<3;i++){
        const key=axes[i],axis=model[key]!
        if(!replace(axis,next[key]!))continue
        changed=true
        const bounds=limits(axis)
        if(normalized)normalize(axis,bounds,normalized[i])
        if(key==='z'){
            range[0]=bounds[0];range[1]=bounds[1]
            heights=true
        }
        const labels=host.querySelectorAll('footer [data-axis="'+key+'"] data')
        for(let j=0;j<labels.length;j++){
            const text=String(+bounds[j].toPrecision(4))
            if(labels[j].textContent!==text)labels[j].textContent=text
        }
    }
    return {changed,heights}
}
