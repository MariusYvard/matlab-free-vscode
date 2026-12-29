// The diagram describes connectivity, not which blocks currently execute.
// A physical edge carries no causal direction, even when stored as from/to.
export type RouteMode='up'|'down'|'physical'
export type Connection={from:number;to:number;physical?:boolean}
export function tracePath(edges:Connection[],start:number,mode:RouteMode,limit=Infinity){
    const graph=new Map<number,{next:number;edge:number}[]>()
    function add(from:number,next:number,edge:number){
        let list=graph.get(from)
        if(!list)graph.set(from,list=[])
        list.push({next,edge})
    }
    edges.forEach(({from,to,physical},i)=>{
        if(physical){
            if(mode==='physical'){add(from,to,i);add(to,from,i)}
        }else if(mode==='down')add(from,to,i)
        else if(mode==='up')add(to,from,i)
    })
    const queue=[start],distance=new Map([[start,0]]),links=new Set<number>()
    for(let i=0;i<queue.length;i++){
        const at=queue[i],level=distance.get(at)!
        if(level>=limit)continue
        for(const {next,edge} of graph.get(at)??[]){
            links.add(edge)
            if(distance.has(next))continue
            distance.set(next,level+1)
            queue.push(next)
        }
    }
    return {distance,links}
}

export function paintPath(nodes:Element[],paths:Element[],start:number,edges:Connection[],mode:RouteMode|null,limit?:number){
    const route=mode?tracePath(edges,start,mode,limit):undefined
    nodes.forEach((node,i)=>{
        if(route)node.setAttribute('data-trace',i===start?'start':route.distance.has(i)?'on':'off')
        else node.removeAttribute('data-trace')
    })
    paths.forEach((path,i)=>{
        if(route)path.setAttribute('data-trace',route.links.has(i)?'on':'off')
        else path.removeAttribute('data-trace')
    })
    return route
}

export function signalExplorer(host:HTMLElement,diagram:SVGGElement){
    const drawer=host.querySelector<HTMLDetailsElement>('.trace-panel')
    if(!drawer)return
    const search=drawer.querySelector('input')!
    const [block,direction,depth]=Array.from(drawer.querySelectorAll('select'))
    const report=drawer.querySelector('[role=status]')!
    const nodes=Array.from(diagram.querySelectorAll<SVGGElement>('[data-node]'))
    const paths=Array.from(diagram.querySelectorAll<SVGPathElement>('[data-from]'))
    const ids=new Map(nodes.map((n,i)=>[n.dataset.node!,i]))
    const edges=paths.map(p=>({from:ids.get(p.dataset.from!)!,to:ids.get(p.dataset.to!)!,physical:p.hasAttribute('data-physical')}))
    if(edges.some(e=>e.physical))direction.add(new Option('Réseau physique','physical'))
    const labels=nodes.map(n=>n.dataset.component+' · '+n.dataset.node)
    const targets=drawer.querySelector<HTMLSelectElement>('.trace-jump')!
    let start=0
    function update(){
        const mode=direction.value as RouteMode
        const reach=paintPath(nodes,paths,start,edges,drawer!.open&&start>=0?mode:null,Number(depth.value)||Infinity)
        targets.replaceChildren(new Option('Atteindre un bloc…',''))
        targets.disabled=!reach||reach.distance.size<=1
        if(!reach){report.textContent='Aucun bloc trouvé';return}
        for(const [i,n] of reach.distance)if(i!==start)targets.add(new Option(n+' · '+labels[i],String(i)))
        report.textContent=(reach.distance.size-1)+' autres blocs · '+reach.links.size+' liaisons · niveau courant'
    }
    function filter(){
        const key=search.value.trim().toLowerCase()
        const options:HTMLOptionElement[]=[]
        labels.forEach((label,i)=>{
            if(label.toLowerCase().includes(key))options.push(new Option(label,String(i)))
        })
        block.replaceChildren(...options)
        if(options.some(o=>o.value===String(start)))block.value=String(start)
        start=block.value===''?-1:Number(block.value)
        update()
    }
    function pick(i:number){
        start=i;search.value='';filter()
        nodes[i].focus({preventScroll:true})
    }
    drawer.ontoggle=()=>{
        if(drawer.open)filter()
        else update()
    }
    search.oninput=filter
    block.onchange=()=>{start=Number(block.value);update()}
    depth.onchange=direction.onchange=update
    targets.onchange=()=>{if(targets.value!=='')pick(Number(targets.value))}
    diagram.addEventListener('keydown',e=>{
        if(e.key!==' '||e.repeat)return
        const node=(e.target as Element).closest<SVGGElement>('[data-node]')
        if(!node)return
        e.preventDefault();drawer.open=true;pick(ids.get(node.dataset.node!)!)
    })
    diagram.addEventListener('click',e=>{
        if(!drawer.open)return
        const node=(e.target as Element).closest<SVGGElement>('[data-node]')
        if(node&&!node.hasAttribute('data-target'))pick(ids.get(node.dataset.node!)!)
    })
}
