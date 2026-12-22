import {inflateSync} from 'node:zlib'
import type {LargeEntry,MatPage} from './LargeMat'

// HDF5 format specification (HDF Group), versions 0/1 superblocks and
// v1 group symbol tables. Only the provided local file can ever be read.
type Read=(at:number,len:number)=>Promise<Buffer>
const invalid=()=>Error('MAT v7.3 · structure HDF5 invalide ou tronquée / invalid or truncated HDF5')
function offset(buf:Buffer,i:number){
    if(i+8>buf.length)throw invalid()
    const n=Number(buf.readBigUInt64LE(i))
    if(!Number.isSafeInteger(n))throw invalid()
    return n
}
const unset=(buf:Buffer,i:number)=>buf.readBigUInt64LE(i)===0xffffffffffffffffn
const magic=(buf:Buffer,id:string)=>buf.toString('latin1',0,4)===id

// Limit the accepted storage types to unpadded IEEE floats and full-width
// integers. A name alone is not enough to distinguish character or cell data.
function scalar(type:Buffer,kind:string){
    if(type.length<12)return
    const width=type.readUInt32LE(4),flags=type[1]
    if(type.readUInt16LE(8)!==0||type.readUInt16LE(10)!==width*8)return
    const le=!(flags&1)
    if(type[0]===0x11){
        if(type.length<20||(flags&0xfe)!==0x20)return
        const format=type.subarray(12,20).toString('hex')
        if(kind==='double'&&width===8&&type[2]===63&&format==='340b0034ff030000')
            return {width,get:(d:DataView,i:number)=>d.getFloat64(i,le)}
        if(kind==='single'&&width===4&&type[2]===31&&format==='170800177f000000')
            return {width,get:(d:DataView,i:number)=>d.getFloat32(i,le)}
        return
    }
    if(type[0]!==0x10||(flags&~9)!==0)return
    const signed=!!(flags&8)
    if(kind!==(signed?'int':'uint')+width*8&&!(kind==='logical'&&width===1&&!signed))return
    switch(width){
        case 1:return {width,get:(d:DataView,i:number)=>signed?d.getInt8(i):d.getUint8(i)}
        case 2:return {width,get:(d:DataView,i:number)=>signed?d.getInt16(i,le):d.getUint16(i,le)}
        case 4:return {width,get:(d:DataView,i:number)=>signed?d.getInt32(i,le):d.getUint32(i,le)}
        case 8:return {width,get:(d:DataView,i:number)=>signed?d.getBigInt64(i,le):d.getBigUint64(i,le)}
    }
}

// Compound datatype v1: two packed IEEE fields, independent byte order.
// Each member has an eight-byte padded name, an offset, 28 bytes of
// dimensional metadata (scalar here), then a 20-byte float descriptor.
function numericType(type:Buffer,kind:string){
    if(type[0]!==0x16){
        const plain=scalar(type,kind)
        return plain&&{...plain,imag:undefined}
    }
    if(type.length!==128||type.readUInt32LE(0)!==0x216||!['single','double'].includes(kind))return
    const width=type.readUInt32LE(4)
    const member=(at:number,name:string,position:number)=>{
        if(type.toString('latin1',at,at+8)!==name+'\0\0\0\0'||type.readUInt32LE(at+8)!==position||
            !type.subarray(at+12,at+40).every(x=>x===0))return
        const field=scalar(type.subarray(at+40,at+60),kind)
        if(!field||field.width*2!==width)return
        return field.get
    }
    const real=member(8,'real',0),im=member(68,'imag',width/2)
    if(!real||!im)return
    return {width,get:real,imag:(d:DataView,i:number)=>Number(im(d,i+width/2))}
}

