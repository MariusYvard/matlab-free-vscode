% Le motif apparaît à la ligne 5 et à la colonne 8 de la grille.
motif=[1 0 1;0 2 0];
scene=zeros(12,16);
scene(5:6,8:10)=motif;
score=filter2(motif,scene,'valid');
[ligne,colonne]=find(score==max(score(:)));
disp([ligne colonne])
subplot(2,2,1)
imagesc(scene)
title('Scène')
subplot(2,2,2)
imagesc(rot90(motif))
title('Motif tourné de 90 degrés')
subplot(2,2,3)
imagesc(score)
title('Positions valides')
subplot(2,2,4)
imagesc(xcorr2(scene,motif))
title('Corrélation complète')
