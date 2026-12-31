// node test/perf/kernels056.cjs wasm|native extracted055 extracted056 [samples]
// No worker_threads. Compare complete answer frames outside the timer.
'use strict'
const fs = require('node:fs')
const os = require('node:os')
const path = require('node:path')
const assert = require('node:assert/strict')
const { spawn } = require('node:child_process')
const { createHash } = require('node:crypto')
const [mode, before, after, count = '40'] = process.argv.slice(2)
const samples = Number(count)
assert(['native', 'wasm'].includes(mode) && before && after)
assert(Number.isSafeInteger(samples) && samples > 0)
const sha = () => createHash('sha256')
const critical=process.env.MFV_CRITICAL==='1'
const warmup = critical?500:5
// Keep the full set in normal campaigns. The three extra diagnostic runs
// use identical FFT inputs, including the first five unrecorded pairs.
const phase=process.argv[6]
const target=process.argv[7]||'fft-4096-complex'
const cross=phase&&process.env.MFV_COMPARE_CROSS==='1'
let mismatch=0,maxAbsolute=0,maxScaled=0
if(phase)assert.ok(['fft-4096-complex','fft-997-complex','fft-1025-real'].includes(target))
if(phase)assert.ok(['AB','BA','rotate'].includes(phase))
if(cross)assert.equal(mode,'native')
const rotate=phase==='rotate'||(!phase&&process.env.MFV_BALANCED==='1')
// A separate run only. Resource counters refer to the Node process
// (including WASM). They never measure the native child directly.
const trace=process.env.MFV_SCHEDULE==='1'
const stamps=[[],[]],events=[]
const {PerformanceObserver}=require('node:perf_hooks')
const observer=new PerformanceObserver(entries=>{
    for(const entry of entries.getEntries())events.push([entry.startTime,entry.startTime+entry.duration,entry.detail.kind])
})
if(phase||trace)observer.observe({entryTypes:['gc']})

async function open(root) {
    const dir = path.join(root, 'extension', 'out')
    const file = path.resolve(dir, mode === 'wasm' ? 'mfv_core.wasm'
        : process.platform === 'win32' ? 'mfv-worker.exe' : 'mfv-worker')
    const bytes = fs.readFileSync(file)
    const hash = sha().update(bytes).digest('hex')
    if (mode === 'wasm') {
        const api = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports
        return { hash, close() {}, call(op, payload) {
            const start = api.reserve(payload.length)
            new Uint8Array(api.memory.buffer, start, payload.length).set(payload)
            const n = api.process(op)
            const out = Buffer.from(api.memory.buffer, api.output(), Math.abs(n))
            if (n < 0) throw Error(out.toString())
            return out
        }}
    }
    const child = spawn(file, [], { stdio: ['pipe', 'pipe', 'inherit'], windowsHide: true })
    const chunks = child.stdout[Symbol.asyncIterator]()
    let remaining = Buffer.alloc(0)
    async function read(size) {
        if (remaining.length >= size) {
            const result = remaining.subarray(0, size)
            remaining = remaining.subarray(size)
            return result
        }
        const parts = [remaining]
        let used = remaining.length
        while (used < size) {
            const next = await chunks.next()
            assert(!next.done, 'Interrupted native frame')
            const n = Math.min(next.value.length, size - used)
            parts.push(next.value.subarray(0, n))
            remaining = next.value.subarray(n)
            used += n
        }
        return parts.length === 2 && !parts[0].length ? parts[1] : Buffer.concat(parts, size)
    }
    assert.equal((await read(4)).toString(), 'MFV1')
    return { hash, close() { child.stdin.end() }, async call(op, payload) {
        const frame = Buffer.allocUnsafe(8 + payload.length)
        frame.writeUInt32LE(op)
        frame.writeUInt32LE(payload.length, 4)
        payload.copy(frame, 8)
        child.stdin.write(frame)
        const n = (await read(4)).readInt32LE()
        assert(Math.abs(n) <= 32 * 1024 * 1024)
        const out = await read(Math.abs(n))
        if (n < 0) throw Error(out.toString())
        return out
    }}
}

