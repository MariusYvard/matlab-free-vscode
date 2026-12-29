# Calcul scientifique et contrôles différentiels

Les [familles scientifiques](science-066.md) et le [programme de démonstration](../examples/science066.m) sont indépendants des bibliothèques binaires propriétaires. Le [script de référence](../test/parity/science066_cases.m) fixe également les variables d’entrée ci-dessous.

Le [workflow](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52516826499) a validé dans chaque mode CLI, WASM, natif et automatique les 412 sorties historiques (95 978 éléments), les 97 sorties du lot 066 (827 valeurs) et la grille de 40 expressions de 250 000 valeurs. Les mêmes entrées sont réutilisées pour chaque mode. La grille porte sur x = k / 262 144 avec k de 1 à 250 000. Plusieurs expressions sont liées et ces 10 millions de valeurs ne constituent pas autant de signatures. L'écart absolu maximal de la grille vaut 2.84217e-14. Les [expressions](../test/parity/grid066.txt) et [tolérances](../test/parity/differential066.py) sont versionnées.

## Rejeu Windows des références scientifiques

La dernière colonne donne le maximum de l’écart absolu sur les valeurs finies dans les trois modes testés avec les paquets extraits. Les contrôles portent aussi sur les dimensions et la classe. Les sorties multiples, usages hors domaine et erreurs non testés ne sont pas certifiés.

