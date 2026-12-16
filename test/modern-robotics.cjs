// Optional external corpus. Only the reviewed upstream files may be evaluated.
const assert = require('node:assert/strict')
const fs = require('node:fs')
const path = require('node:path')
const { createHash } = require('node:crypto')
const { session } = require('./perf/worker.cjs')
const [dir, worker] = process.argv.slice(2)
if (!dir || !worker) throw Error('node test/modern-robotics.cjs <packages/MATLAB/mr> <worker.js>')

const blobs = {
    VecToso3: '4ce79b4907fb59d9a3a35f9b0f2f89f89a8c0371',
    so3ToVec: '21b9b169eb7b4dac63ae1964065a4c9e69c70a79',
    RotInv: '9e07a6698fb9dcd97c5f11e6dd930a36c6ff3899',
    TransInv: 'd153a606d8a7713e70fea6233017b309a4019c70',
    ScrewToAxis: 'fd4d7ce4699231c4ed03cc775c06988f91aa65cf',
    TransToRp: 'd4daac2bea14c3168661b477f7acd4f37d8c140e',
    RpToTrans: '4d3017a19e482f069792dc19ec8b9a53352f9284',
    Adjoint: 'ecb5c42809af38133733c645278addb668809573',
    Normalize: '9555187ffb677905b6f23387c67be073207c30ea'
}
const sources = {}
for (const [name, expected] of Object.entries(blobs)) {
    const source = fs.readFileSync(path.join(dir, name + '.m'), 'utf8').replace(/\r\n/g, '\n')
    const hash = createHash('sha1').update('blob ' + Buffer.byteLength(source) + '\0').update(source).digest('hex')
    assert.equal(hash, expected, 'Unexpected source for ' + name)
    sources[name] = source
}

// Independent inputs and residuals. Use an exact integer rotation to check the inverse and adjoint.
const R='[0,-1,0;1,0,0;0,0,1]', p='[2;-1;4]', T='[0,-1,0,2;1,0,0,-1;0,0,1,4;0,0,0,1]'
const cases={
'VecToso3':'v=VecToso3([2;-1;4]); disp(v-[0,-4,-1;4,0,-2;1,2,0])',
'so3ToVec':'v=so3ToVec([0,-4,-1;4,0,-2;1,2,0]); disp(v-'+p+')',
'RotInv':'v=RotInv('+R+');disp(v*'+R+'-eye(3))',
'TransInv':'v=TransInv('+T+');disp(v*'+T+'-eye(4))',
'ScrewToAxis':'v=ScrewToAxis([2;1;0],[0;0;1],5);disp(v-[0;0;1;1;-2;5])',
'TransToRp':'[r,b]=TransToRp('+T+');disp(r-'+R+');disp(b-'+p+')',
'RpToTrans':'v=RpToTrans('+R+','+p+');disp(v-'+T+')',
'Adjoint':'v=Adjoint('+T+');disp(v-[0,-1,0,0,0,0;1,0,0,0,0,0;0,0,1,0,0,0;-4,0,-1,0,-1,0;0,-4,-2,1,0,0;2,-1,0,0,0,1])',
'Normalize':'v=Normalize([0;3;4]); disp(v-[0;0.6;0.8])'}

const counts = {VecToso3:9, so3ToVec:3, RotInv:9, TransInv:16, ScrewToAxis:6,
    TransToRp:12, RpToTrans:16, Adjoint:36, Normalize:3}

async function run() {
    for (const wasm of [true, false]) {
        await session(worker, async call => {
            const engine = wasm ? 'wasm' : 'native'
            assert.equal((await call('runtime')).engine, engine)
            let passed = 0
            for (const [name, code] of Object.entries(cases)) {
                await call('run', 'clear')
                try {
                    const result = await call('project', JSON.stringify([code, sources]))
                    if (result.missing) throw Error('missing ' + result.missing)
                    const values = result.text.trim().split(/\s+/).map(Number)
                    assert.equal(values.length, counts[name])
                    assert.ok(values.every(x => Math.abs(x) <= 1e-12), result.text)
                    passed++
                } catch (error) {
                    console.error(engine, name, error.message)
                    process.exitCode = 1
                }
            }
            assert.equal((await call('runtime')).engine, engine)
            console.log(engine, passed + '/' + Object.keys(cases).length, 'Modern Robotics')
        }, {wasm})
    }
}
run().catch(error => { console.error(error); process.exitCode = 1 })
