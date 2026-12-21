% Independent lengths and alternating signs, independent of the timing scripts.
j055=1:315;
a055=fft(sin(j055/7)+1i*cos(j055/17));
j055=1:997;
b055=fft(cos(j055/23)-1i*sin(j055/19));
j055=1:1025;
c055=ifft(cos(j055/13)+1i*sin(j055/11));
j055=1:2048;
d055=fft(cos(j055/9)+1i*sin(j055/3));