| Sortie | Appel | Dimensions | Classe | Erreur |
|---|---|---|---|---:|
| r01 | `toeplitz([1 2 3])` | 3 × 3 | double | 0 |
| r02 | `toeplitz([1;2;3],[1 4])` | 3 × 2 | double | 0 |
| r03 | `toeplitz([2 1+2i 3i])` | 3 × 3 | double | 0 |
| r04 | `hankel([2 5 7])` | 3 × 3 | double | 0 |
| r05 | `hankel([2;5;7],[7 0 2 4])` | 3 × 4 | double | 0 |
| r06 | `vander([1 2 3 6])` | 4 × 4 | double | 0 |
| r07 | `compan([2 7 -1 4])` | 3 × 3 | double | 0 |
| r08 | `magic(3)` | 3 × 3 | double | 0 |
| r09 | `magic(4)` | 4 × 4 | double | 0 |
| r10 | `magic(6)` | 6 × 6 | double | 0 |
| r11 | `invhilb(6)` | 6 × 6 | double | 0 |
| r12 | `hadamard(8)` | 8 × 8 | double | 0 |
| r13 | `wilkinson(5)` | 5 × 5 | double | 0 |
| r14 | `kron([1 3;5 7],[1i -2])` | 2 × 4 | double | 0 |
| r15 | `blkdiag([1 3],4,[1;2])` | 4 × 4 | double | 0 |
| r16 | `isdiag([1 0 0;0 2 0])` | 1 × 1 | logical | 0 |
| r17 | `issymmetric([0 2;-2 0],'skew')` | 1 × 1 | logical | 0 |
| r18 | `ishermitian([0 1i;1i 0])` | 1 × 1 | logical | 0 |
| r19 | `trace([1 2;7 8])` | 1 × 1 | double | 0 |
| r20 | `repmat([1 2;3 4],2,3)` | 4 × 6 | double | 0 |
| r21 | `repmat([1;2],[1 3 2])` | 2 × 3 × 2 | double | 0 |
| r22 | `repelem([1 2 3],[2 0 3])` | 1 × 5 | double | 0 |
| r23 | `repelem([1 2;3 4],[2 1],2)` | 3 × 4 | double | 0 |
| r24 | `poly([1 -2 4])` | 1 × 4 | double | 0 |
| r25 | `poly([1 2;3 4])` | 1 × 3 | double | 2.22e-16 |
| r26 | `polyfit(1:5,[1 5 9 2 8],2)` | 1 × 3 | double | 1.066e-14 |
| r27 | `sort(roots([1 -6 11 -6]))` | 3 × 1 | double | 1.243e-14 |
| r28 | `deconv([1 5 8 6],[1 2])` | 1 × 3 | double | 0 |
| r29 | `polyarea([0 2 2 0],[0 0 3 3])` | 1 × 1 | double | 0 |
| r30 | `polyarea([0 1 1;0 2 2],[0 0 1;0 0 3],2)` | 2 × 1 | double | 0 |
| r31 | `inpolygon([0 1 2 3],[0 1 1 0],[0 2 2 0],[0 0 3 3])` | 1 × 4 | logical | 0 |
| r32 | `cov(X)` | 3 × 3 | double | 0 |
| r33 | `cov(X,1)` | 3 × 3 | double | 0 |
| r34 | `cov([1 2 3],[2 3 7])` | 2 × 2 | double | 0 |
| r35 | `corrcoef(X)` | 3 × 3 | double | 1.11e-16 |
| r36 | `corrcoef([1 2 3],[2 3 7])` | 2 × 2 | double | 2.22e-16 |
| r37 | `corr(X,'Type','Spearman')` | 3 × 3 | double | 2.22e-16 |
| r38 | `corr(X,[1;3;2;4])` | 3 × 1 | double | 1.11e-16 |
| r39 | `tiedrank([2 1 2 4 NaN])` | 1 × 5 | double | 0 |
| r40 | `quantile(X,[0 0.25 0.5 0.75 1])` | 5 × 3 | double | 0 |
| r41 | `prctile(X,[10 50 80],2)` | 4 × 3 | double | 0 |
| r42 | `prctile([1 NaN 4 5 6],[0 20 60 100])` | 1 × 4 | double | 0 |
| r43 | `pdist(X)` | 1 × 6 | double | 0 |
| r44 | `pdist(X,'cityblock')` | 1 × 6 | double | 0 |
| r45 | `pdist(X,'chebychev')` | 1 × 6 | double | 0 |
| r46 | `pdist(X,'minkowski',3)` | 1 × 6 | double | 0 |
| r47 | `pdist(X,'cosine')` | 1 × 6 | double | 2.22e-16 |
| r48 | `pdist(X,'correlation')` | 1 × 6 | double | 6.661e-16 |
| r49 | `pdist(X,'hamming')` | 1 × 6 | double | 0 |
| r50 | `pdist([0 1 0;0 1 1;1 1 1],'jaccard')` | 1 × 3 | double | 0 |
| r51 | `pdist2(X,Y)` | 4 × 2 | double | 0 |
| r52 | `pdist2(X,Y,'squaredeuclidean')` | 4 × 2 | double | 0 |
| r53 | `pdist2(X,Y,'cosine')` | 4 × 2 | double | 1.11e-16 |
| r54 | `squareform(pdist(X))` | 4 × 4 | double | 0 |
| r55 | `squareform([0 2 1;2 0 4;1 4 0])` | 1 × 3 | double | 0 |
| r56 | `unwrap([0 2 4 -2 0])` | 1 × 5 | double | 0 |
| r57 | `unwrap([0 5 9;-6 4 2],[],2)` | 2 × 3 | double | 0 |
| r58 | `movprod(T,3)` | 1 × 6 | double | 0 |
| r59 | `movmedian(T,3)` | 1 × 6 | double | 0 |
| r60 | `movstd(T,3)` | 1 × 6 | double | 4.441e-16 |
| r61 | `movvar(T,3,1)` | 1 × 6 | double | 2.665e-15 |
| r62 | `movmedian(T,[2 0],'Endpoints','discard')` | 1 × 4 | double | 0 |
| r63 | `movmedian([1 NaN 2 4],3,'omitnan')` | 1 × 4 | double | 0 |
| r64 | `medfilt1(T,3)` | 1 × 6 | double | 0 |
| r65 | `medfilt1(T,3,[],2,'truncate')` | 1 × 6 | double | 0 |
| r66 | `repmat(single([1 2]),2,1)` | 2 × 2 | single | 0 |
| r67 | `movmedian(single(T),3)` | 1 × 6 | single | 0 |
| r68 | `vander(single([1 2 3]))` | 3 × 3 | single | 0 |
| r69 | `movvar(X,3,0,2)` | 4 × 3 | double | 1.776e-15 |
| r70 | `movprod(reshape(1:24,2,3,4),[1 0],3)` | 2 × 3 × 4 | double | 0 |
| r71 | `aryule(T,3)` | 1 × 4 | double | 0 |
| r72 | `aryule(X,2)` | 3 × 3 | double | 1.665e-16 |
| r73 | `arburg(T,2)` | 1 × 3 | double | 1.11e-16 |
| r74 | `lpc(T,3)` | 1 × 4 | double | 0 |
| r75 | `levinson(C,3)` | 1 × 4 | double | 0 |
| r76 | `levinson(C,2)` | 1 × 3 | double | 0 |
| r77 | `ac2poly(C)` | 1 × 4 | double | 0 |
| r78 | `ac2rc(C)` | 3 × 1 | double | 0 |
| r79 | `poly2rc([1 -0.75 0.125])` | 2 × 1 | double | 0 |
| r80 | `rc2poly([-0.5;0.25])` | 1 × 3 | double | 0 |
| r81 | `rc2ac([-0.5;0.25],2)` | 3 × 1 | double | 0 |
| r82 | `poly2ac([1 -0.75 0.125],1)` | 3 × 1 | double | 2.22e-16 |
| r83 | `stepz(B,A,12)` | 12 × 1 | double | 0 |
| r84 | `filtic(B,A,[2 1])` | 1 × 2 | double | 0 |
| r85 | `filtic(B,A,[2 1],[3 4])` | 1 × 2 | double | 0 |
| r86 | `sosfilt(S,T)` | 1 × 6 | double | 0 |
| r87 | `sosfilt(S,X)` | 4 × 3 | double | 8.882e-16 |
| r88 | `sosfilt(S,X,2)` | 4 × 3 | double | 8.882e-16 |
| r89 | `freqs([1 2],[1 3 2],[0.1;1;2;3])` | 4 × 1 | double | 2.225e-16 |
| r90 | `phasez(B,A,16)` | 16 × 1 | double | 3.331e-16 |
| r91 | `grpdelay(B,A,16)` | 16 × 1 | double | 2.887e-15 |
| r92 | `grpdelay(B,A,16,'whole')` | 16 × 1 | double | 1.332e-15 |
| r93 | `xcov(T',2,'biased')` | 5 × 1 | double | 4.441e-16 |
| r94 | `xcov(T',T',1,'unbiased')` | 3 × 1 | double | 4.441e-16 |
| r95 | `xcorr(T',2,'coeff')` | 5 × 1 | double | 0 |
| r96 | `xcorr(X,1,'biased')` | 3 × 9 | double | 8.882e-16 |
| r97 | `xcorr([1;2;3],[3;2;1],1)` | 3 × 1 | double | 8.882e-16 |
