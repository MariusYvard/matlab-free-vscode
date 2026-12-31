// Extra controls for the changed full-range sine reduction in the SVD benchmark.
'use strict'
const assert = require('node:assert/strict')
const oracle = require('./singular072.json')

function values(frame, rows, cols) {
    const bytes = Buffer.from(frame)
    assert.equal(bytes.length, 80 + rows*cols*8)
    assert.equal(bytes.toString('ascii', 0, 4), 'MFM1')
    assert.deepEqual([4,8,12].map(i => bytes.readUInt32LE(i)), [rows,cols,1])
    return Array.from({length:rows*cols}, (_,i) => bytes.readDoubleLE(80 + 8*i))
}

module.exports = async function verify(sessions, frames) {
    const matrix = async (s,key) => (await s.call('getMatrix',key)).result
    const snapshots = [], inputs = []
    const errors = []
    for (const [i,s] of sessions.entries()) {
        const answer = values(frames[i],40,1)
        errors.push(Math.max(...answer.map((x,j) => {
            const delta = Math.abs(x-oracle.values[j])
            assert(delta <= 2e-12 + 2e-11*Math.abs(oracle.values[j]), 'MATLAB SVD #'+j)
            return delta
        })))
        inputs.push(await matrix(s,'M'))
        snapshots.push((await s.call('save','M')).result)
    }
    // Outside timed regions, swap input matrices between workers. Each spectrum
    // must agree byte for byte with the original worker on that exact input.
    for (const [i,s] of sessions.entries()) {
        await s.call('run','clear;')
        await s.call('load',snapshots[1-i])
        assert.deepEqual(await matrix(s,'M'),inputs[1-i])
        await s.call('run','answer=svd(M);')
        assert.deepEqual(await matrix(s,'answer'),frames[1-i])
    }
    const [a,b] = inputs.map(f => values(f,40,40))
    const changes = a.flatMap((x,i) => Object.is(x,b[i]) ? [] : [i+1])
    assert(changes.every(k => k*k>=2**20))
    return {oracle:oracle.sha256, errors, changes, swappedExact:true,
        originalExact:Buffer.from(frames[0]).equals(frames[1]),
        frames:frames.map(f => Buffer.from(f).toString('base64'))}
}
