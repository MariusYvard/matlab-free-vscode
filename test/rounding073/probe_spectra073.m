function probe_spectra073
% Independent asymmetric inputs. Save intermediate levels to locate rounding.
samples=struct();
for n=[3:28 30 31 32 36 40 48 50 54 60 62 63 64]
    m=2*n;
    while ~all(ismember(factor(m),[2 3 5 7]))
        m=m+1;
    end
    for j=1:6
        for kind={'single','double'}
            key=sprintf('t%d_%d_%s',n,j,kind{1});
            x=cast(mod((1:n)*(2*j+13)+37*j,31)-15,kind{1});
            x(1+mod(j,n))=2^(5*j)-1;
            x(end)=-2^(5*j);
            f=fft(x,m);
            a=abs(f);
            p=a.^2;
            q=f.*conj(f);
            v=ifft(p);
            u=fft(x);
            h=u;
            h(2:ceil(n/2))=2*h(2:ceil(n/2));
            h(floor(n/2)+2:end)=0;
            r=xcorr(x);
            assert(isvector(r)&&numel(r)==2*n-1);
            samples.(key)=struct('x',x,'f',f,'a',a,'p',p,'q',q,'v',v,...
                'u',u,'h',hilbert(x),'analytic',ifft(h),'r',r,'s',xcorr(x,1));
        end
    end
end
planner=fftw('planner');
fprintf('FFT planner %s, %d controls\n',planner,numel(fieldnames(samples)));
save('probe_spectra073.mat','-struct','samples','-v7');
end
