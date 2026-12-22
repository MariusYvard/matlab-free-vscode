// Only the label row contains text. Keep names and units in a quoted cell,
// including when a model name would otherwise start a spreadsheet formula.
export function measurements(name:string,labels:string[],rows:Iterable<readonly number[]>){
    const header=labels.map(label=>{
        const text=label.replace(/[\u0000-\u001f]/g,' ').replace(/"/g,'""')
        return '"'+(/^[\s]*[=+@-]/.test(text)?"'":'')+text+'"'
    })
    const lines=[header.join(',')]
    for(const row of rows)lines.push(row.join(','))
    const content=lines.join('\r\n')+'\r\n'
    if(location.protocol==='file:'||location.protocol==='about:'){
        const link=document.createElement('a')
        link.href=URL.createObjectURL(new Blob(['\ufeff',content],{type:'text/csv;charset=utf-8'}))
        link.download=name+'.csv'
        link.click()
        setTimeout(()=>URL.revokeObjectURL(link.href),30000)
    }else{
        document.dispatchEvent(new CustomEvent('measurement-csv',{detail:{type:'measurements',content}}))
    }
}
export function attachExport(api:{postMessage(message:Record<string,unknown>):void}){
    document.addEventListener('measurement-csv',event=>api.postMessage((event as CustomEvent).detail))
}
