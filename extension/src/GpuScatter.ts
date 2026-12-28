import { surfaceTone, webglEligible, type Chart, type Series } from './Charts'

// One byte indexes the same palette as Canvas. Group entries by four to
// stay below WebGL 2's minimum vertex uniform limit even on small devices.

const lookup=`
uniform highp uvec4 swatches[64];
vec3 rgb(uint index){
    uint c=swatches[index>>2u][index&3u];
    return vec3(c>>16u,(c>>8u)&255u,c&255u)/255.0;
}`
const vertex=`#version 300 es
${lookup}
layout(location=0) in vec3 position;
layout(location=1) in uint color;
uniform vec4 horizontal;
uniform vec4 vertical;
uniform vec3 depth;
uniform float diameter;
out vec3 tint;
void main(){
    vec4 p = vec4(position*0.5,1.0);
    gl_Position = vec4(dot(horizontal,p),dot(vertical,p),dot(depth,p.xyz),1.0);
    gl_PointSize = diameter;
    tint = rgb(color);
}`
const fragment=`#version 300 es
precision highp float;
in vec3 tint;
out vec4 pixel;
void main(){
    vec2 p = gl_PointCoord-vec2(0.5);
    if(dot(p,p)>0.25) discard;
    pixel = vec4(tint,1.0);
}`

// One visible instance per grid cell. The triangle strip has a shared diagonal,
// but grid lines use only the four original edges. Position and depth use
// the same orthographic transform as the CPU probe.
const gridVertex=(regular:boolean)=>`#version 300 es
${lookup}
layout(location=0) in vec3 a;
layout(location=1) in vec3 b;
layout(location=2) in vec3 d;
layout(location=3) in vec3 e;
layout(location=4) in uint color;
layout(location=5) in vec2 corner;
uniform ivec2 shape;
uniform vec4 horizontal;
uniform vec4 vertical;
uniform vec3 depth;
out vec3 tint;
out vec2 uv;
void main(){
    int i=gl_VertexID;
    int rows=shape.x;
    vec4 p=vec4((i==0?a:i==1?b:i==2?d:e)*0.5,1.0);
    ${regular?`// Each corner carries just the height in its first component.
    vec2 cell=vec2(gl_InstanceID/rows,gl_InstanceID%rows);
    // The first local coordinate increments the row (column-major storage).
    p.xyz=vec3((cell+corner.yx)/vec2(shape.yx-1)-0.5,p.x);`:''}
    // Four offset views share the same positions. Skip the strip at each
    // column boundary rather than joining the last row to the first.
    gl_Position=(gl_InstanceID+1)%rows==0?vec4(2.0,2.0,2.0,1.0):
        vec4(dot(horizontal,p),dot(vertical,p),dot(depth,p.xyz),1.0);
    uv=corner;
    tint=rgb(color);
}`
const gridFragment=`#version 300 es
precision highp float;
in vec3 tint;
in vec2 uv;
uniform vec3 paper;
uniform bool mesh;
uniform float density;
out vec4 pixel;
void main(){
    vec2 dx=dFdx(uv),dy=dFdy(uv);
    vec2 dist=min(uv,1.0-uv)/max(sqrt(dx*dx+dy*dy),vec2(0.000001));
    float edge=min(dist.x,dist.y);
    float coverage=clamp(0.5+(mesh?0.525:0.325)*density-edge,0.0,1.0);
    vec3 fill=mesh?paper:tint;
    vec3 line=mesh?tint:vec3(12.0,40.0,78.0)/255.0;
    pixel=vec4(mix(fill,line,coverage*(mesh?1.0:0.32)),1.0);
}`

// Only skip the two horizontal coordinates when every normalized point is
// on the increasing uniform grid. Reversed axes and deformed cells retain XYZ.
function uniformGrid([x,y]:Series[],rows:number,cols:number){
    const tolerance=16*Number.EPSILON
    for(let col=0;col<cols;col++){
        const u=col/(cols-1)-.5
        for(let row=0;row<rows;row++){
            const k=row+col*rows
            if(!(Math.abs(x[k]-u)<=tolerance&&Math.abs(y[k]-(row/(rows-1)-.5))<=tolerance))return false
        }
    }
    return true
}

