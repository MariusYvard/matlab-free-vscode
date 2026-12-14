// Optional, requires the original Git history. Replays baseline MFV streams
// and reports intentional changes separately from exact matches.
const {execFileSync} = require('node:child_process')
const {buildSync,transformSync} = require('esbuild')
const assert = require('node:assert/strict')
const path = require('node:path')
function parser(source) {
    const mod = {}
    new Function('module','require','__dirname',source)(mod,require,path.resolve('out'))
    return mod.exports.MsgParser
}
const original = execFileSync('git',['show','2c12a1f:extension/src/MsgParser.ts'],{encoding:'utf8'})
const Old = parser(transformSync(original,{loader:'ts',format:'cjs'}).code)
const New = parser(buildSync({entryPoints:['src/MsgParser.ts'],platform:'node',bundle:true,write:false}).outputFiles[0].text)
function capture(Parser, chunks) {
    const p = new Parser()
    const result = {messages:[],text:''}
    p.on('mfv', m=>result.messages.push(m))
    p.on('text', t=>result.text+=t)
    chunks.forEach(chunk=>p.feed(chunk))
    return result
}
let same = 0, fixed = 0
for(const type of ['workspace','title','figure','surf','error']) {
    const msg = {type,text:'température °C',handle:2}
    const data = Buffer.from('ok\n__MFV__'+JSON.stringify(msg)+'__MFV__\nfin')
    for(let i=0;i<=data.length;i++){
        const parts = [data.subarray(0,i), data.subarray(i)]
        const before = capture(Old,parts)
        const after = capture(New,parts)
        assert.deepEqual(after,{messages:[msg],text:'ok\n\nfin'})
        if(require('node:util').isDeepStrictEqual(before,after)) same++
        else fixed++
    }
}
console.log({same,fixed})
assert.ok(fixed > 0)
