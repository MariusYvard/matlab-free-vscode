export interface Vertex { x:number; y:number }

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
