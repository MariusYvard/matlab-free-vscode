// Both protocols use aligned little-endian arrays. A frame belongs to the
// receiver, never to the WASM heap, caller's array or Node's buffer pool.
const little = new Uint8Array(new Uint16Array([1]).buffer)[0] === 1
function view(bytes: Uint8Array, magic: string, min: number) {
    if (!(bytes instanceof Uint8Array) || bytes.length < min || bytes.byteOffset % 8)
        throw Error('Trame binaire incomplète ou mal alignée')
    const data = Buffer.from(bytes.buffer,bytes.byteOffset,bytes.byteLength)
    if(data.toString('latin1',0,4)!==magic) throw Error('Format binaire inconnu')
    return data
}
function doubles(buf:Buffer, offset:number, size:number) {
    if(little) return new Float64Array(buf.buffer,buf.byteOffset+offset,size)
    const result = new Float64Array(size)
    for(let i=0;i<size;i++) result[i]=buf.readDoubleLE(offset+8*i)
    return result
}
export function decodeTraces(bytes:Uint8Array, typed=false) {
    if(!(bytes instanceof Uint8Array) || bytes.byteLength<16 || bytes.byteOffset%8)
        throw Error('Trame de simulation incomplète')
    const buf=new DataView(bytes.buffer,bytes.byteOffset,bytes.byteLength)
    if(buf.getUint32(0)!==0x4d465431) throw Error('Format de simulation inconnu')
    const length=buf.getUint32(4,true), n=buf.getUint32(8,true), columns=buf.getUint32(12,true)
    const start=16+8*Math.ceil(length/8)
    if(!n || n>20001 || columns<2 || columns>17 || start+8*n*columns!==bytes.byteLength)
        throw Error('Dimensions des traces incorrectes')
    const report=JSON.parse(new TextDecoder('utf-8',{fatal:true}).decode(bytes.subarray(16,16+length)))
    const result=report?.result ?? report
    if(!Array.isArray(result?.traces) || result.traces.length!==columns-1)
        throw Error('Métadonnées des traces incorrectes')
    function column(i:number) {
        const offset=start+i*n*8
        const values=little
            ? new Float64Array(bytes.buffer,bytes.byteOffset+offset,n)
            : Float64Array.from({length:n},(_,j)=>buf.getFloat64(offset+8*j,true))
        return typed ? values : Array.from(values)
    }
    result.time=column(0)
    result.traces.forEach((trace:any,i:number)=>{
        if(!trace || typeof trace!=='object' || Array.isArray(trace)) throw Error('Trace incorrecte')
        trace.values=column(i+1)
    })
    return report
}

export function matrixFrame(name:string,rows:number,cols:number,real:Float64Array,imag?:Float64Array) {
    if(typeof name!=='string' || !/^[A-Za-z][A-Za-z0-9_]{0,62}$/.test(name)) throw Error('Nom de matrice incorrect')
    const n=rows*cols
    if(!Number.isInteger(rows) || !Number.isInteger(cols) || rows<1 || cols<1 || n>1000000 ||
        !(real instanceof Float64Array) || real.length!==n ||
        (imag!==undefined && (!(imag instanceof Float64Array) || imag.length!==n)))
        throw Error('Dimensions ou données de matrice incorrectes')
    const buf=Buffer.alloc(80+n*(imag?16:8))
    buf.write('MFM1')
    buf.writeUInt32LE(rows,4)
    buf.writeUInt32LE(cols,8)
    buf.writeUInt32LE(imag?2:1,12)
    buf.write(name,16)
    function write(a:Float64Array,offset:number) {
        if(little) new Float64Array(buf.buffer,buf.byteOffset+offset,n).set(a)
        else for(let i=0;i<n;i++) buf.writeDoubleLE(a[i],offset+8*i)
    }
    write(real,80)
    if(imag) write(imag,80+n*8)
    return buf
}

export function decodeMatrix(bytes:Uint8Array,name:string) {
    const buf=view(bytes,'MFM1',80)
    const rows=buf.readUInt32LE(4), cols=buf.readUInt32LE(8), planes=buf.readUInt32LE(12)
    const n=rows*cols
    if(!n || n>1000000 || (planes!==1 && planes!==2) || buf.length!==80+n*8*planes ||
        buf.toString('latin1',16,80).replace(/\0+$/,'')!==name)
        throw Error('Réponse de matrice incorrecte')
    return {rows,cols,real:doubles(buf,80,n),imag:planes===2?doubles(buf,80+8*n,n):undefined}
}
