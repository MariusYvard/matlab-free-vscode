%% Inspect sensor readings by channel, then by decreasing amplitude
% Rows contain the channel, the amplitude and the sample number.
readings = [2 8 1; 1 4 2; 2 8 3; 1 9 4];
[ranked, sourceRows] = sortrows(readings, [1 -2]);
disp(ranked)
disp(sourceRows)

%% Check how many log files use the expected extension
files = {' RUN_01.CSV ', 'run_02.csv', 'notes.txt'};
normalized = lower(strtrim(files));
disp(sum(endsWith(normalized, '.csv')))
