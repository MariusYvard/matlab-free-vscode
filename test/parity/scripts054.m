tags054 = ["rpm","";"old","<missing>"];
tags054(2,1) = missing;
mask054 = ismissing(tags054)+0;
same054 = (tags054==tags054)+0;
filled054 = fillmissing(tags054,'constant',"Hz");
transformed054 = strlength(upper(filled054)+"!");
values054 = [2 NaN 4];
numeric054 = [ismissing(values054)+0,fillmissing(values054,'constant',-1)];
clear tags054 filled054 values054;
