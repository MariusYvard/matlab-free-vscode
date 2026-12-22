function interp060
% Run exactly the same script as the local CLI and packaged workers.
root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
run(fullfile(root,'examples','interpolation060.m'));
save('interp060.mat','pchip060','spline060','makima060','complex060', ...
    'backward060','linear060','nearest060','previous060','next060', ...
    'implicit060','column060','matrix060','quadratic060','-v7');
fprintf('Saved 13 MATLAB interp1 results\n');
end
