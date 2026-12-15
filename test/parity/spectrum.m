t=0:63;
v=cos(2*pi*7*t/64)+0.4*sin(2*pi*11*t/64);
bins=fft(v);
reconstruction=ifft(bins);
b=[0.1 0.2 0.1];
a=[1 -0.5 0.25];
response=filter(b,a,v);
[transfer,frequencies]=freqz(b,a,128,1000);
[impulses,seconds]=impz(b,a,32,1000);

inputBank=[v;2*v+1i*v];
[bank,delays]=filter(b,a,inputBank,[],2);
[part,carry]=filter([2 1],[2 -1],v(1:20),0.125);
[tail,finalDelay]=filter([2 1],[2 -1],v(21:64),carry);