function* cases() {
    if(process.env.MFV_RECURRENCE==='1')yield ['recurrence', 'clear;', 's=0; b=pass; for k=1:4096; s=s+b*k; b=b+1; end; answer=[s b k];']
    // Separate diagnostic. Include the cost of the same-value slice write in
    // scan, but evict the cache outside the timer for the full control.
    if(process.env.MFV_PATHS==='1'){
        for(const [m,k,n] of [[32,32,32],[128,128,128],[384,64,32]]){
            const setup=`A=reshape(sin(1:${m*k}),${m},${k}); B=reshape(cos(1:${k*n}),${k},${n}); tiny=eye(16);`
            for(const edits of [1,3]){
                const changes=Array.from({length:edits},(_,j)=>`A(${1+Math.floor(j*m/edits)},${1+7*j})=pass;`).join(' ')
                const label=`path-${m}x${k}x${n}-${edits}`
                yield [label+'-auto',setup,changes+' answer=A*B;']
                yield [label+'-scan',setup,changes+' A(1:65)=A(1:65); answer=A*B;']
                yield [label+'-full',setup,changes+' answer=A*B;',true]
            }
        }
        return
    }
    // Keep rectangular cases under the 50 million multiply-add limit.
    for (const n of [16, 32, 64, 96, 128, 192, 256, 384, 512, 1024]) {
        const k = n > 256 ? 64 : n
        const m = n > 256 ? 32 : n
        const setup = `A=reshape(sin(1:${n*k}),${n},${k}); B=reshape(cos(1:${k*m}),${k},${m}); tiny=eye(16);`
        yield [`shape-${n}x${k}x${m}`, setup, 'A(1,1)=pass; answer=A*B;']
        if (n !== 128) continue
        const product = 'answer=A*B;'
        for (const [label, pos] of [['first', 1], ['middle', 64], ['last', 128]]) {
            yield ['position-' + label, setup, `A(${pos},${pos})=pass; ` + product]
        }
        for (const edits of [1, 3, 4, 8, 12, 16, 24, 32, 48, 64]) {
            const changes = Array.from({length: edits}, (_, i) =>
                `A(${1 + Math.floor(n*i/edits)},${1 + (31*i)%k})=pass;`).join('\n')
            for (const full of [false, true]) {
                yield [`rows-${edits}-${full ? 'full' : 'auto'}`, setup, changes + '\n' + product, full]
            }
        }
        let seed = 56
        const random = () => 1 + ((seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0) >>> 25)
        const scattered = Array.from({length: 11}, () => `A(${random()},${random()})=pass;`).join('\n')
        yield ['seed-56', setup, scattered + '\n' + product]
        yield ['column', setup, 'B(1,1)=pass; ' + product]
        const columns = 'B(1,1)=pass; B(64,64)=-pass; B(128,128)=pass; '
        yield ['columns', setup, columns + product]
        yield ['both', setup, 'A(1,1)=pass; A(64,64)=pass; A(128,128)=pass; ' + columns + product]
        yield ['dense', setup, 'A=A+1; B=B-1; ' + product]
    }
    for (const n of [315, 512, 997, 1000, 1024, 1025, 2048, 4096]) {
        for (const complex of [false, true]) {
            const setup = `t=0:${n-1}; x=sin(t/31)${complex ? '+1i*cos(t/17)' : ''};`
            yield [`fft-${n}-${complex ? 'complex' : 'real'}`, setup, 'x(1)=pass; answer=fft(x);']
        }
    }
    // Keep a second live snapshot through the next assignment to prevent
    // recycling. Publish both runs with the same bookkeeping instructions.
    for (const n of [997, 2048]) {
        const setup = `x=sin(1:${n}); answer=fft(x); keep=answer; saved=answer;`
        for (const hold of [false, true]) {
            yield [`spare-${n}-${hold ? 'held' : 'free'}`, setup,
                `saved=${hold ? 'answer' : 'keep'}; x(1)=pass; answer=fft(x);`]
        }
    }
    for (const dim of [1, 2]) {
        yield ['axis-' + dim, 'x=reshape(sin(1:16384),64,256);', `x(1,1)=pass; answer=fft(x,[],${dim});`]
    }
}

function summarize(raw) {
    const sorted = raw.slice().sort((x, y) => x - y)
    const pct = q => {
        const pos = q * (sorted.length - 1), i = Math.floor(pos)
        return sorted[i] + (sorted[Math.ceil(pos)] - sorted[i]) * (pos - i)
    }
    return { p50: pct(.5), p90: pct(.9), p95: pct(.95), p99: pct(.99), p999: pct(.999), max: sorted.at(-1), raw }
}

