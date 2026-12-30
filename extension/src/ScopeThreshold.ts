type Vector=ArrayLike<number>

// Only called for segments whose endpoints differ in threshold state.
// Avoid overflowing the full voltage swing or losing a small DC difference.
function fraction(x:number,y:number,threshold:number){
    let left=Math.abs(x-threshold),right=Math.abs(y-threshold)
    if(!Number.isFinite(left+right)){
        left=Math.abs(x/2-threshold/2)
        right=Math.abs(y/2-threshold/2)
    }
    return left/(left+right)
}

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
            firstEdge??=time[i]+dt*fraction(x,y,threshold)
            weight=high?fraction(x,y,threshold):fraction(y,x,threshold)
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

// A cycle starts and ends at interpolated rising crossings. Do not count
// either partial cycle at the interval boundaries. Duty is weighted by
// actual period, so it remains meaningful on a variable-step time grid.
export function cycleStats(t:Vector,y:Vector,a:number,b:number,threshold:number){
    const lo=Math.min(a,b),hi=Math.max(a,b)
    if(!Number.isInteger(lo)||!Number.isInteger(hi)||lo<0||hi>=t.length||hi>=y.length||
        !Number.isFinite(threshold)||!Number.isFinite(y[lo]))return
    const duration=t[hi]-t[lo]
    if(!(duration>0)||!Number.isFinite(duration))return
    let first:number|undefined,rise:number|undefined,fall=0,count=0,on=0,error=0
    for(let i=lo+1;i<=hi;i++){
        const dt=t[i]-t[i-1]
        if(!Number.isFinite(dt)||dt<0||!Number.isFinite(y[i]))return
        if((y[i]>threshold)===(y[i-1]>threshold))continue
        const edge=t[i-1]+dt*fraction(y[i-1],y[i],threshold)
        if(y[i]<=threshold){
            fall=edge
            continue
        }
        first??=edge
        if(rise!==undefined&&edge>rise){
            const add=fall-rise-error,next=on+add
            error=next-on-add
            on=next
            count++
        }
        rise=edge
    }
    if(!count||first===undefined||rise===undefined)return {count:0}
    const span=rise-first
    return {count,period:span/count,frequency:count/span,duty:100*Math.min(1,Math.max(0,on/span))}
}

// Keep A and B on actual samples. Return the interpolated edge separately.
// Forward navigation lands on the right endpoint, backward on the left.
export function findEdge(t:Vector,y:Vector,current:number,lo:number,hi:number,direction:1|-1,threshold:number){
    if(!Number.isFinite(threshold)||current<lo||current>hi||lo<0||hi>=y.length||hi>=t.length)return
    for(let i=direction===1?current+1:current;i>lo&&i<=hi;i+=direction){
        const x=y[i-1],v=y[i],dt=t[i]-t[i-1]
        if(!Number.isFinite(x)||!Number.isFinite(v)||!Number.isFinite(dt)||dt<0)return
        if((x>threshold)!==(v>threshold))return {
            index:direction===1?i:i-1,rising:v>threshold,
            time:t[i-1]+dt*fraction(x,v,threshold)
        }
    }
}
