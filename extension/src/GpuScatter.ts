import { swatchRGB, type Series } from './Charts'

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

export interface ScatterCamera {
    w:number; h:number; cx:number; cy:number; unit:number; radius:number
    co:number; si:number; cp:number; sp:number; zScale:number
}
export interface GpuScatter {
    draw:(ctx:CanvasRenderingContext2D,camera:ScatterCamera)=>boolean
    dispose:()=>void
}

// Draw the point layer offscreen. The original canvas remains the focus,
// pointer and image export target, even after losing the WebGL context.
export function createGpuScatter(xyz:Series[],lost:()=>void):GpuScatter|undefined {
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
        for(const [type,source] of [[gl.VERTEX_SHADER,vertex],[gl.FRAGMENT_SHADER,fragment]] as const){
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
        const maxSize=gl.getParameter(gl.ALIASED_POINT_SIZE_RANGE)[1]
        const n=xyz[0].length
        const packed=new Float32Array(4*n),bytes=new Uint8Array(packed.buffer)
        for(let i=0;i<n;i++){
            packed[i*4]=xyz[0][i]
            packed[i*4+1]=xyz[1][i]
            packed[i*4+2]=xyz[2][i]
            bytes.set(swatchRGB[Math.round((xyz[2][i]+.5)*255)],16*i+12)
        }
        buffer=gl.createBuffer()
        if(!buffer)throw Error('buffer')
        gl.bindBuffer(gl.ARRAY_BUFFER,buffer)
        gl.bufferData(gl.ARRAY_BUFFER,packed,gl.STATIC_DRAW)
        gl.enableVertexAttribArray(0)
        gl.enableVertexAttribArray(1)
        gl.vertexAttribPointer(0,3,gl.FLOAT,false,16,0)
        gl.vertexAttribPointer(1,3,gl.UNSIGNED_BYTE,true,16,12)
        gl.enable(gl.DEPTH_TEST)
        gl.depthFunc(gl.LEQUAL)
        if(gl.getError()!==gl.NO_ERROR)throw Error('upload')
        const draw=(ctx:CanvasRenderingContext2D,{w,h,cx,cy,unit,radius,co,si,cp,sp,zScale}:ScatterCamera)=>{
            const {width,height}=ctx.canvas
            const size=2*radius*width/w
            if(gl.isContextLost()||size>maxSize||size<1)return false
            // Point sprites are clipped by their centre. Pad the viewport to
            // retain visible arcs when a marker straddles the canvas boundary.
            const pad=Math.ceil(4*width/w)+1
            if(canvas.width!==width+pad*2)canvas.width=width+pad*2
            if(canvas.height!==height+pad*2)canvas.height=height+pad*2
            if(gl.drawingBufferWidth!==canvas.width||gl.drawingBufferHeight!==canvas.height)return false
            const x=2*width/w/canvas.width,y=2*height/h/canvas.height
            gl.viewport(0,0,canvas.width,canvas.height)
            gl.clear(gl.COLOR_BUFFER_BIT|gl.DEPTH_BUFFER_BIT)
            gl.uniform4f(horizontal,x*co*unit,-x*si*unit,0,x*(cx-w/2))
            gl.uniform4f(vertical,y*sp*si*unit,y*sp*co*unit,y*cp*zScale*unit,y*(h/2-cy))
            gl.uniform3f(depth,cp*si,cp*co,-sp*zScale)
            gl.uniform1f(diameter,size)
            gl.drawArrays(gl.POINTS,0,n)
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
