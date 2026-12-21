sensor051 = struct('gain',3,'offset',-2);
cal051 = setfield(sensor051,'gain',7);
cal051 = rmfield(cal051,'offset');
fields051 = [getfield(cal051,'gain'), sensor051.gain, isfield(cal051,'offset') + 0];
labels051 = {'pump:in','valve:out'};
prefix051 = strlength(extractBefore(labels051,':'));
suffix051 = strlength(extractAfter(labels051,':'));
types051 = [iscellstr(labels051)+0, iscellstr({1,'rpm'})+0, strlength(cellstr('rpm   '))];
