// Compare trusted, unpacked VSIX workers in one Node process. Output is JSON.
const {session} = require('./worker.cjs')
const {performance} = require('node:perf_hooks')
const {createHash} = require('node:crypto')
const fs = require('node:fs')
const path = require('node:path')
const [before, after] = process.argv.slice(2)
const hash = data => createHash('sha256').update(data).digest('hex')
const script = key => fs.readFileSync(path.join(__dirname, key + '.m'), 'utf8')
const matrix = script('matrix')
const prep = matrix.split('answer=')[0]

function summary(raw) {
    const ordered = [...raw].sort((a,b) => a-b)
    return {p50:ordered[15], p95:(ordered[28]+ordered[29])/2, raw}
}

async function compare(key, source, setup) {
    return session(before, a => session(after, async b => {
        const times = [[], []]
        const calls = [a, b]
        if (setup) for (const call of calls) await call('run', setup)
        for (let i=0; i<36; i++) {
            for (const index of i%2 ? [1,0] : [0,1]) {
                const start = performance.now()
                await calls[index]('run', source)
                if (i>=5) times[index].push(performance.now()-start)
            }
        }
        const left=await a('save',''), right=await b('save','')
        const digest=hash(left), currentDigest=hash(right)
        let maxAbs=0
        if (digest !== currentDigest) {
            // Different SIMD kernels can change rounding. Explicit opt-in only,
            // outside the timing loop. Compare every saved numeric variable.
            if (!process.env.MFV_COMPARE_PYTHON) throw Error(key + ': MAT files differ')
            const {execFileSync}=require('node:child_process')
            const dir=fs.mkdtempSync(path.join(require('node:os').tmpdir(),'mfv-bench-'))
            try {
                const files=[path.join(dir,'before.mat'),path.join(dir,'after.mat')]
                fs.writeFileSync(files[0],left)
                fs.writeFileSync(files[1],right)
                maxAbs=JSON.parse(execFileSync(process.env.MFV_COMPARE_PYTHON,
                    [path.join(__dirname,'compare_mat.py'),...files],{encoding:'utf8'}))
            } finally { fs.rmSync(dir,{recursive:true,force:true}) }
        }
        const [old, current] = times.map(summary)
        console.error(key, old.p50.toFixed(3), current.p50.toFixed(3), (old.p50/current.p50).toFixed(2)+'x')
        return {old, current, speedup:old.p50/current.p50, digest, currentDigest, maxAbs}
    }))
}

async function main() {
    // One worker argument gives a deterministic whole-command workload.
    if (!after) return session(before, async call => {
        await call('run', matrix)
        for (let i=0; i<80; i++) await call('run','answer=A*B;')
        console.log(hash(await call('save','')))
    })
    const builds = [before,after].map(file => ({
        worker:hash(fs.readFileSync(file)),
        wasm:hash(fs.readFileSync(path.join(path.dirname(file),'mfv_core.wasm')))
    }))
    const cases = {}
    for (const [key,source,setup] of [
        ['workspace','z=1+1;', 'a=ones(1,262144);'],
        ['alias','b=a;', 'a=ones(1,131072);'],
        ['inputs',prep], ['multiply','answer=A*B;',prep], ['matrix',matrix],
        ['smallBatch','for j=1:256\nanswer=[1 2; 3 4]*[3 2; 1 4];\nend'],
        ['small','answer=[1 2; 3 4]*[3 2; 1 4];'],
        ['rectangular','answer=A*B;', 'A=reshape(1:3840,80,48); B=reshape(1:2928,48,61);'],
        ['complex','answer=C*D;', 'C=reshape(1:1536,48,32)+1i; D=reshape(1:1024,32,32)-2i;'],
        ['fftOnly','answer=fft(x);',script('fourier').split('answer=')[0]],
        ...['fourier','filtering','singular','response'].map(key => [key,script(key)])
    ]) cases[key] = await compare(key,source,setup)
    console.log(JSON.stringify({node:process.version,platform:process.platform,unit:'ms',builds,cases},null,2))
}

main().catch(e=>{console.error(e);process.exitCode=1})
