// From the repository root. Measures edits only, no VS Code UI or file I/O.
const fs=require('node:fs'),path=require('node:path'),assert=require('node:assert/strict')
const {buildSync}=require('../extension/node_modules/esbuild')
const mod={}
new Function('module',buildSync({entryPoints:[process.argv[2]||path.resolve(__dirname,'../extension/src/MatlabFormat.ts')],platform:'node',bundle:true,write:false}).outputFiles[0].text)(mod)
const format=mod.exports.formatMatlab
const opt={tabSize:4,insertSpaces:true}
const report={node:process.version,platform:process.platform,unit:'ms',cases:{}}
const joined=dir=>fs.readdirSync(dir).filter(p=>p.endsWith('.m')).sort().flatMap(p=>fs.readFileSync(path.join(dir,p),'utf8').split(/\r?\n/))
const cases={examples:joined('examples'),parity:joined('test/parity'),generated:Array.from({length:2000},(_,i)=>
    ['if a>0','d'+i+'=A(:,2).*b+3;','else','d'+i+'=-1;','end']).flat()}
for(const [name,lines] of Object.entries(cases)){
    const expected=format(lines,opt)
    const result=lines.slice()
    for(const {text,line} of expected)result[line]=text
    assert.deepEqual(format(result,opt),[])
    assert.equal(result.join('\n').replace(/[ \t]/g,''),lines.join('\n').replace(/[ \t]/g,''))
    const raw=[]
    for(let i=0;i<36;i++){
        const start=performance.now(),edits=format(lines,opt),elapsed=performance.now()-start
        assert.deepEqual(edits,expected)
        if(i>=5)raw.push(elapsed)
    }
    const sorted=raw.slice().sort((a,b)=>a-b)
    report.cases[name]={lines:lines.length,edits:expected.length,raw,p50:sorted[15],p95:(sorted[28]+sorted[29])/2}
}
console.log(JSON.stringify(report))
