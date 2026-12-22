import {promises as fs} from 'node:fs'
import {inspectLargeMat,type LargeEntry} from './LargeMat'

// HDF5 superblock v0, local heaps, symbol tables v1 and contiguous vectors.
// Only one CSC variable is emitted. All addresses are relative to byte 512.
const align=(n:number)=>Math.ceil(n/8)*8
function u64(n:number){
    const b=Buffer.alloc(8)
    b.writeBigUInt64LE(BigInt(n))
    return b
}
function message(id:number,body:Buffer){
    const out=Buffer.alloc(8+align(body.length))
    out.writeUInt16LE(id)
    out.writeUInt16LE(out.length-8,2)
    body.copy(out,8)
    return out
}
function attribute(name:string,type:Buffer,value:Buffer){
    const header=Buffer.alloc(8)
    header[0]=1
    header.writeUInt16LE(name.length+1,2)
    header.writeUInt16LE(type.length,4)
    header.writeUInt16LE(8,6)
    const key=Buffer.alloc(align(name.length+1))
    key.write(name)
    const desc=Buffer.alloc(align(type.length))
    type.copy(desc)
    const space=Buffer.alloc(8)
    space[0]=1
    return message(12,Buffer.concat([header,key,desc,space,value]))
}
function unsigned(width:number){
    const b=Buffer.alloc(12)
    b[0]=0x10
    b[4]=width
    b[10]=8*width
    return b
}
function doubles(complex:boolean){
    // IEEE-754 binary64, LE, 52-bit mantissa, 11-bit exponent, bias 1023.
    const f64=Buffer.from('11203f000800000000004000340b0034ff030000','hex')
    if(!complex)return f64
    const compound=Buffer.alloc(128)
    compound.writeUInt32LE(0x216)
    compound[4]=16
    compound.write('real',8)
    compound.write('imag',68)
    compound[76]=8
    f64.copy(compound,48)
    f64.copy(compound,108)
    return compound
}
type ObjectRef={address:number,tree?:number,heap?:number}
function symbol(name:number,ref:ObjectRef){
    const b=Buffer.alloc(40)
    u64(name).copy(b)
    u64(ref.address).copy(b,8)
    if(ref.tree&&ref.heap){
        b[16]=1
        u64(ref.tree).copy(b,24)
        u64(ref.heap).copy(b,32)
    }
    return b
}
function encode(item:LargeEntry){
    const csc=item.csc
    const logical=item.kind==='sparse logical'
    if(!csc||(!logical&&item.kind!=='sparse double')||logical&&item.complex||
        !/^[A-Za-z]\w{0,62}$/.test(item.name))throw Error('MAT_FORMAT')
    const buffers:Buffer[]=[]
    let length=0
    function reserve(b:Buffer){
        const address=length
        buffers.push(b)
        length+=align(b.length)
        if(b.length%8)buffers.push(Buffer.alloc(8-b.length%8))
        return address
    }
    const sb=Buffer.alloc(96)
    reserve(sb)
    function object(messages:Buffer[]):ObjectRef{
        const body=Buffer.concat(messages)
        const header=Buffer.alloc(16)
        header[0]=1
        header.writeUInt16LE(messages.length,2)
        header.writeUInt32LE(1,4)
        header.writeUInt32LE(body.length,8)
        return {address:reserve(Buffer.concat([header,body]))}
    }
    function vector(n:number,type:Buffer,data:Buffer){
        const extent=Buffer.alloc(24)
        extent[0]=extent[1]=extent[2]=1
        u64(n).copy(extent,8)
        u64(n).copy(extent,16)
        const layout=Buffer.concat([Buffer.from([3,1]),u64(reserve(data)),u64(data.length)])
        return object([message(1,extent),message(3,type),message(8,layout)])
    }
    function group(children:[string,ObjectRef][],attrs:Buffer[]){
        // A single leaf with K=4 has room for eight entries. Names must
        // already be sorted bytewise for both lookup and enumeration.
        const names=Buffer.alloc(8+children.reduce((n,[key])=>n+align(key.length+1),0))
        const leaf=Buffer.alloc(8+8*40)
        leaf.write('SNOD')
        leaf[4]=1
        leaf.writeUInt16LE(children.length,6)
        let next=8,last=0
        children.forEach(([key,ref],i)=>{
            last=next
            names.write(key,next)
            symbol(next,ref).copy(leaf,8+40*i)
            next+=align(key.length+1)
        })
        const node=Buffer.alloc(24+16*32+8)
        node.write('TREE')
        node[6]=1
        node.fill(255,8,24)
        u64(reserve(leaf)).copy(node,32)
        u64(last).copy(node,40)
        const tree=reserve(node)
        const heap=reserve(Buffer.concat([Buffer.from('HEAP\0\0\0\0'),u64(names.length),u64(1),u64(reserve(names))]))
        return {...object([message(17,Buffer.concat([u64(tree),u64(heap)])),...attrs]),tree,heap}
    }
    function indices(a:Float64Array|Uint32Array){
        const b=Buffer.alloc(8*a.length)
        a.forEach((v,i)=>b.writeBigUInt64LE(BigInt(v),8*i))
        return vector(a.length,unsigned(8),b)
    }
    const children:[string,ObjectRef][]=[]
    const count=csc.real.length
    if(count){
        const width=logical?1:item.complex?16:8
        const b=Buffer.alloc(count*width)
        csc.real.forEach((v,i)=>{
            if(logical)b[i]=v
            else b.writeDoubleLE(v,i*width)
            if(csc.imag)b.writeDoubleLE(csc.imag[i],i*width+8)
        })
        children.push(['data',vector(count,logical?unsigned(1):doubles(item.complex),b)],['ir',indices(csc.indices)])
    }
    children.push(['jc',indices(csc.columns)])
    const cls=Buffer.from(logical?'logical':'double')
    const attrs=[attribute('MATLAB_class',Buffer.from([0x13,0,0,0,cls.length,0,0,0]),cls),
        attribute('MATLAB_sparse',unsigned(8),u64(item.shape[0]))]
    if(logical)attrs.push(attribute('MATLAB_int_decode',Buffer.from([0x10,8,0,0,4,0,0,0,0,0,32,0]),Buffer.from([1,0,0,0])))
    const root=group([[item.name,group(children,attrs)]],[])
    Buffer.from('894844460d0a1a0a','hex').copy(sb)
    sb[13]=sb[14]=8
    sb[16]=4
    sb[18]=16
    u64(512).copy(sb,24)
    sb.fill(255,32,40)
    u64(length+512).copy(sb,40)
    sb.fill(255,48,56)
    symbol(0,root).copy(sb,56)
    const header=Buffer.alloc(512)
    header.fill(32,0,116)
    header.write('MATLAB 7.3 MAT-file, Platform: MATLAB Free, HDF5 schema 1.00 .')
    header.writeUInt16LE(0x200,124)
    header.write('IM',126)
    return Buffer.concat([header,...buffers])
}

// The destination comes exclusively from VS Code's native file picker.
// Exclusive creation also protects existing aliases and symbolic links.
export async function exportSparse(sourcePath:string,source:string,entry:LargeEntry,destination:string,stopped:()=>boolean){
    if(!/\.mat$/i.test(destination)||!entry.kind.startsWith('sparse '))throw Error('MAT_FORMAT')
    const result=await inspectLargeMat(sourcePath,stopped,{name:entry.name,row:0,col:0,sparse:true})
    const item=result.entries[0]
    if(result.source!==source||result.entries.length!==1||!item?.csc||item.kind!==entry.kind||
        item.complex!==entry.complex||item.shape.join()!==entry.shape.join())throw Error('MAT_CHANGED')
    const output=encode(item)
    if(stopped())throw Error('Cancelled')
    await fs.writeFile(destination,output,{flag:'wx'})
    return output.length
}
