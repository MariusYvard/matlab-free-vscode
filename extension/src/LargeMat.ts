import {promises as fs} from 'node:fs'
import type {FileHandle} from 'node:fs/promises'

import {createInflate} from 'node:zlib'
import {inspectHdf} from './LargeHdf'
import type {MatSelection} from './MatSelection'
import type {SparseColumns} from './HdfSparse'

// The decompressor reads at most 64 KiB of input per element. Stop at a
// bounded prefix even for a very high compression ratio. A prefix never
// implies verification of the full payload or the trailing checksum.
async function prefix(data:Buffer,complete:boolean,stopped:()=>boolean){
    const stream=createInflate({chunkSize:8192})
    const chunks:Buffer[]=[]
    let length=0
    const chunksOfInput=async function*(){
        for(let i=0;i<data.length;i+=1024)yield data.subarray(i,i+1024)
    }
    const {Readable}=await import('node:stream')
    const source=Readable.from(chunksOfInput())
    source.pipe(stream)
    try{
        for await(const part of stream){
            if(stopped())throw Error('Cancelled')
            const chunk=part as Buffer
            chunks.push(chunk)
            length+=chunk.length
            if(length>=131072)return {bytes:Buffer.concat(chunks,131072),partial:true}
        }
        if(!complete)throw invalid()
        return {bytes:Buffer.concat(chunks),partial:false}
    }finally{source.destroy();stream.destroy()}
}
export interface LargeEntry {
    name:string,shape:number[],kind:string,complex:boolean,preview?:string,csc?:SparseColumns
}
export interface LargeIndex {
    format?:'HDF5',inflated?:number,entries:LargeEntry[],compressed:number,other:number,partial:boolean,readBytes:number,source?:string
}
const kinds=['unknown','cell','struct','object','char','sparse','double','single',
    'int8','uint8','int16','uint16','int32','uint32','int64','uint64']
