const test = require('node:test')
const assert = require('node:assert/strict')
const { buildSync } = require('esbuild')
const { readFileSync } = require('node:fs')
const path = require('node:path')

function bundle(file) {
    const { outputFiles } = buildSync({
        entryPoints: ['src/' + file + '.ts'], platform: 'node', bundle: true, write: false
    })
    const mod = {}
    new Function('module','require','__dirname',outputFiles[0].text)(mod,require,path.resolve('out'))
    return mod.exports
}

test('worker: selection, plot, MAT import/export, error recovery', async t => {
    const { RustSession } = bundle('RustSession')
    const s = new RustSession()
    t.after(() => s.dispose())
    const { text, plots } = await s.call('run',readFileSync('../examples/signal.m'))
    assert.match(text,/residu =\n0/)
    assert.equal(plots[0].x.length,201)
    const bytes = await s.call('save')
    assert.ok(bytes instanceof Uint8Array)
    const [, empty] = await Promise.all([s.call('run','clear'),s.call('inspect',bytes)])
    assert.equal(empty.vars.length,0)
    await s.call('load',bytes)
    await assert.rejects(s.call('run','x=2; x(0)'),/Ligne 1/)
    await assert.rejects(s.call('extract',bytes),/MLX/)
    assert.equal((await s.call('run','disp(x)')).text,'2\n3\n')
})

test('MFV: every byte boundary including UTF-8 and marker splits', () => {
    const { MsgParser } = bundle('MsgParser')
    const data = Buffer.from('début__MFV__{"type":"title","text":"été"}__MFV__fin')
    for(let i=0;i<=data.length;i++){
        const parser=new MsgParser()
        const messages=[]
        let text=''
        parser.on('mfv',msg=>messages.push(msg))
        parser.on('text',part=>text+=part)
        parser.feed(data.subarray(0,i))
        parser.feed(data.subarray(i))
        assert.deepEqual(messages,[{type:'title',text:'été'}])
        assert.equal(text,'débutfin')
    }
})

test('project: sibling function, isolation, MAT types and complex FFT', async t => {
    const { RustSession } = bundle('RustSession')
    const s = new RustSession()
    t.after(() => s.dispose())
    const run = await s.project(readFileSync('../examples/measure.m','utf8'), async name => {
        assert.equal(name,'bandPower')
        return readFileSync('../examples/bandPower.m','utf8')
    })
    assert.match(run.text,/^2\n/)
    assert.equal(run.vars.find(v=>v.name==='record').class,'struct')
    assert.equal(run.vars.find(v=>v.name==='spectrum').class,'complex double')
    assert.ok(!run.vars.some(v=>v.name==='signal'))
    const saved = await s.call('save')
    await s.call('run','clear')
    await s.call('load',saved)
    assert.equal((await s.call('run','disp(-imag(record.channels{2}(2)))')).text,'2\n')
    await assert.rejects(s.project('energy=9; x=missing(3);',async ()=>'energy=4;'),/fonction attendu/)
    assert.equal((await s.call('run','disp(energy)')).text,'2\n')
    const local = await s.call('run',readFileSync('../examples/spectrum.m','utf8'))
    assert.match(local.text,/peak =\n5\n/)
    assert.ok(Math.abs(local.plots[0].y[5]-1)<1e-12)
})

test('filter: persistent closures, logical arrays and MAT flags', async t => {
    const { RustSession } = bundle('RustSession')
    const s = new RustSession()
    t.after(() => s.dispose())
    const run = await s.call('run', readFileSync('../examples/filter.m','utf8'))
    assert.match(run.text, /power =\n100\n/)
    assert.equal(run.vars.find(v=>v.name==='valid').class,'logical')
    const data = await s.call('save')
    await s.call('load',data)
    assert.equal((await s.call('run','disp(samples(valid))')).text, '3\t4\n')
    await s.call('run','a=2; f=@(x) a*x; a=3;')
    assert.equal((await s.call('run','disp(f(4))')).text, '8\n')
    await assert.rejects(s.call('save'), /clear/)
})
