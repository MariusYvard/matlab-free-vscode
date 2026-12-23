import type {SparseColumns} from './HdfSparse'
import type {LargeEntry} from './LargeMat'
import {Sum} from './MatSparseStats'
import {fitsSelection} from './MatSelection'

type SparseEntry=LargeEntry & {csc:SparseColumns}
type Vector={real:Float64Array,imag?:Float64Array}
const decimal=String.raw`(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][+-]?\d+)?`
const scalar=new RegExp('^([+-]?'+decimal+')(?:([+-])('+decimal+')?[ij])?$')
const imaginary=new RegExp('^([+-]?)('+decimal+')?[ij]$')
export const maxVectorChars=1048576

// Only numeric literals and the all-ones shortcut. No evaluation or lookup.
export function parseVector(input:unknown,size:number):Vector{
    const invalid=()=>Error('MAT_VECTOR')
    if(typeof input!=='string'||input.length>maxVectorChars||!Number.isSafeInteger(size)||size<0||size>65535)throw invalid()
    let text=input.trim()
    const real=new Float64Array(size)
    if(text==='ones')return {real:real.fill(1)}
    if(text==='[]'&&!size)return {real}
    if(text.startsWith('[')&&text.endsWith(']'))text=text.slice(1,-1).trim()
    let imag:Float64Array|undefined
    let count=0
    // Scan one token at a time to bound allocations even for malformed lists.
    const token=/([^\s,;]+)(?:\s*[,;]\s*(?=[^\s,;])|\s+|$)/y
    while(token.lastIndex<text.length){
        const part=token.exec(text)
        if(!part||count>=size)throw invalid()
        const value=scalar.exec(part[1])
        const unit=value?undefined:imaginary.exec(part[1])
        if(!value&&!unit)throw invalid()
        const sign=value?.[2]??unit?.[1]
        const a=value?Number(value[1]):0
        const b=sign===undefined?0:(sign==='-'?-1:1)*Number(value?.[3]??unit?.[2]??1)
        if(!Number.isFinite(a)||!Number.isFinite(b))throw invalid()
        real[count]=a
        if(b)(imag??=new Float64Array(size))[count]=b
        count++
    }
    if(!count||count!==size)throw invalid()
    return {real,imag}
}

// The source was validated by readSparse. The accumulator only contains
// touched rows, even when the last index exceeds 32 bits.
// Each right-hand column is a separate literal vector. The bar is a
// separator in the MAT form, not a MATLAB expression or an operator.
export function parseColumns(input:unknown,size:number){
    if(typeof input!=='string'||input.length>maxVectorChars)throw Error('MAT_VECTOR')
    const parts=input.split('|',17)
    if(parts.length>16||parts.length*size>262144)throw Error('MAT_LIMIT')
    return parts.map(part=>parseVector(part,size))
}

export function sparseBlock(item:SparseEntry,vectors:Vector[],name:string):SparseEntry{
    if(!vectors.length||vectors.length>16)throw Error('MAT_LIMIT')
    if(vectors.length===1)return sparseProduct(item,vectors[0],name)
    const columns=new Uint32Array(vectors.length+1)
    const blocks:SparseColumns[]=[]
    for(const x of vectors){
        const next=sparseProduct(item,x,name).csc
        const n=columns[blocks.length]+next.indices.length
        if(n>65536)throw Error('MAT_LIMIT')
        blocks.push(next)
        columns[blocks.length]=n
    }
    const length=columns[blocks.length]
    const indices=new Float64Array(length),real=new Float64Array(length)
    const imag=blocks.some(v=>v.imag)?new Float64Array(length):undefined
    blocks.forEach((v,j)=>{
        indices.set(v.indices,columns[j])
        real.set(v.real,columns[j])
        if(v.imag)imag!.set(v.imag,columns[j])
    })
    return {name,kind:'sparse double',shape:[item.shape[0],vectors.length],complex:!!imag,csc:{columns,indices,real,imag}}
}

export function sparseProduct(item:SparseEntry,x:Vector,name:string):SparseEntry{
    const {real,imag,indices,columns}=item.csc
    if(x.real.length!==columns.length-1||x.imag&&x.imag.length!==x.real.length)throw Error('MAT_VECTOR')
    const rows=new Map<number,{re:Sum,im?:Sum}>()
    for(let j=0;j<x.real.length;j++){
        const u=x.real[j],v=x.imag?.[j]??0
        for(let k=columns[j];k<columns[j+1];k++){
            const a=real[k],b=imag?.[k]??0
            if(!Number.isFinite(a)||!Number.isFinite(b))throw Error('MAT_NONFINITE')
            if(!u&&!v)continue
            const row=indices[k]
            let total=rows.get(row)
            if(!total){
                total={re:new Sum(),im:imag||x.imag?new Sum():undefined}
                rows.set(row,total)
            }
            total.re.add(a*u-b*v)
            total.im?.add(a*v+b*u)
        }
    }
    const ir:number[]=[],re:number[]=[],im:number[]=[]
    let complex=false
    for(const row of Array.from(rows.keys()).sort((a,b)=>a-b)){
        const total=rows.get(row)!
        const a=total.re.total(),b=total.im?.total()??0
        if(!Number.isFinite(a)||!Number.isFinite(b))throw Error('MAT_NONFINITE')
        if(!a&&!b)continue
        ir.push(row)
        re.push(a)
        im.push(b)
        if(b)complex=true
    }
    return {name,kind:'sparse double',shape:[item.shape[0],1],complex,
        csc:{columns:Uint32Array.of(0,ir.length),indices:Float64Array.from(ir),
            real:Float64Array.from(re),imag:complex?Float64Array.from(im):undefined}}
}

// Only on an explicit workspace import, after checking the dense size.
export function denseProduct(result:SparseEntry):Vector{
    const [rows,cols]=result.shape
    if(!fitsSelection(rows,cols))throw Error('MAT_LIMIT')
    const csc=result.csc
    const real=new Float64Array(rows*cols),imag=csc.imag?new Float64Array(rows*cols):undefined
    for(let col=0;col<cols;col++){
        for(let i=csc.columns[col];i<csc.columns[col+1];i++){
            const offset=col*rows+csc.indices[i]
            real[offset]=csc.real[i]
            if(imag&&csc.imag)imag[offset]=csc.imag[i]
        }
    }
    return {real,imag}
}

export function productPreview(result:SparseEntry){
    const {real,imag,indices}=result.csc
    const values:string[]=[]
    for(let col=0;col<result.shape[1];col++){
        for(let i=result.csc.columns[col];i<Math.min(8,result.csc.columns[col+1]);i++){
            const suffix=result.shape[1]===1?'':','+(col+1)
            values.push('('+(indices[i]+1)+suffix+') = '+real[i]+(imag?(imag[i]<0?'':'+')+imag[i]+'i':''))
        }
    }
    if(indices.length>8)values.push('…')
    return [result.shape.join(' × '),'nnz = '+indices.length,...values].join(' · ')
}
