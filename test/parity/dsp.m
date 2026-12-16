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

extremaInput=[7 1 4 2 -2; 4 -5 1 0 3; 5 5 -1 0 -7; 2 0 1 1 8];
low=movmin(extremaInput,3);
high=movmax(extremaInput,4,2);
trail=movmin(extremaInput,[2 0],1,'Endpoints','discard');
lead=movmax(extremaInput,[0 2],2,'Endpoints','discard');
withGap=[4 NaN -1 8 2];
cleanMin=movmin(withGap,3);
cleanMax=movmax(withGap,2,'omitnan');
P=[1 0.5;0 1];
forward=P^31;
backwards=P^-17;
unitPower=P^0;
rotated=[1i 1;0 -1i]^13;
bigA=reshape(sin(1:57599),239,241);
bigB=reshape(cos(1:53743),241,223);
largeProduct=bigA*bigB;

zeroPhase=filtfilt([0.25 0.5 0.25],1,cos((0:63)*0.1));
fftProbe=fft(sin(1:1024));

tileProduct=reshape(sin(1:640),32,20)*reshape(cos(1:560),20,28);
packedPower=(reshape(sin(1:1024),32,32)/8)^13;
pixels=mat2gray(reshape(1:48,6,8));
edgesImage=imfilter(pixels,[0 0 0;-1 0 1;0 0 0],'symmetric');
smoothImage=imgaussfilt(pixels,1);
medianImage=medfilt2(pixels,[3 3],'symmetric');
maskImage=imbinarize(pixels,0.5);
resizedImage=imresize(pixels,[4 5],'bilinear');
levelImage=graythresh([0 0 1 1]);
grayImage=rgb2gray(reshape((0:35)/35,3,4,3));
negativeImage=imcomplement(grayImage);
