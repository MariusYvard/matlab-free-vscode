concat049 = strcmp(strcat('run   ','_','03  '),'run_03') + 0;
cells049 = strlength(strcat({'left ', 'R'}, {'a','bb'}));
[parts049, matches049] = strsplit('a,,,bb,c', ',');
fields049 = strlength(parts049);
runs049 = strlength(matches049);
raw049 = strlength(strsplit('a,,b,', ',', 'CollapseDelimiters', false));
ws049 = strlength(strsplit('one  two three'));
delims049 = strlength(strsplit('a=12;hello', {'=', ';'}));
