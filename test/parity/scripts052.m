device052 = struct('sensor',struct('gain',4,'samples',[1 2; 3 4]));
tuned052 = setfield(device052,'sensor','gain',7);
tuned052 = setfield(tuned052,'sensor','samples',{2,1},13);
nested052 = [getfield(tuned052,'sensor','gain'),getfield(tuned052,'sensor','samples',{2}),getfield(device052,'sensor','samples',{2})];
units052 = struct('gain',{2,4;6,8});
edited052 = setfield(units052,{1,2},'gain',10);
series052 = [getfield(edited052,'gain'),getfield(edited052,{3},'gain'),getfield(units052,{1,2},'gain')];
packed052 = setfield(tuned052,'sensor','labels',{'rpm','temp'});
tags052 = getfield(packed052,'sensor','labels');
cells052 = [numel(tags052),strlength(tags052{1}),strlength(tags052{2})];
flags052 = isfield(getfield(packed052,'sensor'),{'labels','noise';'gain','samples'}) + 0;
% Independent prime length and rectangular SVD, outside the timing scripts.
axis052 = 0:1008;
wave052 = cos(axis052/17) + 1i*sin(axis052/29);
bins052 = fft(wave052);
recover052 = ifft(bins052);
grid052 = 1:899;
sv052 = svd(reshape(cos(grid052.*grid052/7),31,29));
