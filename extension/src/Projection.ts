export interface Vertex { x:number; y:number }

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
