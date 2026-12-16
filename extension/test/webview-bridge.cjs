// Playwright serializes arguments separately from VS Code. Only this test
// adapter converts the bytes to a string, then recreates a browser buffer.
const assert=require('node:assert/strict')
module.exports=async(page,msg)=>{
    if(msg.type==='figures'){
        const {values,...meta}=msg
        assert.ok(values instanceof ArrayBuffer)
        assert.ok(meta.spec.every(p=>Number.isSafeInteger(p.x)&&Number.isSafeInteger(p.y)))
        assert.equal(meta.vars,undefined)
        assert.equal(meta.text,undefined)
        await page.evaluate(({meta,body})=>{
            const values=Uint8Array.from(atob(body),c=>c.charCodeAt(0)).buffer
            window.postMessage({...meta,values},'*',[values])
        },{meta,body:Buffer.from(values).toString('base64')})
        return true
    }
    if(msg.type!=='result'||msg.error)return page.evaluate(data=>window.postMessage(data,'*'),msg)
    const {frame,...meta}=msg
    assert.ok(frame instanceof ArrayBuffer)
    assert.equal(Buffer.from(frame).toString('ascii',0,4),'MFT1')
    assert.equal(meta.result,undefined)
    return page.evaluate(({meta,body})=>{
        const array=Uint8Array.from(atob(body),c=>c.charCodeAt(0))
        window.postMessage({...meta,frame:array.buffer},'*',[array.buffer])
    },{meta,body:Buffer.from(frame).toString('base64')})
}
