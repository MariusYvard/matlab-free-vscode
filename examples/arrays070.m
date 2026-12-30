% Empty pages, integer saturation, signal processing and QR
x=reshape(single(1:24),2,3,4);
d=diff(x,3,2);
assert(isequal(size(d),[2 0 4]));
adc=int16([-Inf -1.5 0 1.5 2^16]);
assert(isequal(double(adc),[-32768 -2 0 2 32767]));
t=(0:31)';
s=0.2*t+sin(t/3);
clean=detrend(s);
envelope=abs(hilbert(clean));
bounds=movmax(envelope,5);
A=[1 0;1 1;1 2;1 3];
coef=mldivide(A,[1;3;5;7]);
assert(norm(A*coef-[1;3;5;7])<1e-10);
disp(size(d));disp(adc);disp(coef);
subplot(2,1,1);plot(t,clean);title('Residual');
subplot(2,1,2);plot(t,bounds);title('Envelope maximum');
