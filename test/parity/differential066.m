function differential066
% Evaluate the same fixed expressions as the standalone Rust process.
expr = readlines('grid066.txt','EmptyLineRule','skip');
assert(numel(expr)==40);
x=(1:250000)/262144;
for first=1:5:numel(expr)
    data=struct;
    for k=first:first+4
        data.(sprintf('y%d',k))=eval(expr(k));
    end
    save(sprintf('grid066_%d.mat',first-1),'-struct','data','-v7');
end
end
