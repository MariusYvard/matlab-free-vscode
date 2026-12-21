t=0:2047;
x=sin(t/31)+1i*cos((t-pass)/5);
answer=fft(x);
