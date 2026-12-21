parts050 = split('a::beta:', ':');
split050 = strlength(parts050);
join050 = strcmp(strjoin(parts050,'/'),'a//beta/') + 0;
values050 = str2double({' 1.25 ','-3','2e2'});
label050 = strcmp(sprintf('%s %d = %.2f%%','Gain',2,1.25),'Gain 2 = 1.25%') + 0;
cell050 = strlength(join({'gain','dB'},'_'));
disp(values050)
disp(strjoin(parts050,'/'))
