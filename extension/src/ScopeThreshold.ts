// The state is strictly y > threshold on the Scope's piecewise-linear
// trace. A plateau at the threshold is not active. Repeated timestamps
// can change state instantaneously but contribute no duration.
export function thresholdStats(time:ArrayLike<number>,values:ArrayLike<number>,a:number,b:number,threshold:number){
    const first=Math.min(a,b),last=Math.max(a,b)
    if(!Number.isInteger(first)||!Number.isInteger(last)||first<0||last>=time.length||last>=values.length||
        !Number.isFinite(threshold)||!Number.isFinite(values[first]))return
    const duration=time[last]-time[first]
    if(!(duration>0)||!Number.isFinite(duration))return
    let up=0,down=0,above=0,error=0,firstEdge:number|undefined
    let high=values[first]>threshold
    for(let i=first;i<last;i++){
        const dt=time[i+1]-time[i],x=values[i],y=values[i+1]
        if(!Number.isFinite(dt)||dt<0||!Number.isFinite(y))return
        const next=y>threshold
        let weight=high?1:0
        if(high!==next){
            // Normally subtract before rescaling to retain small differences
            // on a large DC offset. Halve first only on overflow.
            let left=Math.abs(x-threshold),right=Math.abs(y-threshold)
            if(!Number.isFinite(left+right)){
                left=Math.abs(x/2-threshold/2)
                right=Math.abs(y/2-threshold/2)
            }
            const span=left+right
            firstEdge??=time[i]+dt*(left/span)
            weight=(high?left:right)/span
            if(next)up++
            else down++
        }
        const increment=weight*(dt/duration)-error,total=above+increment
        error=total-above-increment
        above=total
        high=next
    }
    return {up,down,firstEdge,above:Math.max(0,Math.min(1,above))*duration}
}
