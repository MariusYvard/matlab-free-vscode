export interface Vertex { x:number; y:number }

export interface Cell { k:number; depth:number }
export interface DepthBuffer<T extends Cell>{
    offsets:Uint32Array
    cells:T[]
}
const compareDepth=(a:Cell,b:Cell)=>b.depth-a.depth||a.k-b.k

// Keep painter order exact. On rotation, sorting all cells by comparison
// repeatedly crosses the JS comparator boundary. Distribute by depth first,
// then order adjacent cells using the original doubles and column-major ID.
// The histogram never quantizes the actual depths or changes tie-breaking.
export function orderCells<T extends Cell>(cells:T[],scratch?:DepthBuffer<T>){
    const n=cells.length
    if(n<512){cells.sort(compareDepth);return scratch}
    let min=Infinity,max=-Infinity
    for(let i=0;i<n;i++){
        const depth=cells[i].depth
        if(!Number.isFinite(depth)){cells.sort(compareDepth);return scratch}
        if(depth<min)min=depth
        if(depth>max)max=depth
    }
    const bins=Math.min(32768,n)
    const scale=(bins-1)/(max-min)
    // Flat surfaces and exceptional ranges take the comparison path.
    if(!Number.isFinite(scale)||!scale){cells.sort(compareDepth);return scratch}
    if(!scratch||scratch.offsets.length!==bins||scratch.cells.length!==n){
        scratch={offsets:new Uint32Array(bins),cells:new Array<T>(n)}
    }
    const {offsets,cells:ordered}=scratch
    offsets.fill(0)
    for(let i=0;i<n;i++)offsets[(max-cells[i].depth)*scale|0]++
    let count=0
    for(let i=0;i<bins;i++){
        const size=offsets[i]
        offsets[i]=count
        count+=size
    }
    for(let i=0;i<n;i++){
        const item=cells[i]
        ordered[offsets[(max-item.depth)*scale|0]++]=item
    }
    // Bounded insertion sort handles tightly grouped depths. A near-flat
    // sheet with a single outlier may put almost every cell in one bin.
    let budget=n*3
    for(let i=1;i<n;i++){
        const item=ordered[i]
        let j=i
        while(j&&compareDepth(ordered[j-1],item)>0){
            if(--budget<0){cells.sort(compareDepth);return scratch}
            ordered[j]=ordered[j-1]
            j--
        }
        ordered[j]=item
    }
    for(let i=0;i<n;i++)cells[i]=ordered[i]
    return scratch
}

// Each bit denotes one half-plane outside the canvas. A shared bit for
// all vertices rejects the entire primitive, even for non-convex cells.
// Opposite sides must not reject an edge crossing the viewport.
export function clipCodes(points:readonly Vertex[],width:number,height:number,pad:number,out:Uint8Array) {
    let any=0
    for(let i=0;i<points.length;i++){
        const {x,y}=points[i]
        const code=(x < -pad ? 1 : x > width+pad ? 2 : 0) |
                   (y < -pad ? 4 : y > height+pad ? 8 : 0)
        out[i]=code
        any|=code
    }
    return any?out:undefined
}

// Check a bounded span of projected points against the actual segment,
// including its endpoints. This keeps reversals and never drops a peak
// outside the tolerance. The probe still searches every original sample.
export function chordEnd(points:readonly Vertex[],start:number,tolerance:number) {
    const a=points[start],limit=tolerance*tolerance
    let end=Math.min(start+16,points.length-1)
    while(end>start+1){
        const dx=points[end].x-a.x,dy=points[end].y-a.y
        const norm=dx*dx+dy*dy
        let i=start+1
        for(;i<end;i++){
            const x=points[i].x-a.x,y=points[i].y-a.y
            const t=norm?Math.min(1,Math.max(0,(x*dx+y*dy)/norm)):0
            if((x-dx*t)**2+(y-dy*t)**2>limit)break
        }
        if(i===end)return end
        end=start+((end-start)>>1)
    }
    return end
}

// Same segment bound as chordEnd, in interleaved CSS coordinates. Check
// the midpoint first so sharp turns need not scan the whole candidate.
// For an interior projection compare squared area to avoid division.
export function packedEnd(xy:Float64Array,start:number,tolerance:number) {
    const ax=xy[2*start],ay=xy[2*start+1],limit=tolerance*tolerance
    let end=Math.min(start+16,xy.length/2-1)
    while(end>start+1){
        const dx=xy[2*end]-ax,dy=xy[2*end+1]-ay,norm=dx*dx+dy*dy
        const mid=(end+start)>>1
        let i=start
        for(;i<end;i++){
            if(i===mid)continue
            const k=i===start?mid:i,x=xy[2*k]-ax,y=xy[2*k+1]-ay
            const dot=x*dx+y*dy
            if(dot<=0?x*x+y*y>limit:dot>=norm?(x-dx)**2+(y-dy)**2>limit:(x*dy-y*dx)**2>limit*norm)break
        }
        if(i===end)return end
        end=mid
    }
    return end
}
