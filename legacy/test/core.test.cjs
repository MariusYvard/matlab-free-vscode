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
