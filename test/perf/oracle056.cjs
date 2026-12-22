const {session}=require('./worker.cjs')
const assert=require('node:assert/strict')
const path=require('node:path')
const api={}
const project=path.resolve(__dirname,'../../extension')
new Function('module',require(project+'/node_modules/esbuild').buildSync({entryPoints:[project+'/src/Binary.ts'],platform:'node',bundle:true,write:false}).outputFiles[0].text)(api)
async function verify(engine,dir){
 let values=0,peak=0,energy=0
 const check=(a,b,tol=1e-8)=>{const err=Math.abs(a-b);assert.ok(err<=tol*(1+Math.abs(b)),a+' vs '+b);peak=Math.max(err,peak);values++}
 await session(path.resolve(dir,'extension/out/worker.js'),async call=>{
    assert.equal((await call('runtime')).engine,engine)
    const matrix=async x=>api.exports.decodeMatrix(await call('getMatrix',x),x)
    for(const n of [315,512,997,1000,1024,1025,2048,4096]){
     for(let step=0;step<6;step++){
       const complex=step>=3
       const phase=step/7
       const omega=2*Math.PI*7/n
       await call('run','t=0:'+(n-1)+'; x=cos(t*'+omega+'+'+phase+')'+(complex?'+1i*sin(t*'+omega+'+'+phase+')':'')+'; y=fft(x); z=ifft(y);')
       const y=await matrix('y'),z=await matrix('z')
       assert.equal(y.real.length,n)
       let e=0
       for(let i=0;i<n;i++){
         const k=i===7?(complex?n:n/2):i===n-7&&!complex?n/2:0
         check(y.real[i],k*Math.cos(phase));check(y.imag?.[i]??0,k*Math.sin(phase)*(i===7?1:-1))
         check(z.real[i],Math.cos(omega*i+phase));check(z.imag?.[i]??0,complex?Math.sin(omega*i+phase):0)
         e+=y.real[i]**2+(y.imag?.[i]??0)**2
       }
       energy=Math.max(energy,Math.abs(e/n/(complex?n:n/2)-1))
     }
    }
    assert.ok(energy<1e-11)
    await call('run','A=reshape(1:16384,128,128); B=reshape(1:16384,128,128);')
    for(let i=0;i<8;i++){
      await call('run','A(3,8)='+i+'; B(8,3)='+i+'; C=A*B;')
      const C=await matrix('C')
      for(let j=0;j<128;j++)for(let r=0;r<128;r++){
        let expected=0
        for(let l=0;l<128;l++)expected+=(r===2&&l===7?i:r+1+128*l)*(l===7&&j===2?i:l+1+128*j)
        check(C.real[r+j*128],expected,0)
      }
    }
 })
 console.log({engine,values,peak,energy})
}
assert.equal(process.argv.length,4,'Usage: node test/perf/oracle056.cjs portable-dir native-dir')
verify('wasm',process.argv[2]).then(()=>verify('native',process.argv[3])).catch(e=>{console.error(e);process.exitCode=1})
