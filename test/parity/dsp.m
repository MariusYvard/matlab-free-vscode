t=0:8191;
x=cos(2*pi*37*t/8192)+0.4*sin(2*pi*133*t/8192);
wide=fft(x);
back=ifft(wide,'symmetric');
packed=fft(1:256);
channels=[1 2; 3 4; 5 7; -2 5; 2 9];
analytic=hilbert(channels);
analyticPad=hilbert([2 -1 3 4],8);
analyticTrim=hilbert(channels,4);
mirror=ifft([4 1+2i 6 9; 6 3i 2 8],[],2,'symmetric');
field=reshape(1:20,4,5);
kernel=[2 1; -1 3];
whole=conv2(field,kernel);
center=conv2(field,kernel,'same');
inside=conv2(field,kernel,'valid');
separated=conv2([1; -1],[2 1],field,'same');
complexConv=conv2(field+1i*field,[1i 3 2]);
tiny=[1 2; 3 4]*[3 2; 1 4];

rectangularSvd=svd(reshape(sin(1:63),9,7));
lhs=reshape(1:221,17,13)+1i;
rhs=reshape(1:117,13,9)-2i;
complexProduct=lhs*rhs;

wideMatrix=sin([0;1;2;3] + 7*(0:6));
[wideU,wideS,wideV]=svd(wideMatrix);
wideRebuilt=wideU*wideS*wideV';

box=movmean(field,4,2);
trailing=movsum(channels,[2 0]);
validBox=movmean(field,[1 1],1,'Endpoints','discard');
complexBox=movsum(field+2i*field,3,2);
d2=diff(field,2,2);
d3=diff(channels,3,1);
tone=sin(0.01*(0:4095));
[biquad,ending]=filter([0.1 0.2 0.1],[1 -0.5 0.25],tone,[0.25; -0.5]);
