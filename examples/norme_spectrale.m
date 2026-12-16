% Contrôle du gain maximal d’une transformation rectangulaire.
k=1:600;
A=reshape(cos(k.^2/7),25,24);
s=svd(A);
gain=norm(A,2);
disp(abs(gain-s(1))<1e-10)
A(7,3)=A(7,3)-0.125;
gainModifie=norm(A);
disp([gain gainModifie])
plot(1:24,s)
title('Valeurs singulières avant modification')
