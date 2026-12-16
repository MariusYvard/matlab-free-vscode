// Compare two trusted, extracted VSIX workers in persistent, separate sessions.
const {session} = require('../test/perf/worker.cjs')
const assert = require('node:assert/strict')
const {createHash} = require('node:crypto')
const {readFileSync} = require('node:fs')
const {performance} = require('node:perf_hooks')
const [engine, before, after] = process.argv.slice(2)
assert.ok(['native', 'wasm'].includes(engine) && before && after)
const hash = data => createHash('sha256').update(data).digest('hex')
const summary = raw => {
    const sorted = [...raw].sort((a,b) => a-b)
    const percentile = p => sorted[Math.ceil(sorted.length*p)-1]
    return {median:percentile(0.5), p95:percentile(0.95), raw}
}
const setup = count => 'k=1:4096;' + Array.from({length:count}, (_,i) =>
    (i<5?'ABCDE'[i]:'M'+i) + '=reshape(sin(k.*k+' + (i+1) + '/16),64,64);').join('')
const cycle = count => i => {
    const index=i%count
    return 's=svd('+(index<5?'ABCDE'[index]:'M'+index)+');'
}
const cases = {
    repeated: () => 's=svd(A);',
    alternatingTwo: i => 's=svd('+'AB'[i%2]+');',
    alternatingFour: i => 's=svd('+'ABCD'[i%4]+');',
    evictionFive: i => 's=svd('+'ABCDE'[i%5]+');',
    cycle8: cycle(8),
    cycle16: cycle(16),
    cycle32: cycle(32),
    changing: i => 'A(63,64)='+(i+1)+'/256;s=svd(A);'
}

async function compare(calls, program, count) {
    for (const call of calls) await call('run',setup(count))
    const raw = [[],[]]
    const checks = []
    for (let i=0;i<210;i++) {
        const code = program(i)
        for (const j of i%2 ? [0,1] : [1,0]) {
            const start = performance.now()
            await calls[j]('run',code)
            if (i>=10) raw[j].push(performance.now()-start)
        }
        // Check the whole workspace for the initial cycle and each block
        // outside the measured interval, including mutations of A.
        if (i<10 || (i+1)%50===10) {
            const [a,b] = await Promise.all(calls.map(async call => hash(await call('save',''))))
            assert.equal(a,b,'MAT differs at '+i)
            checks.push([i,a])
        }
    }
    for (const call of calls) assert.equal((await call('runtime')).engine,engine)
    const [old,current] = raw.map(summary)
    return {old,current,speedup:old.median/current.median,checks}
}

async function main() {
    const report = {unit:'ms',engine,node:process.version,workers:[before,after].map(f => hash(readFileSync(f))),cases:{}}
    for (const [name,program] of Object.entries(cases)) {
        const count=name.startsWith('cycle')?Number(name.slice(5)):5
        const result = await session(before,a=>session(after,b=>compare([a,b],program,count)))
        report.cases[name] = result
        console.error(name,result.old.median.toFixed(4),result.current.median.toFixed(4),result.speedup.toFixed(2)+'x')
    }
    console.log(JSON.stringify(report))
}
main().catch(e=>{ console.error(e); process.exitCode=1 })
