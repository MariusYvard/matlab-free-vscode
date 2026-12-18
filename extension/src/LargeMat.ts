import {promises as fs} from 'node:fs'
import type {FileHandle} from 'node:fs/promises'

// File offsets are absolute. No matrix-sized allocations, decompression or execution.
export interface LargeEntry {
    name:string,shape:number[],kind:string,complex:boolean,preview?:string
}
export interface LargeIndex {
    entries:LargeEntry[],compressed:number,other:number,partial:boolean,readBytes:number
}
const kinds=['unknown','cell','struct','object','char','sparse','double','single',
    'int8','uint8','int16','uint16','int32','uint32','int64','uint64']
const widths=[0,1,1,2,2,4,4,4,0,8,0,0,8,8]
const invalid=()=>new Error('MAT v5 · structure invalide ou fichier tronqué / invalid structure or truncated file')
export async function inspectLargeMat(path:string,stopped=()=>false):Promise<LargeIndex>{
    const handle=await fs.open(path,'r')
    try{return await index(handle,stopped)}
    finally{await handle.close()}
}
async function index(file:FileHandle,stopped:()=>boolean){
    const before=await file.stat()
    const size=before.size
    if(!before.isFile()||!Number.isSafeInteger(size))throw invalid()
    const report:LargeIndex={entries:[],compressed:0,other:0,partial:false,readBytes:0}
    const read=async(at:number,len:number,limit=size)=>{
        if(stopped())throw Error('Cancelled')
        if(len<0||len>8192||at<0||at+len>limit||limit>size)throw invalid()
        const data=Buffer.alloc(len)
        if((await file.read(data,0,len,at)).bytesRead!==len)throw invalid()
        report.readBytes+=len
        return data
    }
    const header=await read(0,128)
    const marker=header.toString('latin1',126)
    const le=marker==='IM'
    if((!le&&marker!=='MI')||header.readUInt16LE(124)!==(le?256:1))
        throw Error('Aperçu volumineux réservé à MAT niveau 5. Large file preview requires MAT Level 5. HDF5 v7.3 is not supported.')
    const u32=(buf:Buffer,i:number)=>le?buf.readUInt32LE(i):buf.readUInt32BE(i)
    async function tag(at:number,limit:number){
        const buf=await read(at,8,limit)
        const word=u32(buf,0),small=word>>>16
        const kind=word&65535, len=small||u32(buf,4)
        const start=at+(small?4:8),end=start+len
        const next=small?at+8:end+(kind===15?0:(8-len%8)%8)
        if(!kind||small>4||end>limit||next>limit)throw invalid()
        return {kind,len,start,end,next}
    }
    function number(data:Buffer,type:number,offset:number){
        const view=new DataView(data.buffer,data.byteOffset,data.byteLength)
        switch(type){
            case 1:return view.getInt8(offset)
            case 2:return view.getUint8(offset)
            case 3:return view.getInt16(offset,le)
            case 4:return view.getUint16(offset,le)
            case 5:return view.getInt32(offset,le)
            case 6:return view.getUint32(offset,le)
            case 7:return view.getFloat32(offset,le)
            case 9:return view.getFloat64(offset,le)
            case 12:return view.getBigInt64(offset,le)
            case 13:return view.getBigUint64(offset,le)
            default:throw invalid()
        }
    }
    let pos=128
    for(let i=0;pos<size;i++){
        if(i>=1024||report.readBytes>2*1024*1024){report.partial=true;break}
        const top=await tag(pos,size)
        pos=top.next
        if(top.kind===15){report.compressed++;continue}
        if(top.kind!==14||!top.len){report.other++;continue}
        const flags=await tag(top.start,top.end)
        if(flags.kind!==6||flags.len!==8)throw invalid()
        const bits=u32(await read(flags.start,8),0),cls=bits&255
        const dims=await tag(flags.next,top.end)
        if(dims.kind!==5||dims.len<8||dims.len%4||dims.len>128)throw invalid()
        const data=await read(dims.start,dims.len)
        const shape=Array.from({length:dims.len/4},(_,j)=>u32(data,4*j))
        if(shape.some(d=>d>0x7fffffff))throw invalid()
        const id=await tag(dims.next,top.end)
        if(id.len>1024||![1,2,16].includes(id.kind))throw invalid()
        const name=(await read(id.start,id.len)).toString('utf8')
        const complex=!!(bits&0x800)
        const item:LargeEntry={name,shape,kind:bits&0x200?'logical':kinds[cls]??'unknown',complex}
        report.entries.push(item)
        if(cls<6||cls>15||shape.length!==2||shape.includes(0)||report.entries.length>128)continue
        const [rows,cols]=shape
        const height=Math.min(rows,8),width=Math.min(cols,6)
        async function plane(offset:number){
            const field=await tag(offset,top.end)
            const stride=widths[field.kind]
            if(!stride||field.len!==rows*cols*stride)throw invalid()
            const values:string[][]=[]
            for(let col=0;col<width;col++){
                const slice=await read(field.start+rows*col*stride,height*stride,field.end)
                values.push(Array.from({length:height},(_,j)=>String(number(slice,field.kind,j*stride))))
            }
            return {values,next:field.next}
        }
        const real=await plane(id.next)
        const imag=complex?await plane(real.next):undefined
        item.preview=Array.from({length:height},(_,row)=>real.values.map((col,j)=>{
            const im=imag?.values[j][row]
            return col[row]+(im===undefined?'':(im.startsWith('-')?'':'+')+im+'i')
        }).join('\t')).join('\n')
    }
    const after=await file.stat()
    if(size!==after.size||before.mtimeMs!==after.mtimeMs)throw Error('MAT · fichier modifié / file changed')
    return report
}