const widths=[0,1,1,2,2,4,4,4,0,8,0,0,8,8]
const invalid=()=>new Error('MAT v5 · structure invalide ou fichier tronqué / invalid structure or truncated file')
export type MatPage={name:string,row:number,col:number,selection?:MatSelection,sparse?:boolean}
export async function readSparse(path:string,source:string,entry:LargeEntry,stopped:()=>boolean){
    if(!entry.kind.startsWith('sparse '))throw Error('MAT_FORMAT')
    const result=await inspectLargeMat(path,stopped,{name:entry.name,row:0,col:0,sparse:true})
    const item=result.entries[0]
    if(result.source!==source||result.entries.length!==1||!item?.csc||item.kind!==entry.kind||
        item.complex!==entry.complex||item.shape.join()!==entry.shape.join())throw Error('MAT_CHANGED')
    if(stopped())throw Error('Cancelled')
    return {...item,csc:item.csc}
}
export async function inspectLargeMat(path:string,stopped=()=>false,page?:MatPage):Promise<LargeIndex>{
    if(page&&(!/^[A-Za-z]\w{0,62}$/.test(page.name)||!Number.isSafeInteger(page.row)||page.row<0||
        !Number.isSafeInteger(page.col)||page.col<0))throw Error('MAT · page invalide / invalid page')
    const handle=await fs.open(path,'r')
    try{return await index(handle,stopped,page)}
    finally{await handle.close()}
}
async function index(file:FileHandle,stopped:()=>boolean,page?:MatPage){
    const before=await file.stat()
    const size=before.size
    if(!before.isFile()||!Number.isSafeInteger(size))throw invalid()
    const report:LargeIndex={entries:[],compressed:0,other:0,partial:false,readBytes:0}
    report.source=[before.dev,before.ino,before.size,before.mtimeMs,before.ctimeMs].join('/')
    const readFile=async(at:number,len:number,limit=size)=>{
        if(stopped())throw Error('Cancelled')
        if(len<0||len>65536||!Number.isSafeInteger(at)||!Number.isSafeInteger(len)||report.readBytes+len>2*1024*1024||at<0||at+len>limit||limit>size)throw invalid()
        const data=Buffer.alloc(len)
        if((await file.read(data,0,len,at)).bytesRead!==len)throw invalid()
        report.readBytes+=len
        return data
    }
    const header=await readFile(0,128)
    const finish=async()=>{
        const after=await file.stat()
        if(size!==after.size||before.mtimeMs!==after.mtimeMs||before.ctimeMs!==after.ctimeMs)throw Error('MAT_CHANGED')
        return report
    }
    if(header.toString('latin1',0,19)==='MATLAB 7.3 MAT-file'){
        const index=await inspectHdf(readFile,size,page)
        Object.assign(report,index,{format:'HDF5'})
        return finish()
    }
    let packed:Buffer|undefined
    const read=async(at:number,len:number,limit=size)=>{
        if(!packed)return readFile(at,len,limit)
        if(at<0||len<0||at+len>Math.min(limit,packed.length))throw invalid()
        return packed.subarray(at,at+len)
    }
    const marker=header.toString('latin1',126)
    const le=marker==='IM'
    if((!le&&marker!=='MI')||header.readUInt16LE(124)!==(le?256:1))
        throw Error('MAT v5 ou v7.3 attendu / expected MAT Level 5 or MATLAB 7.3')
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
    let pos=128,attempts=0
    for(let i=0;pos<size;i++){
        if(i>=1024||report.readBytes>2*1024*1024-8192){report.partial=true;break}
        packed=undefined
        let top=await tag(pos,size)
        pos=top.next
        let truncated=false
        if(top.kind===15){
            if(++attempts>16||report.readBytes+65536>2*1024*1024){report.compressed++;report.partial=true;continue}
            try{
                const data=await readFile(top.start,Math.min(top.len,65536),top.end)
                const unpacked=await prefix(data,top.len===data.length,stopped)
                packed=unpacked.bytes
                truncated=unpacked.partial
                top=await tag(0,truncated?0x100000008:packed.length)
                if(top.kind!==14||top.start!==8||top.end<56)throw invalid()
                report.inflated=(report.inflated??0)+1
                if(truncated)report.partial=true
            }catch(e){
                if(stopped()||(e instanceof Error&&e.message==='Cancelled'))throw Error('Cancelled')
                report.compressed++;report.partial=true;continue
            }
        }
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
        if(page&&page.name!==name)continue
        const complex=!!(bits&0x800)
        const item:LargeEntry={name,shape,kind:bits&0x200?'logical':kinds[cls]??'unknown',complex}
        report.entries.push(item)
        if(cls<6||cls>15||shape.length!==2||shape.includes(0)||report.entries.length>128)continue
        const [rows,cols]=shape
        const row0=page?.row??0,col0=page?.col??0
        if(row0>=rows||col0>=cols)throw Error('MAT · hors limites / out of bounds')
        const selection=page?.selection
        const height=selection?.rows??Math.min(rows-row0,8),width=selection?.cols??Math.min(cols-col0,6)
        if(height>rows-row0||width>cols-col0)throw invalid()
        if(selection&&truncated)throw Error('MAT_PREFIX')
        async function plane(offset:number,imaginary=false){
            const field=await tag(offset,top.end)
            const stride=widths[field.kind]
            if(!stride||field.len!==rows*cols*stride)throw invalid()
            const values:string[][]=[]
            for(let col=0;col<width;col++){
                const slice=await read(field.start+(rows*(col0+col)+row0)*stride,height*stride,field.end)
                if(selection){
                    for(let j=0;j<height;j++)selection.put(number(slice,field.kind,j*stride),imaginary)
                }else values.push(Array.from({length:height},(_,j)=>String(number(slice,field.kind,j*stride))))
            }
            return {values,next:field.next}
        }
        if(truncated && packed){
            const field=await tag(id.next,top.end)
            const stride=widths[field.kind]
            if(!stride||field.len!==rows*cols*stride)throw invalid()
            // Keep the shape but never invent missing columns or an imaginary plane.
            if(complex||field.start+((col0+width-1)*rows+row0+height)*stride>packed.length)continue
        }
        const real=await plane(id.next)
        const imag=complex?await plane(real.next,true):undefined
        if(selection)continue
        item.preview=Array.from({length:height},(_,row)=>real.values.map((col,j)=>{
            const im=imag?.values[j][row]
            return col[row]+(im===undefined?'':(im.startsWith('-')?'':'+')+im+'i')
        }).join('\t')).join('\n')
    }
    return finish()
}
