// Optional MFV_GPU_PROBE=1 in gpu.cjs. Check each sample against an
// independent exhaustive search before reporting dense hover latency.
module.exports=async function probe(page,count){
    return page.evaluate(async n=>{
        const el=canvas(),box=el.getBoundingClientRect(),tooltip=document.querySelector('.probe')
        const w=el.clientWidth,h=el.clientHeight,room=w-(document.querySelector('[data-action=webgl]')?66:0)
        const src=window.sourceXYZ
        function projections(yaw,zoom,tx){
            const a=Math.sin(yaw),b=Math.cos(yaw),s=Math.sin(.48),c=Math.cos(.48)
            const span=Math.abs(a)+Math.abs(b)
            const scale=zoom*Math.min((room-16)/span,(h-24)/(s*span+c*.78))
            return Array.from({length:n},(_,i)=>{
                const x=src[i]/2,y=src[n+i]/2,z=src[2*n+i]/2
                return {x:room/2+tx+scale*(b*x-a*y),y:h/2-scale*(s*(a*x+b*y)+c*z*.78),depth:c*(a*x+b*y)-s*z*.78}
            })
        }
        let current
        el.addEventListener('pointermove',event=>{current=[event.offsetX,event.offsetY]})
        function sample(j){
            const x=j*137%w,y=j*71%h
            el.dispatchEvent(new PointerEvent('pointermove',{clientX:box.left+x,clientY:box.top+y}))
        }
        function check(points){
            const [x,y]=current
            let distance=144,index=-1
            for(let i=0;i<n;i++){
                const p=points[i],d=(x-p.x)**2+(y-p.y)**2
                if(d<distance||(index>=0&&d===distance&&p.depth<points[index].depth)){distance=d;index=i}
            }
            if(index<0){
                if(!tooltip.hidden)throw Error('Unexpected probe at '+current)
            }else{
                const expected=['X','Y','Z'].map((name,i)=>name+'   '+Number(src[i*n+index].toPrecision(6))).join('\n')
                if(tooltip.hidden||tooltip.textContent!==expected)throw Error('Wrong probe at '+current)
                const marker=document.querySelector('.stage .marker').getBoundingClientRect()
                if(Math.abs(marker.x+marker.width/2-box.x-points[index].x)>.1||
                   Math.abs(marker.y+marker.height/2-box.y-points[index].y)>.1)throw Error('Wrong marker at '+current)
            }
        }
        key('Home')
        await settle()
        const points=projections(-.72,1,0)
        const start=performance.now()
        sample(7)
        const first=performance.now()-start
        check(points)
        for(let i=0;i<80;i++){sample(i);check(points)}
        const raw=[]
        for(let i=0;i<31;i++){
            const start=performance.now()
            for(let j=0;j<20;j++)sample(20*i+j)
            raw.push((performance.now()-start)/20)
        }
        key('ArrowRight');key('ArrowLeft',true);key('+')
        await settle()
        const moved=projections(-.72+.14,1.18,-28)
        for(let i=0;i<80;i++){sample(i);check(moved)}
        const sorted=raw.slice().sort((a,b)=>a-b)
        return {first,raw,p50:sorted[15],p95:(sorted[28]+sorted[29])/2}
    },count)
}
