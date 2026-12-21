tags053 = ["rpm","in";"out","T"];
kinds053 = [ischar('rpm')+0,isstring("rpm")+0,ischar("rpm")+0,isstring(tags053)+0,isstring(tags053(1))+0,ischar(tags053{1})+0];
lengths053 = strlength(tags053);
matches053 = (upper(tags053) == "IN") + 0;
values053 = str2double(string({'12','34';'56','78'}));
% Export only the numeric oracles to the level-5 MAT comparison file.
clear tags053;
