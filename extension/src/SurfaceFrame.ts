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
    let smallEdit:number[]|undefined
    for(let i=0;i<3;i++){
        const key=axes[i],axis=model[key]!
        // A sparse edit to Z leaves every other projected vertex unchanged
        // only if both horizontal axes and the normalization range are fixed.
        if(key==='z'&&!changed&&axis.length>=256){
            const edits:number[]=[]
            for(let j=0;j<axis.length&&edits.length<=32;j++)if(!Object.is(axis[j],next.z![j]))edits.push(j)
            if(!edits.length)continue
            if(edits.length<=32)smallEdit=edits
        }
        if(!replace(axis,next[key]!))continue
        changed=true
        const bounds=limits(axis)
        if(normalized)normalize(axis,bounds,normalized[i])
        if(key==='z'){
            if(range[0]!==bounds[0]||range[1]!==bounds[1])smallEdit=undefined
            range[0]=bounds[0];range[1]=bounds[1]
            heights=true
        }
        const labels=host.querySelectorAll('footer [data-axis="'+key+'"] data')
        for(let j=0;j<labels.length;j++){
            const text=String(+bounds[j].toPrecision(4))
            if(labels[j].textContent!==text)labels[j].textContent=text
        }
    }
    return {changed,heights,smallEdit}
}

// Bounding rectangle of every face incident to an edited vertex, before
// and after projection. Every overlapping face will be replayed in order.
export function damageBounds(indices:number[],points:{x:number;y:number}[],rows:number,cols:number,
    project:(i:number)=>{x:number;y:number},w:number,h:number){
    let left=Infinity,top=Infinity,right=-Infinity,bottom=-Infinity
    const include=({x,y}:{x:number;y:number})=>{
        left=Math.min(left,x);top=Math.min(top,y)
        right=Math.max(right,x);bottom=Math.max(bottom,y)
    }
    for(const k of indices){
        const row=k%rows,col=Math.floor(k/rows)
        for(let x=Math.max(0,col-1);x<=Math.min(cols-1,col+1);x++){
            for(let y=Math.max(0,row-1);y<=Math.min(rows-1,row+1);y++)include(points[x*rows+y])
        }
        include(project(k))
    }
    // Leave room for stroke caps and antialiasing. A large invalidation
    // costs less to draw in full than to test each face for intersection.
    left=Math.floor(left)-4;top=Math.floor(top)-4
    right=Math.ceil(right)+4;bottom=Math.ceil(bottom)+4
    if((right-left)*(bottom-top)<w*h*.4)return {left,top,right,bottom}
}
