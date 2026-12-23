// CSV text is produced lazily. Only the local browser preview needs a Blob.
export function* chunks(labels:string[],rows:Iterable<readonly number[]>){
    const header=labels.map(label=>{
        const text=label.replace(/[\u0000-\u001f]/g,' ').replace(/"/g,'""')
        return '"'+(/^[\s]*[=+@-]/.test(text)?"'":'')+text+'"'
    })
    let part=header.join(',')+'\r\n'
    for(const row of rows){
        part+=row.join(',')+'\r\n'
        if(part.length>=65536){yield part;part=''}
    }
    if(part)yield part
}

let serial=0
let pending:{id:number,stream:Generator<string>}|undefined
let send:((value:Record<string,unknown>)=>void)|undefined
export function measurements(name:string,labels:string[],rows:Iterable<readonly number[]>){
    const stream=chunks(labels,rows)
    if(location.protocol==='file:'||location.protocol==='about:'){
        const link=document.createElement('a')
        link.href=URL.createObjectURL(new Blob(['\ufeff',...stream],{type:'text/csv;charset=utf-8'}))
        link.download=name+'.csv'
        link.click()
        setTimeout(()=>URL.revokeObjectURL(link.href),30000)
    }else if(!pending&&send){
        pending={id:++serial,stream}
        send({type:'measurements',id:serial,action:'begin'})
    }
}
export function attachExport(api:{postMessage(message:Record<string,unknown>):void}){
    if(send)return
    send=message=>api.postMessage(message)
    window.addEventListener('message',({data})=>{
        if(!pending||data?.type!=='csv-request'||data.id!==pending.id)return
        if(data.done){pending=undefined;return}
        const {id,stream}=pending
        const part=stream.next()
        send!({type:'measurements',id,action:part.done?'end':'chunk',content:part.value})
    })
}
