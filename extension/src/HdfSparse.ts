import type {LargeEntry,MatPage} from './LargeMat'

// HDF5 locations and decompression remain under the enclosing file's limits.
export interface SparseVector {
    size:number
    complex:boolean
    read:(start:number,count:number)=>Promise<DataView>
    real:(data:DataView,index:number)=>number|bigint
    imag?:(data:DataView,index:number)=>number
}
const invalid=()=>Error('MAT v7.3 · indices CSC invalides / invalid HDF5 sparse indices')
export interface SparseColumns {
    columns:Uint32Array
    indices:Float64Array
    real:Float64Array
    imag?:Float64Array
}

// Only the selected columns are expanded. Validate their entire row-index
// intervals before exposing even one value to the destination selection.
export async function inspectSparse(name:string,rows:number,kind:string,jc:SparseVector,ir:SparseVector,
    values:SparseVector,page?:MatPage):Promise<LargeEntry>{
    const cols=jc.size-1
    if(!Number.isSafeInteger(rows)||!Number.isSafeInteger(cols)||rows<0||cols<0||
        ir.size!==values.size||ir.complex||jc.complex)throw invalid()
    const row=page?.row??0,col=page?.col??0,selection=page?.selection
    const sparse=page?.sparse===true
    // A matrix with a zero dimension is different from a nonempty all-zero
    // matrix. There is no addressable grid, but jc still has cols+1 zeros.
    if(!rows||!cols){
        if(row!==0||col!==0||selection||ir.size||values.complex)throw invalid()
        if(cols>65535)throw Error('MAT_LIMIT')
        const pointers=await jc.read(0,cols+1)
        for(let i=0;i<=cols;i++)if(Number(jc.real(pointers,i))!==0)throw invalid()
        const item:LargeEntry={name,kind:'sparse '+kind,complex:false,shape:[rows,cols]}
        if(sparse)item.csc={columns:new Uint32Array(cols+1),indices:new Float64Array(),real:new Float64Array()}
        else item.preview='[]'
        return item
    }
    if(sparse&&(row!==0||col!==0||selection||cols>65535))throw Error('MAT_LIMIT')
    const height=selection?.rows??Math.min(8,rows-row),width=sparse?cols:selection?.cols??Math.min(6,cols-col)
    if(!sparse&&(![row,col,height,width].every(Number.isSafeInteger)||row<0||col<0||height<1||width<1||
        height>rows-row||width>cols-col||height>8192||width>512||height*width>65536))
        throw Error('MAT · hors limites / out of bounds')
    if(Number(jc.real(await jc.read(0,1),0))!==0||Number(jc.real(await jc.read(cols,1),0))!==ir.size)throw invalid()
    const pointers=await jc.read(col,width+1)
    const offsets=Array.from({length:width+1},(_,i)=>Number(jc.real(pointers,i)))
    if(offsets.some((v,i)=>!Number.isSafeInteger(v)||v<0||v>ir.size||(i&&v<offsets[i-1])))throw invalid()
    const item:LargeEntry={name,kind:'sparse '+kind,complex:values.complex,shape:[rows,cols]}
    const start=offsets[0],count=offsets[width]-start
    if(count>65536){
        if(selection||sparse)throw Error('MAT_LIMIT')
        return item
    }
    const indices=await ir.read(start,count)
    const data=await values.read(start,count)
    // Export path stays O(columns + stored coefficients), including a
    // billion-row sparse array. Never build the dense display grid here.
    const indicesInWindow=new Int32Array(sparse?0:height*width).fill(-1)
    const csc=sparse?{columns:Uint32Array.from(offsets),indices:new Float64Array(count),
        real:new Float64Array(count),imag:values.imag?new Float64Array(count):undefined}:undefined
    for(let j=0;j<width;j++){
        let last=-1
        for(let i=offsets[j]-start;i<offsets[j+1]-start;i++){
            const r=Number(ir.real(indices,i))
            if(!Number.isSafeInteger(r)||r<=last||r>=rows)throw invalid()
            last=r
            if(csc){
                csc.indices[i]=r
                csc.real[i]=Number(values.real(data,i))
                if(kind==='logical'&&csc.real[i]!==0&&csc.real[i]!==1)throw invalid()
                if(csc.imag&&values.imag)csc.imag[i]=values.imag(data,i)
            }else if(r>=row&&r-row<height)indicesInWindow[j*height+r-row]=i
        }
    }
    if(csc)return {...item,csc}
    const preview=selection?[]:Array.from({length:height},()=>[] as string[])
    for(let n=0;n<indicesInWindow.length;n++){
        const index=indicesInWindow[n]
        const real=index<0?0:Number(values.real(data,index))
        if(kind==='logical'&&real!==0&&real!==1)throw invalid()
        if(values.imag){
            const imag=index<0?0:values.imag(data,index)
            if(selection)selection.putPair(real,imag)
            else preview[n%height].push(String(real)+(imag<0?'':'+')+imag+'i')
        }else if(selection)selection.put(real)
        else preview[n%height].push(String(real))
    }
    if(!selection)item.preview=preview.map(r=>r.join('\t')).join('\n')
    return item
}
