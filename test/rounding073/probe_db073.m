function probe_db073
% Distinguish algorithmic rounding from precision of elementary log10.
fprintf('db implementation: %s\n',which('db'));
x=unique(single([0,2.^(-149:127),logspace(-45,38,1901),0.01:0.01:5,...
    1+(-100:100)*2^-24,realmin('single'),realmax('single')]));
power=db(x,'power');
voltage=db(x,'voltage');
v50=db(x,'voltage',50);
direct=10*log10(x);
pow2=pow2db(x);
powerDouble=db(double(x),'power');
parts=[db(x(x<1),'power') db(x(x>=1),'power')];
one=arrayfun(@(v) db(v,'power'),x);
special=single([0 -0 realmin('single') 1 realmax('single') Inf NaN]);
try, specialResult=db(special,'power'); catch e, specialResult=e.identifier; end
try, withLoad=db(single([0.5 2 4]),'power',50); catch e, withLoad=e.identifier; end
save('probe_db073.mat','x','power','voltage','v50','direct','pow2','powerDouble',...
    'parts','one','special','specialResult','withLoad','-v7');
fprintf('db control: %d values, %d changed as scalar, %d changed as two parts\n',...
    numel(x),nnz(~(power==one)),nnz(~(power==parts)));
end