function resources(){
    const total=os.cpus().reduce((s,c)=>s+Object.values(c.times).reduce((a,b)=>a+b,0),0)
    const idle=os.cpus().reduce((s,c)=>s+c.times.idle,0)
    return {total,idle,freeBytes:os.freemem(),node:process.memoryUsage()}
}
async function main() {
    const engines = []
    try {
        for (const root of [before, after]) engines.push(await open(root))
        const results = { mode, samples, warmup, node: process.version,
            cpu: os.cpus()[0].model, os: os.platform(), arch: os.arch(), release: os.release(),
            sha256: engines.map(e => e.hash), cases: {} }
        const schedule = Array.from(cases())
        const reverse = process.env.MFV_REVERSE==='1'
        if(reverse)schedule.reverse()
        Object.assign(results,{reverse, flags:process.execArgv})
        if(critical)results.freeBefore=os.freemem()
        for (const [name, setup, code, force] of schedule) {
            if(critical&&!['shape-32x32x32','shape-256x256x256','shape-384x64x32','shape-512x64x32','rows-3-auto','fft-1025-real','fft-997-complex','fft-4096-complex'].includes(name))continue
            if(process.env.MFV_TAILS==='1'&&!['shape-384x64x32','fft-1025-real','fft-997-complex','fft-4096-complex'].includes(name))continue
            if(phase&&name!==target)continue
            if(trace&&!['shape-32x32x32','shape-256x256x256','rows-3-auto','fft-4096-complex'].includes(name))continue
            const counters=trace?[[],[]]:undefined
            const digest = sha(), times = [[], []]
            const beforeLoad=critical&&resources()
            for (const e of engines) await e.call(0, Buffer.from(setup))
            for (let i = 0; i < warmup + samples; i++) {
                const input = Buffer.from(`pass=${i+1};\n${code}`)
                const frames = []
                const invert=rotate ? Math.floor(i/12)%2 : Number(phase==='BA')
                for (const j of (i%2)^invert ? [1, 0] : [0, 1]) {
                    // Evict the one-entry product cache outside the measurement.
                    if (force) await engines[j].call(0, Buffer.from('dummy=tiny*tiny;'))
                    const previous=trace&&i>=warmup&&process.resourceUsage()
                    const start = performance.now()
                    await engines[j].call(0, input)
                    const ms = performance.now() - start
                    if (i >= warmup) {
                        if(previous){
                            const now=process.resourceUsage()
                            counters[j].push([start,
                                now.userCPUTime-previous.userCPUTime,now.systemCPUTime-previous.systemCPUTime,
                                now.voluntaryContextSwitches-previous.voluntaryContextSwitches,
                                now.involuntaryContextSwitches-previous.involuntaryContextSwitches,
                                now.minorPageFault-previous.minorPageFault,now.majorPageFault-previous.majorPageFault])
                        }
                        times[j].push(ms)
                        if(phase)stamps[j].push([start,start+ms])
                    }
                    frames[j] = await engines[j].call(30, Buffer.from('answer'))
                }
                // Separate same-revision cross-compiler diagnostic only. The
                // release comparison between versions stays byte-exact.
                if(cross&&!frames[0].equals(frames[1])){
                    assert(frames[0].length>100&&frames[0].length===frames[1].length)
                    assert(frames[0].subarray(0,80).equals(frames[1].subarray(0,80)))
                    for(let k=80;k<frames[0].length;k+=8){
                        const x=frames[0].readDoubleLE(k),y=frames[1].readDoubleLE(k)
                        const delta=Math.abs(x-y),scaled=delta/Math.max(1,Math.abs(x),Math.abs(y))
                        assert(scaled<=1e-10,name+' #'+i+' @'+k)
                        if(!Object.is(x,y))mismatch++
                        maxAbsolute=Math.max(delta,maxAbsolute)
                        maxScaled=Math.max(scaled,maxScaled)
                    }
                }else if(frames[0].length<=100 || !frames[0].equals(frames[1])){
                    // Only persist the deterministic benchmark matrices on failure.
                    if(process.env.MFV_CAPTURE_MISMATCH==='1'){
                        const report={name,i,mode,reverse,node:process.version,cpu:results.cpu,
                            sha256:results.sha256,frames:frames.map(b=>b.toString('base64'))}
                        fs.writeFileSync('results/first-mismatch.json',JSON.stringify(report),{flag:'wx'})
                    }
                    assert.fail(name+' #'+i+' frame mismatch')
                }
                assert.equal(frames[0].toString('ascii', 0, 4), 'MFM1')
                const cells = frames[0].readUInt32LE(4) * frames[0].readUInt32LE(8)
                assert.equal(frames[0].length, 80 + cells * 8 * frames[0].readUInt32LE(12))
                for (let k = 80; k < frames[0].length; k += 8) {
                    if (!Number.isFinite(frames[0].readDoubleLE(k))) throw Error(`${name} #${i} nonfinite @${k}`)
                }
                digest.update(frames[0])
            }
            results.cases[name] = {digest: digest.digest('hex'), ms: times.map(summarize)}
            if(trace)results.cases[name].schedule=counters
            if(critical)results.cases[name].resources=[beforeLoad,resources()]
        }
        // In reversed schedules the control may be recorded last.
        for (const [name, entry] of Object.entries(results.cases)) {
            const control=name.replace(/-(scan|full)$/, '-auto').replace(/-held$/, '-free')
            if(control!==name)assert.equal(entry.digest,results.cases[control].digest,name)
        }
        if(critical)results.freeAfter=os.freemem()
        if(cross)results.cross={mismatch,maxAbsolute,maxScaled}
        results.order=phase||(rotate?'rotate':'AB')
        if(trace){
            await new Promise(resolve=>setTimeout(resolve,60))
            observer.disconnect()
            results.events=events
            results.columns=['startMs','userUs','systemUs','voluntary','involuntary','minorFault','majorFault']
        }
        if(phase){
            await new Promise(resolve=>setTimeout(resolve,60))
            observer.disconnect()
            assert.ok(stamps.every(span=>span.length===samples))
            const hits=stamps.map(group=>group.map(([a,b])=>events.some(([lo,hi])=>lo<b&&hi>a)))
            Object.assign(results,{hits,stamps,events})
        }
        console.log(JSON.stringify(results))
    } finally {
        for (const e of engines) e.close()
    }
}
main().catch(error => { console.error(error); process.exitCode = 1 })
