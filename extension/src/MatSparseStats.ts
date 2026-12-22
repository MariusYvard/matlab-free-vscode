import type {SparseColumns} from './HdfSparse'

// Compensate finite additions, preserving IEEE propagation for NaNs and
// infinities. No implicit zeros are inserted or materialized.
export class Sum {
    private value=0
    private correction=0
    add(x:number){
        const next=this.value+x
        if(Number.isFinite(next)){
            this.correction+=Math.abs(this.value)>=Math.abs(x)?(this.value-next)+x:(x-next)+this.value
        }else this.correction=0
        this.value=next
    }
    total(){return this.value+this.correction}
}

// Same scaling principle as a sum-of-squares algorithm. Squaring 1e200
// directly would give Infinity even when the final norm is representable.
class Squares {
    private scale=0
    private sum=1
    add(x:number){
        const a=Math.abs(x)
        if(Number.isNaN(a)){this.scale=NaN;return}
        if(!a||!Number.isFinite(this.scale))return
        if(a>this.scale){
            this.sum=1+this.sum*(this.scale/a)**2
            this.scale=a
        }else this.sum+=(a/this.scale)**2
    }
    norm(){return this.scale*Math.sqrt(this.sum)}
}

// Inputs are the validated, ordered columns produced by readSparse.
export function sparseStats({real,imag,columns}:SparseColumns){
    const re=new Sum(),im=new Sum(),squares=new Squares()
    let nnz=0,norm1=0
    for(let j=0;j<columns.length-1;j++){
        const column=new Sum()
        for(let i=columns[j];i<columns[j+1];i++){
            const x=real[i],y=imag?.[i]??0
            if(x!==0||y!==0)nnz++
            re.add(x)
            im.add(y)
            squares.add(x)
            squares.add(y)
            column.add(imag?Math.hypot(x,y):Math.abs(x))
        }
        norm1=Math.max(norm1,column.total())
    }
    return {nnz,real:re.total(),imag:im.total(),fro:squares.norm(),norm1}
}
