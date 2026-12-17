import { swatchRGB, webglEligible, type Chart, type Series } from './Charts'

// One static buffer per opted-in scatter plot. Only the camera and marker
// diameter change on subsequent frames. The source and probe stay in doubles.
const vertex=`#version 300 es
layout(location=0) in vec3 position;
layout(location=1) in vec3 color;
uniform vec4 horizontal;
uniform vec4 vertical;
uniform vec3 depth;
uniform float diameter;
out vec3 tint;
void main(){
    vec4 p = vec4(position,1.0);
    gl_Position = vec4(dot(horizontal,p),dot(vertical,p),dot(depth,position),1.0);
    gl_PointSize = diameter;
    tint = color;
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

// One instance per grid cell. The triangle strip has a shared diagonal,
// but grid lines use only the four original edges. Position and depth use
// the same orthographic transform as the CPU probe.
const gridVertex=`#version 300 es
layout(location=0) in vec3 a;
layout(location=1) in vec3 b;
layout(location=2) in vec3 d;
layout(location=3) in vec3 e;
layout(location=4) in vec3 color;
layout(location=5) in vec2 corner;
uniform vec4 horizontal;
uniform vec4 vertical;
uniform vec3 depth;
out vec3 tint;
out vec2 uv;
void main(){
    int i=gl_VertexID;
    vec4 p=vec4(i==0?a:i==1?b:i==2?d:e,1.0);
    gl_Position=vec4(dot(horizontal,p),dot(vertical,p),dot(depth,p.xyz),1.0);
    uv=corner;
    tint=color;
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

function packCells(xyz:Series[],rows:number,cols:number){
    const data=new Float32Array(13*(rows-1)*(cols-1)+2),bytes=new Uint8Array(data.buffer)
    const z=xyz[2]
    let offset=0
    for(let j=0;j<cols-1;j++)for(let i=0;i<rows-1;i++){
        const k=i+j*rows
        for(let v=0;v<4;v++){
            const index=k+(v&1)+(v>>1)*rows
            data[offset++]=xyz[0][index]
            data[offset++]=xyz[1][index]
            data[offset++]=z[index]
        }
        const height=(z[k]+z[k+1]+z[k+rows+1]+z[k+rows])/4
        bytes.set(swatchRGB[Math.round((height+.5)*255)],4*offset++)
    }
    // WebGL requires an enabled per-vertex attribute for instanced draws.
    bytes.set([0,0,1,0,0,1,1,1],4*offset)
    return data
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
    const grid=model.kind!=='scatter3',mesh=model.kind==='mesh'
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
        for(const [type,source] of [[gl.VERTEX_SHADER,grid?gridVertex:vertex],[gl.FRAGMENT_SHADER,grid?gridFragment:fragment]] as const){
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
        if(grid)gl.uniform1i(gl.getUniformLocation(program,'mesh'),mesh?1:0)
        const maxSize=gl.getParameter(gl.ALIASED_POINT_SIZE_RANGE)[1]
        const n=xyz[0].length
        const packed=grid?packCells(xyz,model.rows!,model.cols!):new Float32Array(4*n)
        const bytes=new Uint8Array(packed.buffer)
        if(!grid)for(let i=0;i<n;i++){
            packed[i*4]=xyz[0][i]
            packed[i*4+1]=xyz[1][i]
            packed[i*4+2]=xyz[2][i]
            bytes.set(swatchRGB[Math.round((xyz[2][i]+.5)*255)],16*i+12)
        }
        buffer=gl.createBuffer()
        if(!buffer)throw Error('buffer')
        gl.bindBuffer(gl.ARRAY_BUFFER,buffer)
        gl.bufferData(gl.ARRAY_BUFFER,packed,gl.STATIC_DRAW)
        const corners=grid?4:1,stride=12*corners+4
        const cells=grid?(model.rows!-1)*(model.cols!-1):0
        for(let i=0;i<=corners;i++){
            gl.enableVertexAttribArray(i)
            gl.vertexAttribPointer(i,3,i===corners?gl.UNSIGNED_BYTE:gl.FLOAT,i===corners,stride,12*i)
            if(grid)gl.vertexAttribDivisor(i,1)
        }
        if(grid){
            gl.enableVertexAttribArray(5)
            gl.vertexAttribPointer(5,2,gl.UNSIGNED_BYTE,false,2,cells*stride)
        }
        gl.enable(gl.DEPTH_TEST)
        gl.depthFunc(gl.LEQUAL)
        if(gl.getError()!==gl.NO_ERROR)throw Error('upload')
        const draw=(ctx:CanvasRenderingContext2D,{w,h,cx,cy,unit,radius,co,si,cp,sp,zScale,paper}:CameraUniforms)=>{
            const {width,height}=ctx.canvas
            const size=2*radius*width/w
            if(gl.isContextLost()||(!grid&&(size>maxSize||size<1)))return false
            // Point sprites are clipped by their centre. Pad the viewport to
            // retain visible arcs when a marker straddles the canvas boundary.
            const pad=grid?0:Math.ceil(4*width/w)+1
            if(canvas.width!==width+pad*2)canvas.width=width+pad*2
            if(canvas.height!==height+pad*2)canvas.height=height+pad*2
            if(gl.drawingBufferWidth!==canvas.width||gl.drawingBufferHeight!==canvas.height)return false
            const x=2*width/w/canvas.width,y=2*height/h/canvas.height
            gl.viewport(0,0,canvas.width,canvas.height)
            gl.clear(gl.COLOR_BUFFER_BIT|gl.DEPTH_BUFFER_BIT)
            gl.uniform4f(horizontal,x*co*unit,-x*si*unit,0,x*(cx-w/2))
            gl.uniform4f(vertical,y*sp*si*unit,y*sp*co*unit,y*cp*zScale*unit,y*(h/2-cy))
            gl.uniform3f(depth,cp*si,cp*co,-sp*zScale)
            if(grid){
                if(mesh){
                    // Resolve the current VS Code theme with the Canvas parser.
                    ctx.fillStyle=paper
                    if(!/^#[a-f0-9]{6}$/i.test(ctx.fillStyle))return false
                    const rgb=parseInt(ctx.fillStyle.slice(1),16)
                    gl.uniform3f(background,(rgb>>16)/255,(rgb>>8&255)/255,(rgb&255)/255)
                }
                gl.uniform1f(density,width/w)
                gl.drawArraysInstanced(gl.TRIANGLE_STRIP,0,4,cells)
            }else{
                gl.uniform1f(diameter,size)
                gl.drawArrays(gl.POINTS,0,n)
            }
            if(gl.getError()!==gl.NO_ERROR||gl.isContextLost())return false
            ctx.drawImage(canvas,pad,pad,width,height,0,0,w,h)
            return true
        }
        return {draw,dispose}
    }catch{
        dispose()
        return
    }
}
