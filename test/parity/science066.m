function science066
science066_cases;
save('science066.mat','r*','-v7');
% Preserve observed orientations independently of documentation and of SciPy.
z1=filtic(B,A,[2;1]);
z2=filtic(B',A',[2 1]);
z3=filtic(B',A',[2;1],[3;4]);
save('orientation066.mat','z1','z2','z3','-v7');
end
