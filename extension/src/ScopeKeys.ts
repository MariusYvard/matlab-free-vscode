// Work in sample indices, including for irregular grids. Ties select the
// earliest sample, so repeated jumps to an extremum never move the cursor.
export function sampleKey(key:string,current:number,lo:number,hi:number,values:ArrayLike<number>){
    const clamp=(i:number)=>Math.max(lo,Math.min(hi,i))
    switch(key){
        case 'arrowleft': return clamp(current-1)
        case 'arrowright': return clamp(current+1)
        case 'pageup': return clamp(current-Math.max(1,Math.round((hi-lo)/10)))
        case 'pagedown': return clamp(current+Math.max(1,Math.round((hi-lo)/10)))
        case 'end': return hi
        case 'h':
        case 'b': {
            let best=lo
            for(let i=lo+1;i<=hi;i++)
                if(key==='h'?values[i]>values[best]:values[i]<values[best])best=i
            return best
        }
    }
}
