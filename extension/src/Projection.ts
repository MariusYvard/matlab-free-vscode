export interface Vertex { x:number; y:number }
export interface ProjectionView {
    co:number;si:number;cp:number;sp:number;cx:number;cy:number;unit:number;zScale:number
}
type SurfaceVertex=Vertex & {depth:number;z:number}

// Each octant has three far faces. Cache 72 world-space endpoints instead
// of rebuilding a coordinate array and a vertex object for each one on
// every gesture. Retain the original path order and per-segment alpha.
const boxes:Float64Array[]=[]
function box(octant:number){
    const far=[1,2,4].map(bit=>(octant&bit) ? .5 : -.5)
    const data=new Float64Array(216)
    let at=0
    for(let i=0;i<3;i++){
        const push=(u:number,v:number)=>{
            data[at+i]=far[i]
            data[at+(i+1)%3]=u
            data[at+(i+2)%3]=v
            at+=3
        }
        for(let j=0;j<=5;j++){
            const t=j/5-.5
            push(t,-.5);push(t,.5)
            push(-.5,t);push(.5,t)
        }
    }
    return data
}
export function drawBox(c:CanvasRenderingContext2D,v:ProjectionView,grid:boolean){
    const {co,si,cp,sp,cx,cy,unit,zScale}=v
    const index=(si*cp>=0?1:0)|(co*cp>=0?2:0)|(-sp>=0?4:0)
    const p=boxes[index]??=box(index)
    for(let i=0;i<p.length;i+=12){
        const tick=(i/12)%6,outer=tick===0||tick===5
        if(!grid&&!outer)continue
        c.globalAlpha=outer ? .18 : .105
        for(let j=i;j<i+12;j+=6){
            const x=p[j],y=p[j+1],u=p[j+3],w=p[j+4]
            c.beginPath()
            c.moveTo(cx+(co*x-si*y)*unit,cy-(sp*(si*x+co*y)+cp*p[j+2]*zScale)*unit)
            c.lineTo(cx+(co*u-si*w)*unit,cy-(sp*(si*u+co*w)+cp*p[j+5]*zScale)*unit)
            c.stroke()
        }
    }
    c.globalAlpha=1
}

// For linked views on the same XY grid, yaw is the only camera setting
// affecting the two horizontal projections. Keep the unscaled doubles so
// each view can still have a different size, elevation, Z range and legend.
export class HorizontalPlane {
    private readonly xy:Float64Array
    private yaw=NaN
    constructor(size:number){
        this.xy=new Float64Array(2*size)
    }
    rotate(x:ArrayLike<number>,y:ArrayLike<number>,yaw:number,co:number,si:number,
        surface?:{view:ProjectionView;z:ArrayLike<number>;points:SurfaceVertex[]}){
        const xy=this.xy
        if(this.yaw!==yaw){
            // Fuse projection of the first surface with the shared XY pass.
            // The other views only consume the horizontal coordinates.
            for(let i=0;i<x.length;i++){
                const u=co*x[i]-si*y[i],d=si*x[i]+co*y[i]
                xy[2*i]=u
                xy[2*i+1]=d
                if(surface){
                    const v=surface.view,p=surface.points[i],z=surface.z[i]
                    p.x=v.cx+u*v.unit
                    p.y=v.cy-(v.sp*d+v.cp*z*v.zScale)*v.unit
                    p.depth=v.cp*d-v.sp*z*v.zScale
                    p.z=z
                }
            }
            this.yaw=yaw
        }else if(surface){
            const {view:v,points,z}=surface
            for(let i=0;i<x.length;i++){
                const p=points[i],d=xy[2*i+1],height=z[i]
                p.x=v.cx+xy[2*i]*v.unit
                p.y=v.cy-(v.sp*d+v.cp*height*v.zScale)*v.unit
                p.depth=v.cp*d-v.sp*height*v.zScale
                p.z=height
            }
        }
        return xy
    }
}

export interface Cell { k:number; depth:number }
// Point probes index the original array. Sort reusable indices, rather
// than moving vertices or making another array of all points per gesture.
export class CloudOrder {
    private entries:Cell[]=[]
    private order?:DepthBuffer<Cell>
    paint(points:readonly {depth:number}[],codes?:Uint8Array){
        const entries=this.entries
        let n=0
        for(let i=0;i<points.length;i++){
            if(codes?.[i])continue
            const cell=entries[n]??={k:i,depth:0}
            cell.k=i
            cell.depth=points[i].depth
            n++
        }
        entries.length=n
        // Zoom or pan changes the visible count. Keep the histogram
        // sized for the complete cloud instead of resizing it repeatedly.
        if(codes){
            entries.sort(compareDepth)
            return entries
        }
        this.order=orderCells(entries,this.order,true)
        return this.order?.sorted??entries
    }
}
export interface DepthBuffer<T extends Cell>{
    offsets:Uint32Array
    cells:T[]
    sorted?:T[]
}
const compareDepth=(a:Cell,b:Cell)=>b.depth-a.depth||a.k-b.k

// Keep painter order exact. On rotation, sorting all cells by comparison
// repeatedly crosses the JS comparator boundary. Distribute by depth first,
// then order adjacent cells using the original doubles and column-major ID.
// The histogram never quantizes the actual depths or changes tie-breaking.
export function orderCells<T extends Cell>(cells:T[],scratch?:DepthBuffer<T>,borrow=false,
    min=Infinity,max=-Infinity){
    // On any fallback the source is sorted in place. Never return the
    // partially distributed or previously sorted buffer as a valid order.
    if(scratch)scratch.sorted=undefined
    const n=cells.length
    if(n<512){cells.sort(compareDepth);return scratch}
    // A renderer can collect both bounds while updating the depth field.
    if(min===Infinity)for(let i=0;i<n;i++){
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
    // The painter can directly consume this order until the next sort.
    // Keeping the source in grid order also makes the next depth pass local.
    if(borrow)scratch.sorted=ordered
    else for(let i=0;i<n;i++)cells[i]=ordered[i]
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
