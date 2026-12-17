// Run against files extracted from the VSIX, not the build directory.
const assert = require('node:assert/strict')
const {session} = require('../../test/perf/worker.cjs')
const file = process.argv[2]
async function smoke() {
    await session(file, async call => {
        await call('run','a=42;')
        const frame = Buffer.from('\x08\0\0\0disp(a);')
        assert.equal((await call('sequence',frame)).steps[0].text,'42\n')
        assert.equal((await call('runtime')).engine,'wasm')
        assert.equal((await call('run','disp(a)')).text,'42\n')
        await call('run','clear')
        await call('run','x=fft(1:8192);')
        const linuxX64 = process.platform==='linux' && process.arch==='x64'
        assert.equal((await call('runtime')).engine,linuxX64 ? 'native' : 'wasm')
        await call('run','clear')
        for (const n of [128,256]) {
            await call('run',`A=reshape(sin(1:${n*n}),${n},${n}); y=A*A;`)
            const smallWindows = process.platform==='win32' && n===128
            assert.equal((await call('runtime')).engine,smallWindows?'wasm':'native')
            await call('run','clear')
        }
        for(const code of ['A=eye(4); b=svd(A);','x=fft(1:64);','A=ones(32,32); b=A^2;']){
            await call('run',code)
            assert.equal((await call('runtime')).engine,'wasm')
            await call('run','A=eye(32); b=svd(A);')
            assert.equal((await call('runtime')).engine,'wasm')
            await call('run','clear')
        }
        await call('run','A=eye(32); b=svd(A);')
        assert.equal((await call('sequence',Buffer.from('\x0b\0\0\0disp(b(1));'))).steps[0].text,'1\n')
        assert.equal((await call('runtime')).engine,'native')
        assert.equal((await call('run','disp(b(1))')).text,'1\n')
        assert.equal((await call('runtime')).engine,'native')
    }, {auto:true})
    await session(file, async call => {
        await call('run','b=svd(eye(2));')
        assert.equal((await call('runtime')).engine,'wasm')
    }, {wasm:true,auto:true})
    console.log('VSIX auto and forced WASM OK',process.platform,process.arch)
}
smoke().catch(e=>{console.error(e);process.exitCode=1})
