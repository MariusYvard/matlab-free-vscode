// One bounded, column-major transfer. Only a completely decoded selection
// can be committed, and no display string participates in numeric conversion.
export const maxRows=8192,maxCols=512,maxCells=65536
export function fitsSelection(rows:number,cols:number){
    return Number.isSafeInteger(rows)&&Number.isSafeInteger(cols)&&rows>0&&cols>0&&
        rows<=maxRows&&cols<=maxCols&&rows*cols<=maxCells
}
export class MatSelection {
    readonly real:Float64Array
    readonly imag?:Float64Array
    private count=0
    constructor(readonly rows:number,readonly cols:number,complex:boolean){
        if(!fitsSelection(rows,cols))throw Error('MAT_LIMIT')
        this.real=new Float64Array(rows*cols)
        if(complex)this.imag=new Float64Array(rows*cols)
    }
    put(value:number|bigint,imaginary=false){
        const n=Number(value)
        if(typeof value==='bigint'&&!Number.isSafeInteger(n))throw Error('MAT_PRECISION')
        const plane=imaginary?this.imag:this.real
        const index=this.count-(imaginary?this.real.length:0)
        if(!plane||index<0||index>=plane.length)throw Error('MAT_RANGE')
        plane[index]=n
        this.count++
    }
    get complete(){return this.count===this.real.length+(this.imag?.length??0)}
}
