// Numerical geometry shared by the oscilloscope and its headless tests.
type Times=ArrayLike<number>
export function timeAxis(time:Times,lo:number,hi:number,width:number){
    const span=Math.max(1,width-100),duration=time[hi]-time[lo]
    return {
        x:(i:number)=>66+(time[i]-time[lo])/(duration||1)*span,
        nearest:(px:number)=>{
            const target=time[lo]+(px-66)/span*duration
            let a=lo,b=hi
            while(b-a>1){
                const m=(a+b)>>1
                if(time[m]>target)b=m
                else a=m
            }
            return target-time[a]<time[b]-target?a:b
        }
    }
}

export function amplitudeAxis(low:number,high:number,delta:boolean,top:number,height:number){
    // Work in relative units: 2 * maxAbs may overflow and a tick can
    // underflow even if both endpoints are representable.
    const scale=Math.max(Math.abs(low),Math.abs(high))||1
    let a=low/scale,b=high/scale
    if(delta&&(a!==0||b!==0)){a=-1;b=1}
    const pad=(b-a)*.08||.5
    const min=a-pad,max=b+pad
    const y=(value:number)=>top+height*(1-(value/scale-min)/(max-min))
    const rough=(max-min)/Math.max(3,Math.floor(height/38))
    const base=10**Math.floor(Math.log10(rough))
    const spacing=([1,2,2.5,5,10].find(n=>n*base>=rough)??10)*base
    const first=Math.ceil(min/spacing)
    const ticks:number[]=[]
    for(let i=0;i<24;i++){
        const point=(first+i)*spacing
        if(point>max)break
        const v=point*scale
        if(Number.isFinite(v)&&v!==ticks[ticks.length-1])ticks.push(v)
    }
    return {y,ticks}
}
