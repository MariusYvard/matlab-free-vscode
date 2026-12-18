export interface MatrixData {rows:number,cols:number,real:Float64Array,imag?:Float64Array}
export const pageRows=12, pageCols=6
export function matrixWindow(m:MatrixData,row:number,col:number){
    if(!Number.isSafeInteger(row)||!Number.isSafeInteger(col)||row<0||col<0||
        row>=m.rows||col>=m.cols||m.rows*m.cols!==m.real.length||
        (m.imag&&m.imag.length!==m.real.length))throw Error('Invalid matrix range')
    const cells=Array.from({length:Math.min(pageRows,m.rows-row)},(_,i)=>
        Array.from({length:Math.min(pageCols,m.cols-col)},(_,j)=>{
            const k=row+i+(col+j)*m.rows
            const re=m.real[k],im=m.imag?.[k]
            return String(re)+(im===undefined?'':(im<0?'':'+')+im+'i')
        }))
    return {row,col,rows:m.rows,cols:m.cols,cells}
}