// The camera consumes coordinates in [-0.5, 0.5]. SHORT normalized to
// [-1, 1] then halved in the vertex shader preserves both ends and zero.
// Only the GPU copy is quantized. The CPU probe retains the full doubles.
function packVertices([x,y,z]:Series[],rows:number,components:1|3){
    const n=x.length
    const stride=components*Int16Array.BYTES_PER_ELEMENT
    const bytes=new Uint8Array((stride+1)*n+(rows?8:0))
    const data=new Int16Array(bytes.buffer,0,n*components)
    const colors=bytes.subarray(stride*n,(stride+1)*n)
    for(let i=0;i<n;i++){
        if(!Number.isFinite(x[i]+y[i]+z[i]))throw Error('position')
        if(components===3){
            data[i*3]=Math.round(x[i]*65534)
            data[i*3+1]=Math.round(y[i]*65534)
        }
        data[(i+1)*components-1]=Math.round(z[i]*65534)
    }
    // Compute the palette index from the original doubles before rounding.
    if(rows){
        for(let start=0;start<n-rows;start+=rows){
            for(let k=start;k<start+rows-1;k++){
                const height=(z[k]+z[k+1]+z[k+rows+1]+z[k+rows])/4
                colors[k]=Math.round((height+.5)*255)
            }
        }
        // WebGL requires an enabled per-vertex attribute for instanced draws.
        bytes.set([0,0,1,0,0,1,1,1],(stride+1)*n)
    }else{
        for(let i=0;i<n;i++)colors[i]=Math.round((z[i]+.5)*255)
    }
    return {bytes,stride}
}

interface CameraUniforms {
    w:number; h:number; cx:number; cy:number; unit:number; radius:number
    co:number; si:number; cp:number; sp:number; zScale:number
    paper:string
}
export interface GpuLayer {
    draw:(ctx:CanvasRenderingContext2D,camera:CameraUniforms)=>boolean
    dispose:()=>void
}

