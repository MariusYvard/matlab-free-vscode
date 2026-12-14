export interface Chart {
    kind: 'plot'|'scatter'|'mesh'|'surf'|'stairs'|'area'|'stem'|'bar'|'histogram'|'plot3'|'scatter3'|'imagesc'|'heatmap'|'contour'
    x: number[]
    y: number[]
    z?: number[]
    rows?: number
    cols?: number
    layout?: [number,number,number]
    title?:string
    style?:string
    xlabel?:string
    ylabel?:string
    zlabel?:string
}

const html=(s:string)=>s.replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/>/g,'&gt;').replace(/"/g,'&quot;')
const label=(n:number)=>+n.toPrecision(4)
const limits=(axis:number[])=>[Math.min(...axis),Math.max(...axis)]
const scale=(v:number,a:number,b:number)=>a===b ? .5 : (v-a)/(b-a)
const color=(h:number)=>`hsl(${Math.round(235-190*h)} 68% ${Math.round(36+28*h)}%)`
const toolbar=(rotate:boolean)=>`<nav><button data-action="in" aria-label="Zoom avant">+</button><button data-action="out" aria-label="Zoom arrière">−</button><button data-action="reset">Réinitialiser</button></nav>
<small>${rotate?'Glisser pour tourner · Maj + glisser pour déplacer':'Glisser pour déplacer'} · Molette pour zoomer</small>`

function interactive(p:Chart) {
    const axes=[p.x,p.y,p.z!].map((v,i)=>`${html([p.xlabel,p.ylabel,p.zlabel][i]||'xyz'[i])} [${limits(v).map(label).join(', ')}]`)
    return `<div class="interactive">${toolbar(true)}<canvas tabindex="0" aria-label="Vue 3D. Flèches pour tourner, plus ou moins pour zoomer, zéro pour réinitialiser." width="960" height="640" data-plot="${html(JSON.stringify(p))}"></canvas><small>${axes.join(' · ')}</small></div>`
}
function grid(p:Chart) {
    const rows=p.rows!,cols=p.cols!,z=p.z!
    const [a,b]=limits(z)
    const w=660/cols,h=320/rows
    const shapes:string[]=[]
    for(let i=0;i<rows;i++) for(let j=0;j<cols;j++){
        const k=i+j*rows
        if(p.kind!=='contour'){
            shapes.push(`<rect x="${40+j*w}" y="${10+i*h}" width="${w+.2}" height="${h+.2}" fill="${color(scale(z[k],a,b))}"><title>${label(z[k])}</title></rect>`)
        } else if (i+1<rows && j+1<cols && a!==b){
            const vertices=[k,k+rows,k+rows+1,k+1]
            for(let s=1;s<11;s++){
                const v=a+(b-a)*s/11
                const pts:string[]=[]
                for(let l=0;l<4;l++){
                    const u=vertices[l],t=vertices[(l+1)%4]
                    if((z[u]<v)===(z[t]<v))continue
                    const f=(v-z[u])/(z[t]-z[u])
                    const x=(1-f)*Math.floor(u/rows)+f*Math.floor(t/rows)
                    const y=(1-f)*(u%rows)+f*(t%rows)
                    pts.push(`${40+x*660/(cols-1)},${330-y*320/(rows-1)}`)
                }
                while(pts.length>1)shapes.push(`<path d="M${pts.shift()} L${pts.shift()}" stroke="${color(s/11)}" stroke-width="2"/>`)
            }
        }
    }
    return `<svg role="img" aria-label="${p.kind}" viewBox="0 0 760 370">${shapes.join('')}<text x="40" y="355">z [${label(a)}, ${label(b)}]</text></svg>`
}
function plane({kind,x,y,style=''}:Chart) {
    const bars=kind==='bar'||kind==='histogram'
    const origin=bars||kind==='area'||kind==='stem'
    const [left,right]=limits(x),[low,high]=limits(origin?[...y,0]:y)
    const pad=bars?(right===left ? .5:(right-left)/(2*(x.length-1))):0
    const sx=(v:number)=>80+670*scale(v,left-pad,right+pad)
    const sy=(v:number)=>330-300*scale(v,low,high)
    const coords=x.map((v,i)=>[sx(v),sy(y[i])])
    const grid=Array.from({length:5},(_,i)=>`
        <path stroke="currentColor" opacity=".16" d="M80 ${330-75*i}h670 M${80+i*167.5} 30v300"/>
        <text x="70" y="${334-75*i}" text-anchor="end">${label(low+(high-low)*i/4)}</text>
        <text x="${80+i*167.5}" y="352" text-anchor="middle">${label(left-pad+(right-left+2*pad)*i/4)}</text>`).join('')
    const palette:Record<string,string>={r:'#e34b56',b:'#318aec',g:'#26ad70',c:'#15b7c8',m:'#c855cd',y:'#d6af2d',k:'black',w:'white'}
    const ink=palette[style.match(/[rbgcmykw]/)?.[0]??'']??'var(--vscode-charts-blue,#3286de)'
    let data=''
    if (bars) {
        const w=670/x.length*(kind==='bar' ? .78:1)
        data=coords.map(([a,b],i)=>`<rect x="${a-w/2}" y="${Math.min(b,sy(0))}" width="${w}" height="${Math.abs(b-sy(0))}" fill="${ink}"><title>${y[i]}</title></rect>`).join('')
    } else if(kind==='scatter'||kind==='stem'||x.length===1){
        data=coords.map(([a,b],i)=>(kind==='stem'?`<path d="M${a} ${sy(0)} V${b}" stroke="${ink}"/>`:'')+
            `<circle cx="${a}" cy="${b}" r="4" fill="${ink}"><title>${x[i]}, ${y[i]}</title></circle>`).join('')
    } else {
        const line=coords.map(([a,b],i)=>i===0?`M${a} ${b}`:kind==='stairs'?`H${a}V${b}`:`L${a} ${b}`).join('')
        const dash=style.includes('--')?'9 5':style.includes(':')?'2 4':'none'
        if(kind==='area')data+=`<path d="${line}V${sy(0)}H${sx(x[0])}Z" fill="${ink}" opacity=".28"/>`
        data+=`<path d="${line}" stroke="${ink}" stroke-dasharray="${dash}" stroke-width="2" fill="none"/>`
    }
    return `<svg role="img" aria-label="${kind} · ${x.length} points" viewBox="0 0 810 380">${grid}${data}</svg>`
}

export function charts(plots:Chart[]) {
    const cols=plots.find(p=>p.layout)?.layout?.[1]??1
    const panels=plots.map(p=>{
        const slot=p.layout?.[2]
        const pos=slot ? `grid-row:${Math.ceil(slot/cols)};grid-column:${1+(slot-1)%cols}` : 'grid-column:1/-1'
        const raster=['heatmap','imagesc','contour'].includes(p.kind)
        const caption=p.z&&!raster?'':html([p.xlabel,p.ylabel].filter(Boolean).join(' · '))
        return `<section style="${pos};min-width:0"><h2>${html(p.title||p.kind)} <small> · ${p.x.length} points</small></h2>${raster?grid(p):p.z?interactive(p):plane(p)}<small>${caption}</small></section>`
    })
    return `<div style="display:grid;grid-template-columns:repeat(${cols},minmax(240px,1fr));gap:16px;overflow:auto">${panels.join('')}</div>`
}

interface Block {id:string;name:string;type:string;pos?:number[];ref?:string}
interface System {name:string;blocks:Block[];links:{from:string;to:string;physical:boolean}[]}
function systemGraph(s:System,index:number,systems:System[]) {
    const nodes=s.blocks.map((b,i)=>{
        const [x,y,x2,y2]=b.pos??[i%5*160,Math.floor(i/5)*100,i%5*160+100,Math.floor(i/5)*100+48]
        return {...b,x,y,w:Math.max(14,x2-x),h:Math.max(14,y2-y)}
    })
    const byId=new Map(nodes.map(b=>[b.id,b]))
    const minX=Math.min(...nodes.map(b=>b.x))-100,minY=Math.min(...nodes.map(b=>b.y))-50
    const width=Math.max(...nodes.map(b=>b.x+b.w))+100-minX,height=Math.max(...nodes.map(b=>b.y+b.h))+70-minY
    let missed=0
    const lines=s.links.map(l=>{
        const a=byId.get(l.from.split('#')[0]),b=byId.get(l.to.split('#')[0])
        if(!a||!b){missed++;return ''}
        const forward=a.x+a.w<=b.x
        const x1=forward?a.x+a.w:a.x,x2=forward?b.x:b.x+b.w
        const y1=a.y+a.h/2,y2=b.y+b.h/2
        return `<path d="M${x1} ${y1} H${(x1+x2)/2} V${y2} H${x2}" fill="none" stroke="currentColor" stroke-width="1.3" ${l.physical?'':`marker-end="url(#arr${index})"`}><title>${html(l.from)} → ${html(l.to)}</title></path>`
    }).join('')
    const blocks=nodes.map(b=>{
        const cx=b.x+b.w/2
        const target=systems.findIndex(t=>t.name===(b.ref||b.name))
        const symbol=({Gain:'×',Sum:'Σ',Integrator:'1/s',Inport:'IN',Outport:'OUT',Scope:'∿',Constant:'C',SubSystem:'⊞'} as Record<string,string>)[b.type]
        const text=typeof symbol==='string'?symbol:b.type.slice(0,Math.max(1,Math.floor(b.w/7)))
        return `<g ${target>=0&&target!==index?`data-target="${target}" role="button" tabindex="0" style="cursor:pointer"`:''}><title>${html(b.name+' · '+b.type+' · '+b.id)}</title>
        <rect x="${b.x}" y="${b.y}" rx="3" width="${b.w}" height="${b.h}" fill="var(--vscode-editor-background,#fff)" stroke="var(--vscode-charts-blue,#318aec)" stroke-width="1.6"/>
        <text x="${cx}" y="${b.y+b.h/2+3}" text-anchor="middle" font-size="10">${html(text)}</text>
        <text x="${cx}" y="${b.y+b.h+13}" text-anchor="middle" font-size="10">${html(b.name.slice(0,32))}</text></g>`
    }).join('')
    return `<section class="interactive system" ${index?'hidden':''}><p>${nodes.length} blocs · ${s.links.length-missed} connexions${missed?' · '+missed+' non résolues':''}</p>
    ${toolbar(false)}
    <svg tabindex="0" aria-label="Schéma ${html(s.name)}" viewBox="${minX} ${minY} ${width} ${height}"><defs><marker id="arr${index}" markerWidth="6" markerHeight="6" refX="6" refY="3" orient="auto"><path d="M0 0L6 3L0 6Z" fill="currentColor"/></marker></defs>
    <g class="diagram">${lines}${blocks}</g></svg></section>`
}
export function diagrams(systems:System[]) {
    return `<p>Lecture seule · Liaisons simplifiées · Aucune simulation</p><label>Système <select id="systems">${systems.map((s,i)=>`<option value="${i}">${html(s.name)}</option>`).join('')}</select></label>`+systems.map((s,i)=>systemGraph(s,i,systems)).join('')
}
