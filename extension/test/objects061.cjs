// Exercise the actual project resolver and RustSession with disk-backed
// source files, a small VS Code filesystem double and the packaged worker.
const path=require('node:path')
const fs=require('node:fs/promises')
const assert=require('node:assert/strict')
const [out,dest,version]=process.argv.slice(2)
class Uri{
    constructor(p){
        this.fsPath=p
        this.path=p.replaceAll('\\','/')
        this.scheme='file'
    }
    static joinPath(base,...parts){return new Uri(path.join(base.fsPath,...parts))}
    toString(){return this.path}
}
const fileType=entry=>entry.isSymbolicLink()?64:entry.isDirectory()?2:entry.isFile()?1:0
let root,folders=[]
const host={Uri,FileType:{File:1,Directory:2},workspace:{
    isTrusted:true,textDocuments:[],
    getWorkspaceFolder:()=>({uri:root}),
    getConfiguration:()=>({get:()=>folders}),
    fs:{
        async stat(uri){
            const entry=await fs.lstat(uri.fsPath)
            return {type:fileType(entry),size:entry.size}
        },
        readFile:uri=>fs.readFile(uri.fsPath),
        async readDirectory(uri){
            const entries=await fs.readdir(uri.fsPath,{withFileTypes:true})
            return entries.map(e=>[e.name,fileType(e)])
        }
    }
}}
function load(file){
    const code=require('esbuild').buildSync({entryPoints:[path.resolve(__dirname,'../src',file+'.ts')],
        platform:'node',bundle:true,external:['vscode'],write:false}).outputFiles[0].text
    const mod={exports:{}}
    new Function('module','require','__dirname',code)(mod,key=>key==='vscode'?host:require(key),path.resolve(out))
    return mod.exports
}
async function checkpoint064(session,projectResolver,mode){
    root=new Uri(path.resolve(__dirname,'../../examples/project062'))
    const file=Uri.joinPath(root,'main062.m')
    const run=source=>session.project(source,projectResolver(file))
    await run('h=lab062.Counter062(5);peer=lab062.Counter062(7);dead=lab062.Counter062(1);alias=h;h.Peer=peer;peer.Peer=h;allRefs=[alias peer dead];delete(dead);v=lab062.Sample062(3);samples=[v v];samples(2).Value=4;')
    // Resolve the class once for the long run. Every operation still executes
    // a distinct method call and its setter with the real project file.
    const source=await projectResolver(file).scoped('lab062.Counter062')
    assert.equal(source.key,'lab062.Counter062')
    const files={[source.key]:source.body}
    const extended=version==='065'
    const magic=extended?'MFVS0004':'MFVS0003'
    if(extended)await run('sp=sparse([1 8],[1 2],[3+4i -2],8,3); mask=sparse(logical([0 1;1 0])); mix={h sp mask single(1.25)};')
    const writes=1100
    for(let i=1;i<=writes;i++){
        const report=await session.call('project',JSON.stringify(['alias.add('+i+');',files]))
        assert.equal(report.missing,undefined)
    }
    const expected=5+writes*(writes+1)/2
    assert.equal(session.journal.entries[0].operation,'restoreCheckpoint')
    assert.equal(Buffer.from(session.journal.entries[0].data).subarray(0,8).toString(),magic)
    assert.ok(session.journal.entries.length<128)
    if(mode!=='auto')assert.equal((await session.runtime()).engine,mode)
    const snapshot=async()=>Buffer.from(await session.call('save','checkpoint-v2'))
    const before=await snapshot()
    assert.equal(before.subarray(0,8).toString(),magic)
    await assert.rejects(run('alias.add(1);peer.Amount=-1;'))
    await assert.rejects(run('delete(h);assert(false);'))
    assert.deepEqual(await snapshot(),before)
    await session.worker.terminate()
    assert.deepEqual(await snapshot(),before)
    assert.equal((await run('disp([peer.Peer.Amount allRefs(1).Amount isvalid(allRefs) samples.Value]);')).text,
        [expected,expected,1,1,0,3,4].join('\t')+'\n')
    await run('alias.add(2);fresh=lab062.Counter062(3);samples(2).Value=11;')
    await session.worker.terminate()
    assert.equal((await run('disp([h.Amount isvalid(dead) fresh~=dead v.Value samples.Value]);')).text,
        [expected+2,0,1,3,3,11].join('\t')+'\n')
    // Also cover the explicit session command path and an invalid frame.
    await session.call('run','clear;')
    await assert.rejects(session.call('restoreCheckpoint',before.subarray(0,before.length-1)),/MFV_INVALID_CHECKPOINT/)
    await session.call('restoreCheckpoint',before)
    await assert.rejects(run('disp(alias.Raw);'),/Accès interdit/)
    assert.equal((await run('result064=[h.Amount isvalid(dead) samples.Value];disp(result064);')).text,
        [expected,0,3,4].join('\t')+'\n')
    if(extended){
        await run("assert(issparse(sp)); assert(issparse(mask)); assert(isequal(full(sp),full(mix{2}))); assert(isa(mix{4},'single'));")
        await run('clear sp mask mix')
    }
    await run('clear h peer dead alias allRefs v samples')
    if(dest&&dest!=='-')await fs.writeFile(dest,await session.call('save'),{flag:'wx'})
    console.log('Restored project062 through',writes,'distinct handle writes and two worker restarts')
}
async function main(){
    const {projectResolver}=load('RustTools')
    const {RustSession}=load('RustSession')
    const mode=process.env.MFV_EXPECT||'wasm'
    RustSession.preferWasm=()=>mode==='wasm'
    RustSession.automatic=()=>mode==='auto'
    const session=new RustSession(true)
    try{
        if(version==='072'||version==='073'){
            root=new Uri(path.resolve(__dirname,'../../examples/project'+version))
            const file=Uri.joinPath(root,'main'+version+'.m')
            const resolve=projectResolver(file)
            const run=source=>session.project(source.replaceAll('072',version),projectResolver(file))
            const report=await session.project(await fs.readFile(file.fsPath,'utf8'),resolve)
            assert.equal(report.missing,undefined)
            assert.equal(resolve.locations.size,4)
            const result=report.text.trim().split(/\s+/).map(Number)
            assert.deepEqual(result,[3,8,15,3,15,31])
            if(dest!=='-')assert.deepEqual(result,(await fs.readFile(dest,'utf8')).trim().split(',').map(Number))
            await assert.rejects(run('disp(alias072.Calibration);'),/Accès interdit/)
            await assert.rejects(run('y072=alias072.record(20);sensor072.Count=8;'),/Accès interdit/)
            await session.worker.terminate()
            const resumed=await run('y072=alias072.record(4);disp([sensor072.Total sensor072.Count]);')
            assert.equal(resumed.text,'24\t4\n')
            let evolved
            if(version==='073'){
                // Simulate editing the parent on disk while preserving the original fixture.
                const read=host.workspace.fs.readFile
                host.workspace.fs.readFile=async uri=>{
                    const data=await read(uri)
                    if(path.basename(uri.fsPath)!=='Recorder073.m')return data
                    return Buffer.from(data.toString().replace('Count = 0','Count = 0\n        Offset = 7'))
                }
                try{
                    const changed=await run('disp([alias073.Offset sensor073.Total alias073.Count]);')
                    evolved=changed.text.trim().split(/\s+/).map(Number)
                    assert.deepEqual(evolved,[7,24,4])
                }finally{host.workspace.fs.readFile=read}
            }
            await session.call('run','clear;A=-1;')
            for(let i=1;i<=1100;i++)await session.call('run','x='+i+';')
            const info=await session.runtime()
            if(mode==='auto')assert.ok(info.last&&info.reason.startsWith('Auto'),JSON.stringify(info))
            else assert.equal(info.engine,mode)
            await session.worker.terminate()
            await session.call('run','assert(x==1100);assert(A==-1);')
            const proof={mode,evolved,engine:info.engine,result,sources:resolve.locations.size,restarts:2,writes:1100,
                resumed:resumed.text.trim().split(/\s+/).map(Number),matlab:dest!=='-'}
            if(dest!=='-')await fs.writeFile('classes'+version+'-'+mode+'.json',JSON.stringify(proof,null,2)+'\n')
            console.log(JSON.stringify(proof))
            return
        }
        if(version==='067'){
            root=new Uri(path.resolve(__dirname,'../../examples/project067'))
            const file=Uri.joinPath(root,'main067.m')
            const run=source=>session.project(source,projectResolver(file))
            const proof=await require('./runtime067.cjs').verify({
                session,mode,run,source:await fs.readFile(file.fsPath,'utf8'),reference:dest
            })
            if(dest!=='-')await fs.writeFile('runtime067-'+mode+'.json',JSON.stringify(proof,null,2)+'\n')
            console.log(JSON.stringify(proof))
            return
        }
        if(version==='0661'){
            root=new Uri(path.resolve(__dirname,'../../examples/project066'))
            const file=Uri.joinPath(root,'demoLimits066.m')
            const run=source=>session.project(source,projectResolver(file))
            const cases=await fs.readFile(path.resolve(__dirname,'../../test/parity/limits066.txt'),'utf8')
            const expected=(await fs.readFile(dest,'utf8')).trim().split(/\r?\n/)
            const rows=cases.trim().split(/\r?\n/)
            assert.equal(rows.length,expected.length)
            await run(await fs.readFile(file.fsPath,'utf8'))
            for(const [i,row] of rows.entries()){
                const expr=row.replace(' ','=')
                assert.match(expected[i],/^[01]$/)
                if(expected[i]==='1')await run('alias.'+expr+';')
                else {
                    await assert.rejects(run('alias.Gain=3; sensor.'+expr+';'),/refusée|incompatible/)
                    await run('assert(sensor.Gain==10);')
                }
                await run('sensor.Gain=10;')
            }
            await session.worker.terminate()
            await run('assert(alias.Gain==10);')
            assert.equal((await session.runtime()).engine,mode)
            console.log('MATLAB property outcomes matched',rows.length,mode)
            return
        }
        if(['064','065'].includes(version))await checkpoint064(session,projectResolver,mode)
        for(const v of ['064','065'].includes(version)?[]:['062','063'].includes(version)?[version]:['059','060','061']){
            root=new Uri(path.resolve(__dirname,'../../examples/project'+v))
            folders=v==='060'?JSON.parse(await fs.readFile(path.join(root.fsPath,'project060.code-workspace'),'utf8')).settings['matlabFree.sourceFolders']:[]
            const file=Uri.joinPath(root,'main'+v+'.m')
            const src=await fs.readFile(file.fsPath,'utf8')
            await session.call('run','clear;')
            const resolve=projectResolver(file)
            const report=await session.project(src,resolve)
            assert.equal(report.missing,undefined)
            if(v==='059'){
                assert.equal((await session.project('disp(meter.Reading)',projectResolver(file))).text.trim(),'8')
                await assert.rejects(session.project('disp(meter.Raw)',projectResolver(file)),/Accès interdit/)
            }
            if(v==='061'){
                assert.equal(report.text,'12\t20\t60\t10\t10\t32\n-10\t36\t80\t42\t2\n')
                assert.equal(resolve.locations.size,4)
                await fs.writeFile(dest,await session.call('save'),{flag:'wx'})
            }
            if(v==='062'){
                assert.equal(report.text,'3\t7\t5\t11\n3\t13\t5\t3\n15\t15\t15\t22\t15\n')
                assert.equal(resolve.locations.size,2)
                await fs.writeFile(dest,await session.call('save'),{flag:'wx'})
                const run=source=>session.project(source,projectResolver(file))
                await run('h=lab062.Counter062(5); alias=h; h.Peer=h;')
                await run('alias.add(3);')
                await assert.rejects(run('alias.add(5); h.Amount=-1;'))
                await assert.rejects(run('delete(h); assert(false);'))
                assert.equal((await run('disp(h.Amount);')).text,'8\n')
                // Force a real worker restart. Replay must restore the aliases
                // and the cycle, without failed or incomplete project calls.
                await session.worker.terminate()
                assert.equal((await run('alias.add(4); disp(h.Peer.Amount);')).text,'12\n')
                assert.equal((await run('delete(alias);disp(isvalid(h));')).text,'0\n')
                await session.worker.terminate()
                assert.equal((await run('disp(isvalid(h));')).text,'0\n')
            }
            if(v==='063'){
                assert.equal(report.text,'16\t29\t15\t55\n99\t3\t7\t5\t11\t88\n22\t21\t18\t25\n')
                assert.equal(resolve.locations.size,5)
                await fs.writeFile(dest,await session.call('save'),{flag:'wx'})
                const run=source=>session.project(source,projectResolver(file))
                await run('h=lab063.Channel063(3,2); t=[h lab063.Channel063(4,3)]; alias=t;')
                await run('t.batch(6,7); result=lab063.Calibration063.adjust(h,4);')
                await assert.rejects(run('t.batch(9,-1);'))
                await assert.rejects(run('t.batch(11,12);h.Offset=7;'),/Accès interdit/)
                await assert.rejects(run('delete(h);assert(false);'))
                assert.equal((await run('disp([alias.Value h.reading()]);')).text,'6\t7\t16\n')
                if(mode!=='auto'){
                    await session.call('run','counter063=0;')
                    for(let i=0;i<1100;i++)await session.call('run','counter063=counter063+1;')
                    assert.equal((await session.runtime()).engine,mode)
                }
                await session.worker.terminate()
                if(mode!=='auto')assert.equal((await session.call('run','disp(counter063)')).text,'1100\n')
                assert.equal((await run('alias.batch(8,9);disp([t.Value h.reading()]);')).text,'8\t9\t20\n')
            }
            console.log('Executed project'+v,'using',resolve.locations.size,'sources')
        }
        const info=await session.runtime()
        if(mode==='auto')assert.ok(info.last&&info.reason.startsWith('Auto'),JSON.stringify(info))
        else assert.equal(info.engine,mode)
    }finally{session.dispose()}
}
main().catch(e=>{console.error(e);process.exitCode=1})
