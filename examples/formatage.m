%% Exercice de mise en forme
% Le retrait est volontairement irrégulier. Formater, puis comparer les résultats.
A=[1 -2;3 4];
B=A'*A;
s=0;
for k=1:2
if B(k,k)>0
s=s+B(k,k);
else
s=s-1;
end
end
disp(s) % Résultat attendu, 30
