function steady071
% Separate direct calls from dynamic evaluation, outside the historical grid.
report.release = version;
installed = ver;
report.products = {installed.Name};
report.unit = 'us';
for k=1:5
    [direct,a,b] = sample(k,false);
    [dynamic,u,v] = sample(k,true);
    assert(isequaln(a,u) && isequaln(b,v));
    report.cases(k).direct = direct;
    report.cases(k).dynamic = dynamic;
    save(sprintf('steady/reference%d.mat',k),'a','b','-v7');
end
f=fopen('steady/matlab.json','w');
fprintf(f,'%s',jsonencode(report));
fclose(f);
end

function [times,a,b]=sample(k,dynamic)
times=zeros(1,5500);
a=[]; b=[];
for i=1:5500
    odd=mod(i,2)==1;
    if dynamic
        name='b';
        if odd, name='a'; end
        switch k
            case 1, rhs='abs(-0.75)';
            case 2, rhs='sin([1 2;3 4])';
            case 3, rhs='sum(reshape(1:12,2,3,2),3)';
            case 4, rhs=sprintf('sin((1:64)+%d)',i);
            case 5, rhs=sprintf('sum(sin((1:4096)+%d))',i);
        end
        cmd=[name '=' rhs ';'];
        ticid=tic;
        eval(cmd);
    else
        switch k
            case 1
                ticid=tic;
                if odd, a=abs(-0.75); else, b=abs(-0.75); end
            case 2
                ticid=tic;
                if odd, a=sin([1 2;3 4]); else, b=sin([1 2;3 4]); end
            case 3
                ticid=tic;
                if odd, a=sum(reshape(1:12,2,3,2),3); else, b=sum(reshape(1:12,2,3,2),3); end
            case 4
                ticid=tic;
                if odd, a=sin((1:64)+i); else, b=sin((1:64)+i); end
            case 5
                ticid=tic;
                if odd, a=sum(sin((1:4096)+i)); else, b=sum(sin((1:4096)+i)); end
        end
    end
    times(i)=toc(ticid)*1e6;
end
end