// Draw the geometry offscreen. The original canvas remains the focus,
// pointer and image export target, even after losing the WebGL context.
export function createGpuLayer(model:Chart,xyz:Series[],lost:()=>void):GpuLayer|undefined {
    if(!webglEligible(model))return
    const grid=model.kind!=='scatter3'
    const canvas=document.createElement('canvas')
    let context:WebGL2RenderingContext|null
    try{context=canvas.getContext('webgl2',{alpha:true,antialias:false,depth:true})}
    catch{return}
    if(!context)return
    const gl=context
    let program:WebGLProgram|null=null,buffer:WebGLBuffer|null=null
    const dispose=()=>{
        canvas.removeEventListener('webglcontextlost',lost)
        if(gl.isContextLost())return
        gl.deleteBuffer(buffer)
        gl.deleteProgram(program)
        gl.getExtension('WEBGL_lose_context')?.loseContext()
    }
    try{
        canvas.addEventListener('webglcontextlost',lost)
        program=gl.createProgram()
        if(!program)throw Error('program')
        const rows=grid?model.rows!:0
        const regular=grid&&uniformGrid(xyz,rows,model.cols!)
        for(const [type,source] of [[gl.VERTEX_SHADER,grid?gridVertex(regular):vertex],[gl.FRAGMENT_SHADER,grid?gridFragment:fragment]] as const){
            const shader=gl.createShader(type)
            if(!shader)throw Error('shader')
            gl.shaderSource(shader,source)
            gl.compileShader(shader)
            gl.attachShader(program,shader)
            gl.deleteShader(shader)
        }
        gl.linkProgram(program)
        if(!gl.getProgramParameter(program,gl.LINK_STATUS)||!gl.getParameter(gl.DEPTH_BITS))throw Error('link')
        gl.useProgram(program)
        const horizontal=gl.getUniformLocation(program,'horizontal')
        const vertical=gl.getUniformLocation(program,'vertical')
        const depth=gl.getUniformLocation(program,'depth')
        const diameter=gl.getUniformLocation(program,'diameter')
        const density=gl.getUniformLocation(program,'density')
        const background=gl.getUniformLocation(program,'paper')
        const wireframe=grid?gl.getUniformLocation(program,'mesh'):null
        const maxSize=gl.getParameter(gl.ALIASED_POINT_SIZE_RANGE)[1]
        const n=xyz[0].length
        const components=regular?1:3
        const {bytes,stride}=packVertices(xyz,rows,components)
        const colors=gl.getUniformLocation(program,'swatches[0]')
        let current:ReturnType<typeof surfaceTone>|undefined
        buffer=gl.createBuffer()
        if(!buffer)throw Error('buffer')
        gl.bindBuffer(gl.ARRAY_BUFFER,buffer)
        gl.bufferData(gl.ARRAY_BUFFER,bytes,gl.STATIC_DRAW)
        const corners=grid?4:1
        for(let i=0;i<corners;i++){
            gl.enableVertexAttribArray(i)
            gl.vertexAttribPointer(i,components,gl.SHORT,true,stride,stride*((i&1)+(i>>1)*rows))
            if(grid)gl.vertexAttribDivisor(i,1)
        }
        gl.enableVertexAttribArray(corners)
        gl.vertexAttribIPointer(corners,1,gl.UNSIGNED_BYTE,1,stride*n)
        if(grid){
            gl.vertexAttribDivisor(corners,1)
            gl.uniform2i(gl.getUniformLocation(program,'shape'),rows,model.cols!)
            gl.enableVertexAttribArray(5)
            gl.vertexAttribPointer(5,2,gl.UNSIGNED_BYTE,false,2,(stride+1)*n)
        }
        gl.enable(gl.DEPTH_TEST)
        gl.depthFunc(gl.LEQUAL)
        if(gl.getError()!==gl.NO_ERROR)throw Error('upload')
        let validated=false
        const draw=(ctx:CanvasRenderingContext2D,{w,h,cx,cy,unit,radius,co,si,cp,sp,zScale,paper}:CameraUniforms)=>{
            const {width,height}=ctx.canvas
            const palette=surfaceTone(ctx.canvas.dataset?.tone)
            if(current!==palette){
                gl.uniform4uiv(colors,Uint32Array.from(palette.rgb,([r,g,b])=>r<<16|g<<8|b))
                current=palette
            }
            const size=2*radius*width/w
            if(gl.isContextLost()||(!grid&&(size>maxSize||size<1)))return false
            // Point sprites are clipped by their centre. Pad the viewport to
            // retain visible arcs when a marker straddles the canvas boundary.
            const pad=grid?0:Math.ceil(4*width/w)+1
            if(canvas.width!==width+pad*2){canvas.width=width+pad*2;validated=false}
            if(canvas.height!==height+pad*2){canvas.height=height+pad*2;validated=false}
            if(!validated){
                if(gl.drawingBufferWidth!==canvas.width||gl.drawingBufferHeight!==canvas.height)return false
                gl.viewport(0,0,canvas.width,canvas.height)
            }
            const x=2*width/w/canvas.width,y=2*height/h/canvas.height
            gl.clear(gl.COLOR_BUFFER_BIT|gl.DEPTH_BUFFER_BIT)
            gl.uniform4f(horizontal,x*co*unit,-x*si*unit,0,x*(cx-w/2))
            gl.uniform4f(vertical,y*sp*si*unit,y*sp*co*unit,y*cp*zScale*unit,y*(h/2-cy))
            gl.uniform3f(depth,cp*si,cp*co,-sp*zScale)
            if(grid){
                const mesh=ctx.canvas.dataset?.mesh===undefined?model.kind==='mesh':ctx.canvas.dataset.mesh==='true'
                gl.uniform1i(wireframe,mesh?1:0)
                if(mesh){
                    // Resolve the current VS Code theme with the Canvas parser.
                    ctx.fillStyle=paper
                    if(!/^#[a-f0-9]{6}$/i.test(ctx.fillStyle))return false
                    const rgb=parseInt(ctx.fillStyle.slice(1),16)
                    gl.uniform3f(background,(rgb>>16)/255,(rgb>>8&255)/255,(rgb&255)/255)
                }
                gl.uniform1f(density,width/w)
                gl.drawArraysInstanced(gl.TRIANGLE_STRIP,0,4,n-rows-1)
            }else{
                gl.uniform1f(diameter,size)
                gl.drawArrays(gl.POINTS,0,n)
            }
            // Validate a real draw after allocation or resize. Camera changes
            // only update uniforms, so avoid a blocking GPU round-trip per turn.
            if(!validated&&gl.getError()!==gl.NO_ERROR)return false
            if(gl.isContextLost())return false
            validated=true
            ctx.drawImage(canvas,pad,pad,width,height,0,0,w,h)
            return true
        }
        return {draw,dispose}
    }catch{
        dispose()
        return
    }
}
