function accuracy073
% Save intermediate spectra independently of the acceptance grids.
% Two unrelated waveforms per length make rounding checks reproducible.
data=struct();
for n=[3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25 26 27 28 30 31 32 36 40 48 50 54 60 62 63 64]
    for j=1:2
        for kind={'single','double'}
            key=sprintf('t%d_%d_%s',n,j,kind{1});
            x=cast(mod((1:n)*17+31*j,23)-11,kind{1});
            x(j)=2^23+1;
            x(end)=-2^23;
            h=hilbert(x);
            f=fft(x);
            a=f;
            a(2:ceil(n/2))=2*a(2:ceil(n/2));
            a(floor(n/2)+2:end)=0;
            r=xcorr(x);
            s=xcorr(x,1);
            score=[];
            for m=2*n-1:2^nextpow2(2*n-1)
                u=fft(x,m);
                for power={u.*conj(u),abs(u).^2,real(u).^2+imag(u).^2}
                    v=ifft(power{1});
                    w=real(v([end-n+2:end 1:n]));
                    score(end+1,:)=[m nnz(r==w) max(abs(r-w)) nnz(s==w(n-1:n+1))];
                end
            end
            data.(key)=struct('x',x,'f',f,'h',h,'v',ifft(a),'r',r,'s',s,'score',score);
        end
    end
end
save('accuracy073.mat','-struct','data','-v7');
end
