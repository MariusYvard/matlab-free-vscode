% Preserve empty CSV fields without parsing quoted CSV syntax.
[columns, separators] = strsplit('A,,C,', ',', 'CollapseDelimiters', false);
disp(strlength(columns))
disp(strlength(separators))
names = strcat({'gain', 'offset'}, '_run');
disp(strcmp(names,'gain_run'))