// One bounded v1 continuation within the same file. Reject chains, shared
// messages and external storage rather than silently ignoring them.
async function messages(buf:Buffer,count:number,read:Read,address:number){
    const fields=new Map<number,Buffer>()
    let at=0,kind=''
    let tail:Buffer|undefined,continued=false
    for(let i=0;i<count;i++){
        if(at===buf.length&&tail){buf=tail;tail=undefined;at=0}
        if(at+8>buf.length)throw invalid()
        const id=buf.readUInt16LE(at),len=buf.readUInt16LE(at+2)
        if(len%8||at+8+len>buf.length)throw invalid()
        if((buf[at+4]&2)||id===7)return
        const body=buf.subarray(at+8,at+8+len)
        at+=8+len
        if(id===16){
            if(continued||len!==16)return
            const start=offset(body,0),length=offset(body,8)
            if(!length||length%8||length>65536)return
            if(start<address+16+buf.length&&start+length>address)throw invalid()
            tail=await read(start,length)
            continued=true
        }else if(id===12){
            if(len<8||body[0]!==1||body[1]!==0)return
            const n=body.readUInt16LE(2)
            if(!n||8+n>len||body[7+n]!==0)throw invalid()
            const key=body.toString('latin1',8,7+n)
            if(key==='MATLAB_empty')return
            if(key!=='MATLAB_class')continue
            const t=8+Math.ceil(n/8)*8
            if(kind||body.readUInt16LE(4)!==8||body.readUInt16LE(6)!==8||
                t+16>len||(body[t]&15)!==3||body[t+9]!==0)return
            const width=body.readUInt32LE(t+4)
            if(!width||width>32||t+16+width>len)return
            kind=body.toString('latin1',t+16,t+16+width).replace(/\0+$/,'')
        }else if([1,3,8,11].includes(id)){
            if(fields.has(id))throw invalid()
            fields.set(id,body)
        }
    }
    if(tail||at!==buf.length)return
    const space=fields.get(1),type=fields.get(3),layout=fields.get(8)
    if(!kind||!space||!type||!layout||space.length<24||space[0]!==1||space[1]!==2||
        layout[0]!==3||layout.length<(layout[1]===0?4:24))return
    // MATLAB cell arrays store object references, not numeric addresses to
    // be exposed as values. Only HDF5 v1 object references (not regions).
    const format=kind==='cell'
        ?type.length===8&&type.readUInt32LE(0)===0x17&&type.readUInt32LE(4)===8
            ?{width:8,imag:undefined,get:(d:DataView,i:number)=>d.getBigUint64(i,true)}:undefined
        :kind==='char'&&type[0]===0x10?numericType(type,'uint16'):numericType(type,kind)
    if(!format)return
    // MATLAB stores the column count before the row count in HDF5.
    const rows=offset(space,16),cols=offset(space,8)
    if(!rows||!cols||!Number.isSafeInteger(rows*cols*format.width))return
    return {rows,cols,kind,layout,filter:fields.get(11),...format}
}

// V1 raw-data B-tree: keys contain the HDF column, row and byte offsets.
// Descend to the greatest key <= the requested origin, require an exact
// leaf match and never substitute a neighbouring chunk for missing data.
async function readChunk(read:Read,tree:number,col:number,row:number,bytes:number,filter?:Buffer){
    if(filter&&(filter.length<16||filter[0]!==1||filter[1]!==1||filter.readUInt16LE(8)!==1))return
    const seen=new Set<number>()
    for(let level=0;level<9;level++){
        if(seen.has(tree))throw invalid()
        seen.add(tree)
        const head=await read(tree,24)
        if(!magic(head,'TREE')||head[4]!==1)throw invalid()
        const n=head.readUInt16LE(6)
        if(!n||n>1024)return
        const b=await read(tree+24,n*40)
        let at=-1,previousCol=-1,previousRow=-1,exact=false
        for(let i=0;i<n*40;i+=40){
            const x=offset(b,i+8),y=offset(b,i+16)
            if(x<previousCol||(x===previousCol&&y<=previousRow)||offset(b,i+24)!==0)throw invalid()
            previousCol=x
            previousRow=y
            if(x<col||x===col&&y<=row){at=i;exact=x===col&&y===row}
        }
        if(at<0)return
        tree=offset(b,at+32)
        if(head[5])continue
        if(!exact)return
        const size=b.readUInt32LE(at),mask=b.readUInt32LE(at+4)
        if(!size||size>1024*1024||mask>1||(!filter&&mask))return
        // Never request a large extent in one operation. Preserve cancellation
        // checks and the aggregate read budget in the caller.
        let data:Buffer
        if(size<=65536)data=await read(tree,size)
        else{
            data=Buffer.allocUnsafe(size)
            for(let i=0;i<size;i+=65536){
                const part=await read(tree+i,Math.min(65536,size-i))
                part.copy(data,i)
            }
        }
        let out:Buffer
        try{out=filter&&!mask?inflateSync(data,{maxOutputLength:bytes}):data}
        catch{throw invalid()}
        if(out.length!==bytes)throw invalid()
        return out
    }
}

