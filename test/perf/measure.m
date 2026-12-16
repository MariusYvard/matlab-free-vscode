function measure
% Each script is repository-owned, deterministic and independent of the model archive.
names = {'matrix','large','power','fourier','filtering','singular','response','drift','sweep','solve','vector','changing','primefft','varysvd','rankpair'};
for i=1:numel(names)
    samples.(names{i}) = script_times(names{i});
end
load_system(fullfile('..','parity','mfv_decay.slx'));
cleanup = onCleanup(@() close_system('mfv_decay',0));
durations = zeros(1,36);
for i=1:36
    startTimer=tic;
    result=sim('mfv_decay','ReturnWorkspaceOutputs','on');
    durations(i)=1000*toc(startTimer);
end
samples.simulation=durations(6:end);
answer=result.get('recorded');
save('matlab-simulation.mat','answer','-v7');
fid = fopen('matlab.json','w');
fprintf(fid,'%s',jsonencode(samples));
fclose(fid);
end

function times=script_times(key)
sourceText = fileread([key '.m']);
durations = zeros(1,36);
for repeat=1:36
    pass=repeat;
    if any(strcmp(key,{'drift','sweep','solve','changing','primefft','varysvd','rankpair'}))
        current=sprintf('pass=%d;\n%s',pass,sourceText);
    else
        current=sourceText;
    end
    startTimer=tic;
    eval(current);
    durations(repeat)=1000*toc(startTimer);
end
times=durations(6:end);
save(['matlab-' key '.mat'],'answer','-v7');
end
