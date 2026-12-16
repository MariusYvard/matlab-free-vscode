t=0:996;
x=cos((t+pass)/11)+1i*sin(t*(pass+1)/50);
answer=fft(x);
