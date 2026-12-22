function fft060
% The CLI and packaged workers run exactly this same set of cases.
fft060_cases;
save('fft060.mat', 'row060', 'image060', 'padded060', 'pages060', ...
    'volume060', 'resized060', 'singleton060', 'rawPages060', 'rawVolume060', '-v7');
end
