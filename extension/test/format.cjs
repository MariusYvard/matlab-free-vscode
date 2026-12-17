const test=require('node:test')
const assert=require('node:assert/strict')
const fs=require('node:fs')
const path=require('node:path')
module.exports=function(bundle){
    const {formatMatlab}=bundle('MatlabFormat')
    const options={tabSize:2,insertSpaces:true}
    function format(code,opt=options,...args){
        const lines=code.split('\n')
        for(const e of formatMatlab(lines,opt,...args))lines[e.line]=e.text
        return lines.join('\n')
    }
    test('MATLAB format: operators, literals, comments, commands and significant whitespace',()=>{
        for(const [source,expected] of [
            ['z=3.14e-2.*x.^2+-y;','z = 3.14e-2 .* x .^ 2 + -y;'],
            ['v=[x -y,x - y;1 +2, 1 + 2];','v = [x -y, x - y; 1 +2, 1 + 2];'],
            ["s='don''t % ...';r=A.'*A';% ok","s = 'don''t % ...'; r = A.' * A'; % ok"],
            ['c={"a""%b", -1;[1 2],+3};','c = {"a""%b", -1; [1 2], +3};'],
            ['f=@(u,v)-u+v; x=A(1:end-1,:);','f = @(u, v) -u + v; x = A(1:end - 1, :);'],
            ['if a>0, y=1;else,y=-2;end\nx=42;','if a > 0, y = 1; else, y = -2; end\nx = 42;'],
            ['a=1+... % notes\n2;','a = 1 + ... % notes\n  2;'],
            ["s=...\n'a=  b % 1';","s = ...\n  'a=  b % 1';"],
            ["y=2;\nA=[\ny=2;\n];","y = 2;\nA = [\n  y=2;\n];"],
            ['A=[1 -2\n3 -4];','A = [1 -2\n  3 -4];'],
            ['a=1:2:10; b=~a & a~=2;','a = 1:2:10; b = ~a & a ~= 2;'],
            ['function y=f(x)\ny=x;\nfunction z=g(x)\nz=x;', 'function y = f(x)\n  y = x;\nfunction z = g(x)\n  z = x;']
        ]){
            assert.equal(format(source),expected,source)
            assert.equal(format(expected),expected)
        }
        for(const raw of ['load  data-file.mat','!echo  hello;   hi','plot -red','%%  X',
            '%{\nx=1;  % raw\n%{\n  b\n%}\n%}',"s='unfinished","disp 'a  b'","a -b","cd ../folder"])
            assert.equal(format(raw),raw)
    })
    test('MATLAB format: class, nesting, case alignment, range context, cancellation',()=>{
        const formatted=['classdef C','  methods','    function y = f(x)','      arguments','        x double','      end',
            '      switch x','        case 0','          y = 1;','        otherwise','          try','            y = x;',
            '          catch err','            disp(err)','          end','      end','    end','  end','end']
        const input=formatted.map(s=>s.trimStart())
        assert.equal(format(input.join('\n')),formatted.join('\n'))
        assert.deepEqual(formatMatlab(input,{insertSpaces:false,tabSize:8},11,11),[{line:11,text:'\t'.repeat(6)+'y = x;'}])
        assert.deepEqual(formatMatlab(input,options,0,20,()=>true),[])
        assert.deepEqual(formatMatlab(Array(260).fill('if x'),options),[])
    })
    test('MATLAB format: all repository examples and parity scripts are stable in two passes',()=>{
        let count=0
        for(const folder of ['../examples','../test/parity']){
            for(const name of fs.readdirSync(folder,{recursive:true}).filter(p=>p.endsWith('.m'))){
                const code=fs.readFileSync(path.join(folder,name),'utf8').replace(/\r\n/g,'\n')
                const out=format(code)
                assert.equal(out.replace(/[ \t]/g,''),code.replace(/[ \t]/g,''),name)
                assert.equal(format(out),out,name)
                count++
            }
        }
        assert.ok(count>=40)
    })
    test('MATLAB format: execute both versions with the packaged worker',async t=>{
        const {RustSession}=bundle('RustSession')
        const source="A=[1 -2;3 +4];b=A'*A; disp(b)\nfor k=1:2\nif k==1\nv=-2;\nelse\nv=v+3;\nend\nend\ndisp(v)"
        async function run(code){
            const s=new RustSession()
            t.after(()=>s.dispose())
            return s.call('run',code)
        }
        const original=await run(source)
        assert.match(original.text,/1\n$/)
        assert.deepEqual(await run(format(source)),original)
    })
}
