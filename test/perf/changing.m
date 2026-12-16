t=0:8191;
x=cos(2*pi*(37+pass/64)*t/8192)+0.4*sin(2*pi*(133+pass/31)*t/8192);
answer=fft(x);