export async function inspectHdf(read:Read,size:number,page?:MatPage):Promise<{entries:LargeEntry[],other:number,partial:boolean}>{
    const base=512
    if(!Number.isSafeInteger(size)||size<base+100)throw invalid()
    const sb=await read(base,100)
    if(sb.toString('hex',0,8)!=='894844460d0a1a0a')throw invalid()
    if(sb[8]>1||sb[13]!==8||sb[14]!==8)
        throw Error('MAT v7.3 · superbloc HDF5 non pris en charge / unsupported HDF5 superblock')
    const p=sb[8]===0?24:28
    const end=offset(sb,p+16)-base
    if(offset(sb,p)!==base||end<100||end>size-base||!unset(sb,p+24))throw invalid()
    if(sb.readUInt32LE(p+48)!==1)
        throw Error('MAT v7.3 · groupe racine non pris en charge / unsupported root group')
    const entries:LargeEntry[]=[]
    let other=0,partial=false,spent=0,chunkBudget=2*1024*1024
    const limit=Symbol()
    function check(at:number,len:number){
        if(!Number.isSafeInteger(at)||at<0||len<1||len>end-at)throw invalid()
    }
    const load:Read=async(at,len)=>{
        check(at,len)
        if(len>65536||(spent+=len)>2*1024*1024-1024)throw limit
        const bytes=await read(base+at,len)
        if(bytes.length!==len)throw invalid()
        return bytes
    }
    const heap=await load(offset(sb,p+64),32)
    if(!magic(heap,'HEAP')||heap[4]!==0)throw invalid()
    const names=offset(heap,24),length=offset(heap,8)
    check(names,length)
    async function metadata(address:number){
        const header=await load(address,16)
        const length=header.readUInt32LE(8)
        if(header[0]!==1||!length||length>65536)return
        return messages(await load(address+16,length),header.readUInt16LE(2),load,address)
    }
    // Cache only compact labels, never payloads. Keep the active path
    // distinct from the cache so that siblings may share a reference.
    const labels=new Map<number,{label:string,cell:boolean}>()
    const active=new Set<number>()
    let remaining=64
    async function describe(ref:string):Promise<string>{
        if(ref==='0')return '∅'
        const address=Number(ref)
        check(address,16)
        let known=labels.get(address)
        if(!known){
            if(labels.size>=128){partial=true;return '…'}
            const child=await metadata(address)
            if(!child)partial=true
            const label=child?child.kind+(child.imag?' complex':'')+' ['+child.rows+'×'+child.cols+']':'?'
            known={label,cell:child?.kind==='cell'}
            labels.set(address,known)
        }
        const {label}=known
        if(!known.cell)return label
        if(active.has(address)){partial=true;return label}
        if(active.size>=3||remaining--<=0){partial=true;return label+' …'}
        const child=await dataset('',address,true)
        if(!child?.preview){partial=true;return label+' …'}
        const rows=child.preview.split('\n'),cols=rows[0].split('\t')
        const clipped=rows.length<child.shape[0]||cols.length<child.shape[1]
        if(clipped)partial=true
        return label+' {'+rows.join('; ').replace(/\t/g,', ')+(clipped?' …':'')+'}'
    }
    async function dataset(name:string,address:number,nested=false):Promise<LargeEntry|undefined>{
        const m=await metadata(address)
        if(!m)return
        const {layout,rows,cols,width,kind,filter,get,imag}=m
        if(nested&&kind!=='cell')throw invalid()
        const item:LargeEntry={name,shape:[rows,cols],kind,complex:!!imag}
        const columns:string[][]=[]
        const row0=nested?0:page?.row??0,col0=nested?0:page?.col??0
        if(!Number.isSafeInteger(row0)||!Number.isSafeInteger(col0)||row0<0||col0<0||row0>=rows||col0>=cols)
            throw Error('MAT · hors limites / out of bounds')
        const selection=page?.selection
        if(selection&&(kind==='cell'||kind==='char'))throw Error('MAT · aperçu uniquement / preview only')
        function consume(data:DataView,pos:number,column:string[]){
            const value=get(data,pos)
            if(imag){
                const im=imag(data,pos)
                if(selection)selection.putPair(Number(value),im)
                else column.push(String(value)+(im<0?'':'+')+im+'i')
            }else if(kind==='char'){
                const unit=Number(value)
                // Escape control characters, separators and surrogate halves
                // so a code unit always occupies one grid position.
                column.push(unit<33||unit===127||unit>=0xd800&&unit<=0xdfff||unit===0x2028||unit===0x2029
                    ?'U+'+unit.toString(16).toUpperCase().padStart(4,'0'):String.fromCharCode(unit))
            }else if(selection)selection.put(value)
            else column.push(String(value))
        }
        let height=selection?.rows??Math.min(nested?2:8,rows-row0),count=selection?.cols??Math.min(nested?2:6,cols-col0)
        if(height>rows-row0||count>cols-col0)throw invalid()
        let chunk:Buffer|undefined,at=0
        if(layout[1]===0&&!filter){
            // Compact datasets store the payload directly in the layout message.
            const bytes=layout.readUInt16LE(2)
            if(bytes!==rows*cols*width||layout.length!==Math.ceil((4+bytes)/8)*8)throw invalid()
            chunk=layout.subarray(4,4+bytes)
        }else if(layout[1]===1&&!filter){
            if(unset(layout,2))return item
            at=offset(layout,2)
            const bytes=offset(layout,10)
            if(bytes!==rows*cols*width)throw invalid()
            check(at,bytes)
        }else if(layout[1]===2&&layout[2]===3){
            if(unset(layout,3))return item
            const c=layout.readUInt32LE(11),r=layout.readUInt32LE(15)
            if(!c||!r||layout.readUInt32LE(19)!==width)throw invalid()
            const bytes=c*r*width
            if(bytes>1024*1024)return item
            // Preserve the one-chunk cost of discovery. Explicit requests
            // can span chunks if the complete rectangle fits the budget.
            const needed=Math.ceil((row0%r+height)/r)*Math.ceil((col0%c+count)/c)
            if(selection&&(needed>256||needed*bytes>chunkBudget))throw Error('MAT_LIMIT')
            if(!page||needed*bytes>chunkBudget){
                height=Math.min(height,r-row0%r)
                count=Math.min(count,c-col0%c)
            }
            const blocks=new Map<string,DataView>()
            for(let j=col0;j<col0+count;j++){
                const column:string[]=[]
                const x=j-j%c
                for(let i=row0;i<row0+height;i++){
                    const y=i-i%r,key=x+','+y
                    let block=blocks.get(key)
                    if(!block){
                        if(bytes>chunkBudget)return item
                        chunkBudget-=bytes
                        const raw=await readChunk(load,offset(layout,3),x,y,bytes,filter)
                        if(!raw)return item
                        block=new DataView(raw.buffer,raw.byteOffset,raw.byteLength)
                        blocks.set(key,block)
                    }
                    consume(block,((j-x)*r+i-y)*width,column)
                }
                columns.push(column)
            }
        }else return item
        if(!columns.length)for(let j=0;j<count;j++){
            const start=((col0+j)*rows+row0)*width
            const column:string[]=[]
            for(let k=0;k<height*width;k+=65536){
                const len=Math.min(65536,height*width-k)
                const b=chunk?chunk.subarray(start+k,start+k+len):await load(at+start+k,len)
                const d=new DataView(b.buffer,b.byteOffset,b.byteLength)
                for(let i=0;i<len;i+=width)consume(d,i,column)
            }
            if(!selection)columns.push(column)
        }
        if(selection)return item
        if(kind==='cell'){
            active.add(address)
            try{
                for(const column of columns){
                    for(let i=0;i<column.length;i++)column[i]=await describe(column[i])
                }
            }finally{active.delete(address)}
        }
        item.preview=Array.from({length:height},(_,i)=>columns.map(col=>col[i]).join('\t')).join('\n')
        return item
    }
    const seen=new Set<number>()
    async function visit(address:number,depth:number,leaf=false):Promise<void>{
        if(seen.has(address))throw invalid()
        if(seen.size>=256||depth>9)throw limit
        seen.add(address)
        const head=await load(address,8),n=head.readUInt16LE(6)
        if(!leaf){
            if(!magic(head,'TREE')||head[4]!==0)throw invalid()
            if(!n)return
            const pointers=await load(address+24,n*16)
            for(let i=0;i<n;i++)await visit(offset(pointers,i*16+8),depth+1,head[5]===0)
            return
        }
        if(!magic(head,'SNOD')||head[4]!==1)throw invalid()
        if(!n)return
        const symbols=await load(address+8,n*40)
        for(let i=0;i<n;i++){
            if(entries.length+other>=128)throw limit
            const pos=i*40
            // Only ordinary root dataset entries. No symbolic links or groups.
            if(symbols.readUInt32LE(pos+16)!==0){other++;continue}
            const id=offset(symbols,pos)
            if(id>=length)throw invalid()
            const buf=await load(names+id,Math.min(length-id,64))
            const stop=buf.indexOf(0),name=buf.toString('latin1',0,stop)
            if(stop<1||!/^[A-Za-z]\w{0,62}$/.test(name)){other++;continue}
            if(page&&page.name!==name)continue
            const entry=await dataset(name,offset(symbols,pos+8))
            if(!entry)other++
            else{
                if(!entry.preview&&!page?.selection?.complete)partial=true
                entries.push(entry)
            }
        }
    }
    try{await visit(offset(sb,p+56),0)}
    catch(e){if(e!==limit)throw e;if(page?.selection)throw Error('MAT_LIMIT');partial=true}
    return {entries,other,partial:partial||other>0}
}
