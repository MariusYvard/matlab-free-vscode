# Référence numérique 0.65 · 336 noms et 477 observations

Ces 477 observations renvoient à 464 lignes de script. Un appel peut produire plusieurs sorties, une mesure dérivée peut renseigner plusieurs opérations. Une observation ne représente donc pas une signature distincte. La comparaison porte sur les scripts passés dans [MATLAB R2025b](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52328662630) et rejoués dans les paquets [de cette révision](https://github.com/MariusYvard/matlab-free-vscode/commit/20e59d5fe348d8187284cf8b7295ac58b69d1384) sous Windows x64. La dernière colonne correspond à la sélection automatique du VSIX natif.

La forme et la classe sont celles du fichier de référence MATLAB. Les nombres indiquent le maximum de l’écart absolu sur les valeurs finies, en module pour les complexes. Pour les anciennes séries, les tolérances absolue et relative sont de 2 × 10⁻¹¹. Pour les séries 065, comparaison de la classe déclarée, des dimensions et de la nature réelle ou complexe, contrôle des positions non finies, tolérance relative 2 × 10⁻¹¹ en double ou 2 × 10⁻⁶ en single et absolue 3 × 10⁻¹², ramenée à zéro pour la petite queue normale r30 de library065 et la queue de Poisson r32 de toolbox065. Les [diagonales](../test/parity/diagonals065.py) sont également vérifiées à l’identique. Les mesures dérivées des objets ne vérifient pas leur représentation interne.

[Inventaire global](couverture-065.md) · [Calcul](calcul-065.md) · [Domaines numériques](numerique-065.md) · [Limites](compatibilite.md)

| Nom et documentation | Appel dans son script | Forme et type MATLAB | WASM | Natif | Auto |
|---|---|---|---:|---:|---:|
| [abs](https://www.mathworks.com/help/matlab/ref/double.abs.html) | [`abs([-3.4 0 2.8 2+3i])`](../test/parity/index062_cases.m#L3) | 1 × 4 double | 0 | 0 | 0 |
| [acos](https://www.mathworks.com/help/matlab/ref/double.acos.html) | [`acos([-0.8 -0.1 0 0.125 0.75])`](../test/parity/index062_cases.m#L42) | 1 × 5 double | 0 | 0 | 0 |
| [acosd](https://www.mathworks.com/help/matlab/ref/double.acosd.html) | [`acosd([-0.8 -0.1 0 0.125 0.75])`](../test/parity/index062_cases.m#L45) | 1 × 5 double | 1.4211e-14 | 1.4211e-14 | 1.4211e-14 |
| [acosh](https://www.mathworks.com/help/matlab/ref/double.acosh.html) | [`acosh([1 1.1 8])`](../test/parity/index062_cases.m#L62) | 1 × 3 double | 0 | 5.5511e-17 | 5.5511e-17 |
| [acot](https://www.mathworks.com/help/matlab/ref/double.acot.html) | [`acot([-4 -2 2 3])`](../test/parity/index062_cases.m#L54) | 1 × 4 double | 0 | 0 | 0 |
| [acotd](https://www.mathworks.com/help/matlab/ref/double.acotd.html) | [`acotd([-4 -2 2 3])`](../test/parity/index062_cases.m#L55) | 1 × 4 double | 0 | 0 | 0 |
| [acoth](https://www.mathworks.com/help/matlab/ref/double.acoth.html) | [`acoth([-4 -2 2 3])`](../test/parity/index062_cases.m#L56) | 1 × 4 double | 0 | 1.1102e-16 | 1.1102e-16 |
| [acsc](https://www.mathworks.com/help/matlab/ref/double.acsc.html) | [`acsc([-4 -2 2 3])`](../test/parity/index062_cases.m#L59) | 1 × 4 double | 0 | 0 | 0 |
| [acscd](https://www.mathworks.com/help/matlab/ref/double.acscd.html) | [`acscd([-4 -2 2 3])`](../test/parity/index062_cases.m#L60) | 1 × 4 double | 0 | 0 | 0 |
| [acsch](https://www.mathworks.com/help/matlab/ref/double.acsch.html) | [`acsch([-0.5 0.25 1])`](../test/parity/index062_cases.m#L66) | 1 × 3 double | 0 | 0 | 0 |
| [all](https://www.mathworks.com/help/matlab/ref/all.html) | [`all([0 1 2])`](../test/parity/index062_cases.m#L124) | 1 × 1 logical | 0 | 0 | 0 |
| [and](https://www.mathworks.com/help/matlab/ref/double.and.html) | [`and([1 2 4],[3 2 1])`](../test/parity/index062_cases.m#L90) | 1 × 3 logical | 0 | 0 | 0 |
| [angle](https://www.mathworks.com/help/matlab/ref/angle.html) | [`angle([-3.4 0 2.8 2+3i])`](../test/parity/index062_cases.m#L9) | 1 × 4 double | 0 | 0 | 0 |
| [any](https://www.mathworks.com/help/matlab/ref/any.html) | [`any([0 1 2])`](../test/parity/index062_cases.m#L125) | 1 × 1 logical | 0 | 0 | 0 |
| [area](https://www.mathworks.com/help/matlab/ref/polyshape.area.html) | [`area(P)`](../test/parity/library063_cases.m#L8) | 1 × 1 double | 0 | 0 | 0 |
| [area](https://www.mathworks.com/help/matlab/ref/polyshape.area.html) | [`area(R)`](../test/parity/library063_cases.m#L20) | 1 × 1 double | 0 | 0 | 0 |
| [area](https://www.mathworks.com/help/matlab/ref/polyshape.area.html) | [`area(P)`](../test/parity/library064_cases.m#L21) | 1 × 1 double | 0 | 0 | 0 |
| [area](https://www.mathworks.com/help/matlab/ref/polyshape.area.html) | [`area(translate(rotate(P,30),[10 20]))`](../test/parity/library064_cases.m#L27) | 1 × 1 double | 3.5527e-15 | 3.5527e-15 | 3.5527e-15 |
| [asec](https://www.mathworks.com/help/matlab/ref/double.asec.html) | [`asec([-4 -2 2 3])`](../test/parity/index062_cases.m#L57) | 1 × 4 double | 0 | 0 | 0 |
| [asecd](https://www.mathworks.com/help/matlab/ref/double.asecd.html) | [`asecd([-4 -2 2 3])`](../test/parity/index062_cases.m#L58) | 1 × 4 double | 1.4211e-14 | 1.4211e-14 | 1.4211e-14 |
| [asech](https://www.mathworks.com/help/matlab/ref/double.asech.html) | [`asech([0.125 0.5 1])`](../test/parity/index062_cases.m#L61) | 1 × 3 double | 0 | 0 | 0 |
| [asin](https://www.mathworks.com/help/matlab/ref/double.asin.html) | [`asin([-0.8 -0.1 0 0.125 0.75])`](../test/parity/index062_cases.m#L41) | 1 × 5 double | 0 | 0 | 0 |
| [asind](https://www.mathworks.com/help/matlab/ref/double.asind.html) | [`asind([-0.8 -0.1 0 0.125 0.75])`](../test/parity/index062_cases.m#L44) | 1 × 5 double | 7.1054e-15 | 7.1054e-15 | 7.1054e-15 |
| [asinh](https://www.mathworks.com/help/matlab/ref/double.asinh.html) | [`asinh([-0.8 -0.1 0 0.125 0.75])`](../test/parity/index062_cases.m#L34) | 1 × 5 double | 0 | 1.1102e-16 | 1.1102e-16 |
| [atan](https://www.mathworks.com/help/matlab/ref/double.atan.html) | [`atan([-0.8 -0.1 0 0.125 0.75])`](../test/parity/index062_cases.m#L33) | 1 × 5 double | 0 | 0 | 0 |
| [atan2](https://www.mathworks.com/help/matlab/ref/double.atan2.html) | [`atan2([2 3 5],[1 7 3])`](../test/parity/index062_cases.m#L97) | 1 × 3 double | 0 | 5.5511e-17 | 5.5511e-17 |
| [atan2d](https://www.mathworks.com/help/matlab/ref/double.atan2d.html) | [`atan2d([2 3 5],[1 7 3])`](../test/parity/index062_cases.m#L98) | 1 × 3 double | 7.1054e-15 | 7.1054e-15 | 7.1054e-15 |
| [atand](https://www.mathworks.com/help/matlab/ref/double.atand.html) | [`atand([-0.8 -0.1 0 0.125 0.75])`](../test/parity/index062_cases.m#L46) | 1 × 5 double | 0 | 0 | 0 |
| [atanh](https://www.mathworks.com/help/matlab/ref/double.atanh.html) | [`atanh([-0.8 -0.1 0 0.125 0.75])`](../test/parity/index062_cases.m#L43) | 1 × 5 double | 2.2204e-16 | 2.2204e-16 | 2.2204e-16 |
| [barthannwin](https://www.mathworks.com/help/signal/ref/barthannwin.html) | [`barthannwin(7)`](../test/parity/index062_cases.m#L202) | 7 × 1 double | 0 | 0 | 0 |
| [bartlett](https://www.mathworks.com/help/signal/ref/bartlett.html) | [`bartlett(7)`](../test/parity/index062_cases.m#L197) | 7 × 1 double | 1.1102e-16 | 1.1102e-16 | 1.1102e-16 |
| [besselh](https://www.mathworks.com/help/matlab/ref/besselh.html) | [`besselh(2,[0.25 1 4])`](../test/parity/library065_cases.m#L20) | 1 × 3 double complexe | 4.5183e-16 | 4.5183e-16 | 4.5183e-16 |
| [besselh](https://www.mathworks.com/help/matlab/ref/besselh.html) | [`besselh(0.5,2,[0.25 1 4],1)`](../test/parity/library065_cases.m#L21) | 1 × 3 double complexe | 4.6194e-16 | 4.6194e-16 | 4.6194e-16 |
| [besseli](https://www.mathworks.com/help/matlab/ref/besseli.html) | [`besseli(0,[0 0.5 4 25])`](../test/parity/library064_cases.m#L7) | 1 × 4 double | 6.6757e-06 | 6.6757e-06 | 6.6757e-06 |
| [besseli](https://www.mathworks.com/help/matlab/ref/besseli.html) | [`besseli(1.5,[0.125 3 50 1000],1)`](../test/parity/library064_cases.m#L8) | 1 × 4 double | 6.9389e-18 | 5.5511e-17 | 6.9389e-18 |
| [besseli](https://www.mathworks.com/help/matlab/ref/besseli.html) | [`besseli(2,[1+2i 2-3i 3+1i])`](../test/parity/library064_cases.m#L11) | 1 × 3 double complexe | 6.6613e-16 | 6.6613e-16 | 6.6613e-16 |
| [besseli](https://www.mathworks.com/help/matlab/ref/besseli.html) | [`besseli([0;1;2],-2)`](../test/parity/library064_cases.m#L28) | 3 × 1 double | 0 | 0 | 0 |
| [besseli](https://www.mathworks.com/help/matlab/ref/besseli.html) | [`besseli(-0.5,[0.25 1 4],1)`](../test/parity/library065_cases.m#L14) | 1 × 3 double | 1.9151e-15 | 1.9151e-15 | 1.9151e-15 |
| [besseli](https://www.mathworks.com/help/matlab/ref/besseli.html) | [`besseli(1.5,[-2 -1 -0.5])`](../test/parity/library065_cases.m#L56) | 1 × 3 double complexe | 2.0197e-16 | 2.0197e-16 | 2.0197e-16 |
| [besselj](https://www.mathworks.com/help/matlab/ref/besselj.html) | [`besselj(1,2)`](../test/parity/library063_cases.m#L4) | 1 × 1 double | 3.3307e-16 | 3.3307e-16 | 3.3307e-16 |
| [besselj](https://www.mathworks.com/help/matlab/ref/besselj.html) | [`besselj(3,[0 0.25 0.5 1 9])`](../test/parity/library063_cases.m#L27) | 1 × 5 double | 1.3878e-16 | 1.3878e-16 | 1.3878e-16 |
| [besselj](https://www.mathworks.com/help/matlab/ref/besselj.html) | [`besselj(0.5,[0.125 1 4 9])`](../test/parity/library064_cases.m#L9) | 1 × 4 double | 1.5807e-14 | 1.5807e-14 | 1.5807e-14 |
| [besselj](https://www.mathworks.com/help/matlab/ref/besselj.html) | [`besselj([0 1 2.25],[1+2i 2-3i 3+1i],1)`](../test/parity/library064_cases.m#L10) | 1 × 3 double complexe | 8.3555e-17 | 6.2063e-17 | 8.3555e-17 |
| [besselj](https://www.mathworks.com/help/matlab/ref/besselj.html) | [`besselj(1,[])`](../test/parity/library064_cases.m#L17) | 0 × 0 double | 0 | 0 | 0 |
| [besselj](https://www.mathworks.com/help/matlab/ref/besselj.html) | [`besselj(-1.5,[0.25 1 4])`](../test/parity/library065_cases.m#L15) | 1 × 3 double | 5.3291e-15 | 5.3291e-15 | 5.3291e-15 |
| [besselj](https://www.mathworks.com/help/matlab/ref/besselj.html) | [`besselj(0.5,[-2 -1 -0.5])`](../test/parity/library065_cases.m#L55) | 1 × 3 double complexe | 2.2251e-16 | 1.1326e-16 | 2.2251e-16 |
| [besselk](https://www.mathworks.com/help/matlab/ref/besselk.html) | [`besselk(1,[0.01 0.1 1 10])`](../test/parity/library065_cases.m#L18) | 1 × 4 double | 1.4211e-14 | 2.8422e-14 | 1.4211e-14 |
| [besselk](https://www.mathworks.com/help/matlab/ref/besselk.html) | [`besselk([0 0.5 1.5 3],1000,1)`](../test/parity/library065_cases.m#L19) | 1 × 4 double | 2.0817e-17 | 2.0817e-17 | 2.0817e-17 |
| [besselk](https://www.mathworks.com/help/matlab/ref/besselk.html) | [`besselk(1,[])`](../test/parity/library065_cases.m#L50) | 0 × 0 double | 0 | 0 | 0 |
| [bessely](https://www.mathworks.com/help/matlab/ref/bessely.html) | [`bessely(2,[0.25 0.5 1 9])`](../test/parity/library063_cases.m#L26) | 1 × 4 double | 8.8818e-16 | 8.8818e-16 | 8.8818e-16 |
| [bessely](https://www.mathworks.com/help/matlab/ref/bessely.html) | [`bessely(0.5,[0.25 1 4],1)`](../test/parity/library065_cases.m#L16) | 1 × 3 double | 4.4409e-16 | 4.4409e-16 | 4.4409e-16 |
| [bessely](https://www.mathworks.com/help/matlab/ref/bessely.html) | [`bessely(2,[-2 -1 -0.5])`](../test/parity/library065_cases.m#L17) | 1 × 3 double complexe | 8.8915e-16 | 8.8915e-16 | 8.8915e-16 |
| [beta](https://www.mathworks.com/help/matlab/ref/beta.html) | [`beta(1,2)`](../test/parity/library063_cases.m#L2) | 1 × 1 double | 0 | 0 | 0 |
| [beta](https://www.mathworks.com/help/matlab/ref/beta.html) | [`beta(reshape(1:8,2,2,2),1)`](../test/parity/library063_cases.m#L32) | 2 × 2 × 2 double | 2.498e-16 | 2.498e-16 | 2.498e-16 |
| [betacdf](https://www.mathworks.com/help/stats/betacdf.html) | [`betacdf([0.1 0.5 0.9],2,3,'upper')`](../test/parity/library065_cases.m#L48) | 1 × 3 double | 1.1102e-16 | 5.5511e-17 | 1.1102e-16 |
| [betainc](https://www.mathworks.com/help/matlab/ref/betainc.html) | [`betainc([0 0.1 0.5 0.9 1],2,5)`](../test/parity/library064_cases.m#L1) | 1 × 5 double | 0 | 0 | 0 |
| [betainc](https://www.mathworks.com/help/matlab/ref/betainc.html) | [`betainc(0.999,[0.25 1 4],[2 5 10],'upper')`](../test/parity/library064_cases.m#L2) | 1 × 3 double | 1.3235e-22 | 1.3235e-22 | 1.3235e-22 |
| [betainc](https://www.mathworks.com/help/matlab/ref/betainc.html) | [`betainc(reshape((1:8)./10,2,2,2),0.5,0.5)`](../test/parity/library064_cases.m#L15) | 2 × 2 × 2 double | 3.3307e-16 | 3.3307e-16 | 3.3307e-16 |
| [betainc](https://www.mathworks.com/help/matlab/ref/betainc.html) | [`betainc([],2,5)`](../test/parity/library064_cases.m#L30) | 0 × 0 double | 0 | 0 | 0 |
| [betainc](https://www.mathworks.com/help/matlab/ref/betainc.html) | [`betainc(single([0.1 0.5 0.9]),2,3)`](../test/parity/library065_cases.m#L13) | 1 × 3 single | 0 | 0 | 0 |
| [betaincinv](https://www.mathworks.com/help/matlab/ref/betaincinv.html) | [`betaincinv([0.001 0.5 0.999],2,5)`](../test/parity/library065_cases.m#L22) | 1 × 3 double | 5.5511e-17 | 5.5511e-17 | 5.5511e-17 |
| [betaincinv](https://www.mathworks.com/help/matlab/ref/betaincinv.html) | [`betaincinv([1e-10 0.1 0.9],0.5,3,'upper')`](../test/parity/library065_cases.m#L23) | 1 × 3 double | 6.1062e-16 | 6.1062e-16 | 6.1062e-16 |
| [betainv](https://www.mathworks.com/help/stats/betainv.html) | [`betainv([0.001 0.5 0.999],2,3)`](../test/parity/library065_cases.m#L49) | 1 × 3 double | 1.6653e-16 | 1.6653e-16 | 1.6653e-16 |
| [betaln](https://www.mathworks.com/help/matlab/ref/betaln.html) | [`betaln([0.5 1 5 100],[2 3 6 80])`](../test/parity/library063_cases.m#L25) | 1 × 4 double | 1.7764e-15 | 1.7764e-15 | 1.7764e-15 |
| [betapdf](https://www.mathworks.com/help/stats/betapdf.html) | [`betapdf([0.1 0.5 0.9],2,3)`](../test/parity/library065_cases.m#L47) | 1 × 3 double | 0 | 0 | 0 |
| [binocdf](https://www.mathworks.com/help/stats/binocdf.html) | [`binocdf([0 1 4 9],12,0.3,'upper')`](../test/parity/toolbox065_cases.m#L2) | 1 × 4 double | 7.2164e-16 | 7.2164e-16 | 7.2164e-16 |
| [binocdf](https://www.mathworks.com/help/stats/binocdf.html) | [`binocdf(2,[8 12 16],0.2)`](../test/parity/toolbox065_cases.m#L31) | 1 × 3 double | 1.6653e-15 | 2.2204e-16 | 1.6653e-15 |
| [binoinv](https://www.mathworks.com/help/stats/binoinv.html) | [`binoinv([0.025 0.37 0.95],12,0.3)`](../test/parity/toolbox065_cases.m#L3) | 1 × 3 double | 0 | 0 | 0 |
| [binopdf](https://www.mathworks.com/help/stats/binopdf.html) | [`binopdf([0 1 4 9],12,0.3)`](../test/parity/toolbox065_cases.m#L1) | 1 × 4 double | 1.1657e-15 | 1.0825e-15 | 1.1657e-15 |
| [binopdf](https://www.mathworks.com/help/stats/binopdf.html) | [`binopdf([0 1 2 3],3,1)`](../test/parity/toolbox065_cases.m#L39) | 1 × 4 double | 0 | 0 | 0 |
| [blackman](https://www.mathworks.com/help/signal/ref/blackman.html) | [`blackman(7)`](../test/parity/index062_cases.m#L198) | 7 × 1 double | 3.3307e-16 | 3.3307e-16 | 3.3307e-16 |
| [blackmanharris](https://www.mathworks.com/help/signal/ref/blackmanharris.html) | [`blackmanharris(7)`](../test/parity/index062_cases.m#L199) | 7 × 1 double | 0 | 0 | 0 |
| [bohmanwin](https://www.mathworks.com/help/signal/ref/bohmanwin.html) | [`bohmanwin(7)`](../test/parity/index062_cases.m#L203) | 7 × 1 double | 2.2204e-16 | 2.2204e-16 | 2.2204e-16 |
| [boundary](https://www.mathworks.com/help/matlab/ref/polyshape.boundary.html) | [`boundary(P) → r17`](../test/parity/library063_cases.m#L15) | 1 × 5 double | 0 | 0 | 0 |
| [boundingbox](https://www.mathworks.com/help/matlab/ref/polyshape.boundingbox.html) | [`boundingbox(P) · r13`](../test/parity/library063_cases.m#L13) | 1 × 2 double | 0 | 0 | 0 |
| [boundingbox](https://www.mathworks.com/help/matlab/ref/polyshape.boundingbox.html) | [`boundingbox(P) · r14`](../test/parity/library063_cases.m#L13) | 1 × 2 double | 0 | 0 | 0 |
| [boundingbox](https://www.mathworks.com/help/matlab/ref/polyshape.boundingbox.html) | [`boundingbox(P) · r27`](../test/parity/library064_cases.m#L26) | 1 × 2 double | 0 | 0 | 0 |
| [boundingbox](https://www.mathworks.com/help/matlab/ref/polyshape.boundingbox.html) | [`boundingbox(P) · r28`](../test/parity/library064_cases.m#L26) | 1 × 2 double | 0 | 0 | 0 |
| [cat](https://www.mathworks.com/help/matlab/ref/double.cat.html) | [`cat(2,[1;2],[3;4])`](../test/parity/index062_cases.m#L220) | 2 × 2 double | 0 | 0 | 0 |
| [cat](https://www.mathworks.com/help/matlab/ref/double.cat.html) | [`cat(1,[1 2;3 4],[5 6])`](../test/parity/index062_cases.m#L227) | 3 × 2 double | 0 | 0 | 0 |
| [cat](https://www.mathworks.com/help/matlab/ref/double.cat.html) | [`cat(2,reshape(1:8,2,2,2),reshape(9:16,2,2,2))`](../test/parity/index062_cases.m#L228) | 2 × 4 × 2 double | 0 | 0 | 0 |
| [cat](https://www.mathworks.com/help/matlab/ref/double.cat.html) | [`cat(4,reshape(1:8,2,2,2),reshape(9:16,2,2,2))`](../test/parity/index062_cases.m#L229) | 2 × 2 × 2 × 2 double | 0 | 0 | 0 |
| [cconv](https://www.mathworks.com/help/signal/ref/cconv.html) | [`cconv([1 2 3 4],[1 -1 2],3)`](../test/parity/toolbox065_cases.m#L66) | 1 × 3 double | 2.2204e-15 | 2.2204e-15 | 2.2204e-15 |
| [cconv](https://www.mathworks.com/help/signal/ref/cconv.html) | [`cconv([1;2;3],[1;2])`](../test/parity/toolbox065_cases.m#L67) | 4 × 1 double | 0 | 0 | 0 |
| [ceil](https://www.mathworks.com/help/matlab/ref/double.ceil.html) | [`ceil([-2.8 0 0.3 1.7])`](../test/parity/index062_cases.m#L11) | 1 × 4 double | 0 | 0 | 0 |
| [centroid](https://www.mathworks.com/help/matlab/ref/polyshape.centroid.html) | [`centroid(P) · r11`](../test/parity/library063_cases.m#L12) | 1 × 1 double | 5.5511e-17 | 5.5511e-17 | 5.5511e-17 |
| [centroid](https://www.mathworks.com/help/matlab/ref/polyshape.centroid.html) | [`centroid(P) · r12`](../test/parity/library063_cases.m#L12) | 1 × 1 double | 5.5511e-17 | 5.5511e-17 | 5.5511e-17 |
| [centroid](https://www.mathworks.com/help/matlab/ref/polyshape.centroid.html) | [`centroid(R) · r18`](../test/parity/library063_cases.m#L19) | 1 × 1 double | 0 | 0 | 0 |
| [centroid](https://www.mathworks.com/help/matlab/ref/polyshape.centroid.html) | [`centroid(R) · r19`](../test/parity/library063_cases.m#L19) | 1 × 1 double | 0 | 0 | 0 |
| [centroid](https://www.mathworks.com/help/matlab/ref/polyshape.centroid.html) | [`centroid(P) · r23`](../test/parity/library064_cases.m#L24) | 1 × 1 double | 4.4409e-16 | 4.4409e-16 | 4.4409e-16 |
| [centroid](https://www.mathworks.com/help/matlab/ref/polyshape.centroid.html) | [`centroid(P) · r24`](../test/parity/library064_cases.m#L24) | 1 × 1 double | 2.2204e-16 | 2.2204e-16 | 2.2204e-16 |
| [chebwin](https://www.mathworks.com/help/signal/ref/chebwin.html) | [`chebwin(9,65)`](../test/parity/toolbox065_cases.m#L68) | 9 × 1 double | 3.8164e-16 | 1.6653e-16 | 3.8164e-16 |
| [chebwin](https://www.mathworks.com/help/signal/ref/chebwin.html) | [`chebwin(12,80)`](../test/parity/toolbox065_cases.m#L69) | 12 × 1 double | 6.8175e-16 | 4.7184e-16 | 6.8175e-16 |
| [chi2cdf](https://www.mathworks.com/help/stats/chi2cdf.html) | [`chi2cdf([0.25 1 4],3,'upper')`](../test/parity/library065_cases.m#L39) | 1 × 3 double | 2.7756e-16 | 2.7756e-16 | 2.7756e-16 |
| [chi2inv](https://www.mathworks.com/help/stats/chi2inv.html) | [`chi2inv([0.001 0.5 0.999],3)`](../test/parity/library065_cases.m#L40) | 1 × 3 double | 3.5527e-15 | 3.5527e-15 | 3.5527e-15 |
| [chi2pdf](https://www.mathworks.com/help/stats/chi2pdf.html) | [`chi2pdf([0.25 1 4],3)`](../test/parity/library065_cases.m#L38) | 1 × 3 double | 2.7756e-17 | 2.7756e-17 | 2.7756e-17 |
| [chirp](https://www.mathworks.com/help/signal/ref/chirp.html) | [`chirp(t062,3,1,9)`](../test/parity/calcul062_cases.m#L47) | 1 × 17 double | 1.1102e-16 | 1.1102e-16 | 1.1102e-16 |
| [chirp](https://www.mathworks.com/help/signal/ref/chirp.html) | [`chirp(t062,6,2,13,'quadratic',30)`](../test/parity/calcul062_cases.m#L48) | 1 × 17 double | 6.1617e-15 | 6.2172e-15 | 6.2172e-15 |
| [chirp](https://www.mathworks.com/help/signal/ref/chirp.html) | [`chirp(t062,5,1,45,'logarithmic',45)`](../test/parity/calcul062_cases.m#L49) | 1 × 17 double | 2.6812e-14 | 1.2434e-14 | 1.2434e-14 |
| [chirp](https://www.mathworks.com/help/signal/ref/chirp.html) | [`chirp(t062,2,1,7,'linear',15,'complex')`](../test/parity/calcul062_cases.m#L50) | 1 × 17 double complexe | 3.3399e-15 | 3.3399e-15 | 3.3399e-15 |
| [circshift](https://www.mathworks.com/help/matlab/ref/circshift.html) | [`circshift([1 2 3],1)`](../test/parity/index062_cases.m#L223) | 1 × 3 double | 0 | 0 | 0 |
| [complex](https://www.mathworks.com/help/matlab/ref/complex.html) | [`complex([2 3 5],[1 7 3])`](../test/parity/index062_cases.m#L99) | 1 × 3 double complexe | 0 | 0 | 0 |
| [cond](https://www.mathworks.com/help/matlab/ref/cond.html) | [`cond([4 1;1 3])`](../test/parity/index062_cases.m#L149) | 1 × 1 double | 4.4409e-16 | 4.4409e-16 | 4.4409e-16 |
| [conj](https://www.mathworks.com/help/matlab/ref/conj.html) | [`conj([-3.4 0 2.8 2+3i])`](../test/parity/index062_cases.m#L6) | 1 × 4 double complexe | 0 | 0 | 0 |
| [conv](https://www.mathworks.com/help/matlab/ref/conv.html) | [`conv([2 1 1],[1 2 1])`](../test/parity/index062_cases.m#L193) | 1 × 5 double | 0 | 0 | 0 |
| [conv2](https://www.mathworks.com/help/matlab/ref/conv2.html) | [`conv2([1 2; 2 3],[1 2;3 1])`](../test/parity/index062_cases.m#L195) | 3 × 3 double | 0 | 0 | 0 |
| [convmtx](https://www.mathworks.com/help/signal/ref/convmtx.html) | [`convmtx(h062,4)`](../test/parity/calcul062_cases.m#L23) | 9 × 4 double | 0 | 0 | 0 |
| [convmtx](https://www.mathworks.com/help/signal/ref/convmtx.html) | [`convmtx([1 2i -4],6)`](../test/parity/calcul062_cases.m#L24) | 6 × 8 double complexe | 0 | 0 | 0 |
| [cos](https://www.mathworks.com/help/matlab/ref/double.cos.html) | [`cos([-0.8 -0.1 0 0.125 0.75])`](../test/parity/index062_cases.m#L38) | 1 × 5 double | 1.1102e-16 | 1.1102e-16 | 1.1102e-16 |
| [cosd](https://www.mathworks.com/help/matlab/ref/double.cosd.html) | [`cosd([-0.8 -0.1 0 0.125 0.75])`](../test/parity/index062_cases.m#L48) | 1 × 5 double | 0 | 0 | 0 |
| [cosh](https://www.mathworks.com/help/matlab/ref/double.cosh.html) | [`cosh([-0.8 -0.1 0 0.125 0.75])`](../test/parity/index062_cases.m#L36) | 1 × 5 double | 0 | 0 | 0 |
| [cospi](https://www.mathworks.com/help/matlab/ref/double.cospi.html) | [`cospi([-2 -1.5 -1 0 0.5 1 1.5 19.25])`](../test/parity/index062_cases.m#L53) | 1 × 8 double | 1.1102e-16 | 0 | 0 |
| [cot](https://www.mathworks.com/help/matlab/ref/double.cot.html) | [`cot([-0.5 0.25 1])`](../test/parity/index062_cases.m#L67) | 1 × 3 double | 0 | 0 | 0 |
| [cotd](https://www.mathworks.com/help/matlab/ref/double.cotd.html) | [`cotd([-60 -30 30 45 60])`](../test/parity/index062_cases.m#L70) | 1 × 5 double | 2.2204e-16 | 2.2204e-16 | 2.2204e-16 |
| [coth](https://www.mathworks.com/help/matlab/ref/double.coth.html) | [`coth([-0.5 0.25 1])`](../test/parity/index062_cases.m#L65) | 1 × 3 double | 0 | 0 | 0 |
| [cross](https://www.mathworks.com/help/matlab/ref/cross.html) | [`cross([1 2 3],[4 3 1])`](../test/parity/index062_cases.m#L219) | 1 × 3 double | 0 | 0 | 0 |
| [csc](https://www.mathworks.com/help/matlab/ref/double.csc.html) | [`csc([-0.5 0.25 1])`](../test/parity/index062_cases.m#L69) | 1 × 3 double | 0 | 0 | 0 |
| [cscd](https://www.mathworks.com/help/matlab/ref/double.cscd.html) | [`cscd([-60 -30 30 45 60])`](../test/parity/index062_cases.m#L72) | 1 × 5 double | 4.4409e-16 | 4.4409e-16 | 4.4409e-16 |
| [csch](https://www.mathworks.com/help/matlab/ref/double.csch.html) | [`csch([-0.5 0.25 1])`](../test/parity/index062_cases.m#L64) | 1 × 3 double | 0 | 0 | 0 |
| [ctranspose](https://www.mathworks.com/help/matlab/ref/double.ctranspose.html) | [`ctranspose([4 1;1 3])`](../test/parity/index062_cases.m#L140) | 2 × 2 double | 0 | 0 | 0 |
| [cummax](https://www.mathworks.com/help/matlab/ref/double.cummax.html) | [`cummax([1 4 2 7 9])`](../test/parity/index062_cases.m#L163) | 1 × 5 double | 0 | 0 | 0 |
| [cummin](https://www.mathworks.com/help/matlab/ref/double.cummin.html) | [`cummin([1 4 2 7 9])`](../test/parity/index062_cases.m#L164) | 1 × 5 double | 0 | 0 | 0 |
| [cumprod](https://www.mathworks.com/help/matlab/ref/double.cumprod.html) | [`cumprod([1 4 2 7 9])`](../test/parity/index062_cases.m#L166) | 1 × 5 double | 0 | 0 | 0 |
| [cumsum](https://www.mathworks.com/help/matlab/ref/double.cumsum.html) | [`cumsum([1 4 2 7 9])`](../test/parity/index062_cases.m#L165) | 1 × 5 double | 0 | 0 | 0 |
| [cumtrapz](https://www.mathworks.com/help/matlab/ref/cumtrapz.html) | [`cumtrapz([1 4 2 7 9])`](../test/parity/index062_cases.m#L170) | 1 × 5 double | 0 | 0 | 0 |
| [czt](https://www.mathworks.com/help/signal/ref/czt.html) | [`czt(samples062)`](../test/parity/calcul062_cases.m#L38) | 11 × 2 double complexe | 1.5766e-13 | 1.5471e-13 | 1.5471e-13 |
| [czt](https://www.mathworks.com/help/signal/ref/czt.html) | [`czt(samples062,5)`](../test/parity/calcul062_cases.m#L39) | 5 × 2 double complexe | 3.4123e-14 | 3.4491e-14 | 3.4491e-14 |
| [czt](https://www.mathworks.com/help/signal/ref/czt.html) | [`czt(samples062,15)`](../test/parity/calcul062_cases.m#L40) | 15 × 2 double complexe | 7.0153e-13 | 6.7247e-13 | 6.7247e-13 |
| [czt](https://www.mathworks.com/help/signal/ref/czt.html) | [`czt(samples062,7,0.94-0.21i,1.1+0.12i)`](../test/parity/calcul062_cases.m#L41) | 7 × 2 double complexe | 3.8264e-14 | 3.8264e-14 | 3.8264e-14 |
| [db2mag](https://www.mathworks.com/help/signal/ref/db2mag.html) | [`db2mag([1 2 3 4])`](../test/parity/index062_cases.m#L213) | 1 × 4 double | 0 | 0 | 0 |
| [db2pow](https://www.mathworks.com/help/signal/ref/db2pow.html) | [`db2pow([1 2 3 4])`](../test/parity/index062_cases.m#L215) | 1 × 4 double | 0 | 0 | 0 |
| [dct](https://www.mathworks.com/help/signal/ref/dct.html) | [`dct([1 4 2 7 9])`](../test/parity/index062_cases.m#L176) | 1 × 5 double | 1.7764e-15 | 1.7764e-15 | 1.7764e-15 |
| [dct2](https://www.mathworks.com/help/images/ref/dct2.html) | [`dct2([1 2;3 4])`](../test/parity/index062_cases.m#L182) | 2 × 2 double | 0 | 0 | 0 |
| [dctmtx](https://www.mathworks.com/help/images/ref/dctmtx.html) | [`dctmtx(7)`](../test/parity/index062_cases.m#L209) | 7 × 7 double | 9.992e-16 | 9.992e-16 | 9.992e-16 |
| [deal](https://www.mathworks.com/help/matlab/ref/deal.html) | [`deal(17,-4) · r34`](../test/parity/library063_cases.m#L33) | 1 × 1 double | 0 | 0 | 0 |
| [deal](https://www.mathworks.com/help/matlab/ref/deal.html) | [`deal(17,-4) · r35`](../test/parity/library063_cases.m#L33) | 1 × 1 double | 0 | 0 | 0 |
| [deg2rad](https://www.mathworks.com/help/matlab/ref/deg2rad.html) | [`deg2rad([0 0.1 1 90])`](../test/parity/index062_cases.m#L76) | 1 × 4 double | 0 | 0 | 0 |
| [det](https://www.mathworks.com/help/matlab/ref/det.html) | [`det([4 1;1 3])`](../test/parity/index062_cases.m#L146) | 1 × 1 double | 0 | 0 | 0 |
| [diag](https://www.mathworks.com/help/matlab/ref/diag.html) | [`diag([4 1;1 3])`](../test/parity/index062_cases.m#L136) | 2 × 1 double | 0 | 0 | 0 |
| [diff](https://www.mathworks.com/help/matlab/ref/double.diff.html) | [`diff([1 4 2 7 9])`](../test/parity/index062_cases.m#L168) | 1 × 4 double | 0 | 0 | 0 |
| [diric](https://www.mathworks.com/help/signal/ref/diric.html) | [`diric([0 0.2 1 2*pi 4*pi],4)`](../test/parity/toolbox065_cases.m#L63) | 1 × 5 double | 0 | 0 | 0 |
| [double](https://www.mathworks.com/help/matlab/ref/double.html) | [`double([0 1 2])`](../test/parity/index062_cases.m#L128) | 1 × 3 double | 0 | 0 | 0 |
| [double](https://www.mathworks.com/help/matlab/ref/double.html) | [`double(single(1/7))`](../test/parity/library065_cases.m#L5) | 1 × 1 double | 0 | 0 | 0 |
| [downsample](https://www.mathworks.com/help/signal/ref/downsample.html) | [`downsample(samples062,4,1)`](../test/parity/calcul062_cases.m#L26) | 3 × 2 double complexe | 0 | 0 | 0 |
| [downsample](https://www.mathworks.com/help/signal/ref/downsample.html) | [`downsample(upRow062,4,1)`](../test/parity/calcul062_cases.m#L28) | 1 × 3 double | 0 | 0 | 0 |
| [ellipke](https://www.mathworks.com/help/matlab/ref/ellipke.html) | [`ellipke(0.5)`](../test/parity/library063_cases.m#L6) | 1 × 1 double | 0 | 0 | 0 |
| [ellipke](https://www.mathworks.com/help/matlab/ref/ellipke.html) | [`ellipke([0 0.25 0.75 0.999]) · r30`](../test/parity/library063_cases.m#L30) | 1 × 4 double | 0 | 0 | 0 |
| [ellipke](https://www.mathworks.com/help/matlab/ref/ellipke.html) | [`ellipke([0 0.25 0.75 0.999]) · r31`](../test/parity/library063_cases.m#L30) | 1 × 4 double | 0 | 0 | 0 |
| [enbw](https://www.mathworks.com/help/signal/ref/enbw.html) | [`enbw([0 0.5 1 0.5 0])`](../test/parity/toolbox065_cases.m#L61) | 1 × 1 double | 4.4409e-16 | 4.4409e-16 | 4.4409e-16 |
| [enbw](https://www.mathworks.com/help/signal/ref/enbw.html) | [`enbw([0 0.5 1 0.5 0],8000)`](../test/parity/toolbox065_cases.m#L62) | 1 × 1 double | 9.0949e-13 | 9.0949e-13 | 9.0949e-13 |
| [eq](https://www.mathworks.com/help/matlab/ref/double.eq.html) | [`eq([1 2 4],[3 2 1])`](../test/parity/index062_cases.m#L84) | 1 × 3 logical | 0 | 0 | 0 |
| [erf](https://www.mathworks.com/help/matlab/ref/erf.html) | [`erf([-5 0 0.25 1 10])`](../test/parity/library063_cases.m#L22) | 1 × 5 double | 0 | 0 | 0 |
| [erfc](https://www.mathworks.com/help/matlab/ref/erfc.html) | [`erfc([-5 0 0.25 1 10])`](../test/parity/library063_cases.m#L23) | 1 × 5 double | 0 | 0 | 0 |
| [erfcinv](https://www.mathworks.com/help/matlab/ref/erfcinv.html) | [`erfcinv([1e-30 0.01 1 1.5 1.99])`](../test/parity/library065_cases.m#L27) | 1 × 5 double | 2.2204e-16 | 2.2204e-16 | 2.2204e-16 |
| [erfcinv](https://www.mathworks.com/help/matlab/ref/erfcinv.html) | [`erfcinv([0 2 NaN])`](../test/parity/library065_cases.m#L53) | 1 × 3 double | 0 | 0 | 0 |
| [erfcx](https://www.mathworks.com/help/matlab/ref/erfcx.html) | [`erfcx(1)`](../test/parity/library063_cases.m#L3) | 1 × 1 double | 5.5511e-17 | 0 | 5.5511e-17 |
| [erfcx](https://www.mathworks.com/help/matlab/ref/erfcx.html) | [`erfcx([-2 0 1 7 28 100])`](../test/parity/library063_cases.m#L24) | 1 × 6 double | 5.5511e-17 | 0 | 5.5511e-17 |
| [erfinv](https://www.mathworks.com/help/matlab/ref/erfinv.html) | [`erfinv([-0.95 -0.001 0 0.5 0.9])`](../test/parity/library065_cases.m#L26) | 1 × 5 double | 0 | 0 | 0 |
| [erfinv](https://www.mathworks.com/help/matlab/ref/erfinv.html) | [`erfinv([])`](../test/parity/library065_cases.m#L51) | 0 × 0 double | 0 | 0 | 0 |
| [evcdf](https://www.mathworks.com/help/stats/evcdf.html) | [`evcdf([0.1 0.5 2 4],1,2,'upper')`](../test/parity/toolbox065_cases.m#L26) | 1 × 4 double | 0 | 1.7347e-18 | 0 |
| [evcdf](https://www.mathworks.com/help/stats/evcdf.html) | [`evcdf([-1 0 1])`](../test/parity/toolbox065_cases.m#L38) | 1 × 3 double | 0 | 5.5511e-17 | 0 |
| [evinv](https://www.mathworks.com/help/stats/evinv.html) | [`evinv([0.025 0.37 0.95],1,2)`](../test/parity/toolbox065_cases.m#L27) | 1 × 3 double | 1.7764e-15 | 1.7764e-15 | 1.7764e-15 |
| [evpdf](https://www.mathworks.com/help/stats/evpdf.html) | [`evpdf([0.1 0.5 2 4],1,2)`](../test/parity/toolbox065_cases.m#L25) | 1 × 4 double | 0 | 2.7756e-17 | 0 |
| [exp](https://www.mathworks.com/help/matlab/ref/double.exp.html) | [`exp([-0.8 -0.1 0 0.125 0.75])`](../test/parity/index062_cases.m#L29) | 1 × 5 double | 0 | 0 | 0 |
| [expcdf](https://www.mathworks.com/help/stats/expcdf.html) | [`expcdf([0.25 1 4],2,'upper')`](../test/parity/library065_cases.m#L36) | 1 × 3 double | 0 | 0 | 0 |
| [expinv](https://www.mathworks.com/help/stats/expinv.html) | [`expinv([0.001 0.5 0.999],2)`](../test/parity/library065_cases.m#L37) | 1 × 3 double | 1.7347e-18 | 1.7347e-18 | 1.7347e-18 |
| [expm1](https://www.mathworks.com/help/matlab/ref/double.expm1.html) | [`expm1([-0.8 -0.1 0 0.125 0.75])`](../test/parity/index062_cases.m#L30) | 1 × 5 double | 0 | 0 | 0 |
| [expm1](https://www.mathworks.com/help/matlab/ref/double.expm1.html) | [`expm1([-1e-14 1e-15 0.01])`](../test/parity/index062_cases.m#L51) | 1 × 3 double | 0 | 1.9722e-31 | 1.9722e-31 |
| [exppdf](https://www.mathworks.com/help/stats/exppdf.html) | [`exppdf([-2 0 3],2)`](../test/parity/library065_cases.m#L35) | 1 × 3 double | 0 | 0 | 0 |
| [eye](https://www.mathworks.com/help/matlab/ref/eye.html) | [`eye(3)`](../test/parity/index062_cases.m#L131) | 3 × 3 double | 0 | 0 | 0 |
| [factorial](https://www.mathworks.com/help/matlab/ref/factorial.html) | [`factorial([0 1 4 9 15])`](../test/parity/index062_cases.m#L13) | 1 × 5 double | 0 | 0 | 0 |
| [false](https://www.mathworks.com/help/matlab/ref/false.html) | [`false(3)`](../test/parity/index062_cases.m#L130) | 3 × 3 logical | 0 | 0 | 0 |
| [fcdf](https://www.mathworks.com/help/stats/fcdf.html) | [`fcdf([0.1 0.5 2 4],3,8,'upper')`](../test/parity/toolbox065_cases.m#L29) | 1 × 4 double | 2.7756e-16 | 2.7756e-16 | 2.7756e-16 |
| [fcdf](https://www.mathworks.com/help/stats/fcdf.html) | [`fcdf([0.01 0.1 1 10],5,7)`](../test/parity/toolbox065_cases.m#L37) | 1 × 4 double | 2.2204e-16 | 1.1102e-16 | 2.2204e-16 |
| [fft](https://www.mathworks.com/help/matlab/ref/fft.html) | [`fft([1 4 2 7 9])`](../test/parity/index062_cases.m#L174) | 1 × 5 double complexe | 9.9301e-16 | 8.8818e-16 | 8.8818e-16 |
| [fft2](https://www.mathworks.com/help/matlab/ref/fft2.html) | [`fft2([1 2;3 4])`](../test/parity/index062_cases.m#L179) | 2 × 2 double | 0 | 0 | 0 |
| [fftfilt](https://www.mathworks.com/help/signal/ref/fftfilt.html) | [`fftfilt(h062,samples062,8)`](../test/parity/calcul062_cases.m#L32) | 11 × 2 double complexe | 7.7557e-15 | 7.4443e-15 | 7.4443e-15 |
| [fftfilt](https://www.mathworks.com/help/signal/ref/fftfilt.html) | [`fftfilt(filters062,samples062)`](../test/parity/calcul062_cases.m#L33) | 11 × 2 double complexe | 1.0658e-14 | 7.9441e-15 | 7.9441e-15 |
| [fftfilt](https://www.mathworks.com/help/signal/ref/fftfilt.html) | [`fftfilt(h062,(1:15)',5)`](../test/parity/calcul062_cases.m#L34) | 15 × 1 double | 0 | 3.5527e-15 | 3.5527e-15 |
| [fftn](https://www.mathworks.com/help/matlab/ref/fftn.html) | [`fftn([1 2;3 4])`](../test/parity/index062_cases.m#L180) | 2 × 2 double | 0 | 0 | 0 |
| [fftshift](https://www.mathworks.com/help/matlab/ref/fftshift.html) | [`fftshift([1 4 2 7 9])`](../test/parity/index062_cases.m#L172) | 1 × 5 double | 0 | 0 | 0 |
| [find](https://www.mathworks.com/help/matlab/ref/find.html) | [`find([1 0 2 3])`](../test/parity/index062_cases.m#L217) | 1 × 3 double | 0 | 0 | 0 |
| [finv](https://www.mathworks.com/help/stats/finv.html) | [`finv([0.025 0.37 0.95],3,8)`](../test/parity/toolbox065_cases.m#L30) | 1 × 3 double | 8.8818e-16 | 8.8818e-16 | 8.8818e-16 |
| [fix](https://www.mathworks.com/help/matlab/ref/double.fix.html) | [`fix([-3.4 0 2.8 2+3i])`](../test/parity/index062_cases.m#L1) | 1 × 4 double complexe | 0 | 0 | 0 |
| [fix](https://www.mathworks.com/help/matlab/ref/double.fix.html) | [`fix([1.2 -1.3])`](../test/parity/index062_cases.m#L196) | 1 × 2 double | 0 | 0 | 0 |
| [flattopwin](https://www.mathworks.com/help/signal/ref/flattopwin.html) | [`flattopwin(7)`](../test/parity/index062_cases.m#L200) | 7 × 1 double | 5.5511e-16 | 5.5511e-16 | 5.5511e-16 |
| [flip](https://www.mathworks.com/help/matlab/ref/flip.html) | [`flip([4 1;1 3])`](../test/parity/index062_cases.m#L141) | 2 × 2 double | 0 | 0 | 0 |
| [fliplr](https://www.mathworks.com/help/matlab/ref/fliplr.html) | [`fliplr([4 1;1 3])`](../test/parity/index062_cases.m#L142) | 2 × 2 double | 0 | 0 | 0 |
| [flipud](https://www.mathworks.com/help/matlab/ref/flipud.html) | [`flipud([4 1;1 3])`](../test/parity/index062_cases.m#L143) | 2 × 2 double | 0 | 0 | 0 |
| [floor](https://www.mathworks.com/help/matlab/ref/double.floor.html) | [`floor([-2.8 0 0.3 1.7])`](../test/parity/index062_cases.m#L10) | 1 × 4 double | 0 | 0 | 0 |
| [fpdf](https://www.mathworks.com/help/stats/fpdf.html) | [`fpdf([0.1 0.5 2 4],3,8)`](../test/parity/toolbox065_cases.m#L28) | 1 × 4 double | 5.5511e-16 | 5.5511e-16 | 5.5511e-16 |
| [full](https://www.mathworks.com/help/matlab/ref/full.html) | [`full(A)`](../test/parity/diagonals065_cases.m#L4) | 6 × 4 double | 0 | 0 | 0 |
| [full](https://www.mathworks.com/help/matlab/ref/full.html) | [`full(D)`](../test/parity/diagonals065_cases.m#L5) | 4 × 6 double | 0 | 0 | 0 |
| [full](https://www.mathworks.com/help/matlab/ref/full.html) | [`full(spdiags(2,0,D))`](../test/parity/diagonals065_cases.m#L8) | 4 × 6 double | 0 | 0 | 0 |
| [full](https://www.mathworks.com/help/matlab/ref/full.html) | [`full(spdiags(B+1i,[-1 0 1],4,4))`](../test/parity/diagonals065_cases.m#L9) | 4 × 4 double complexe | 0 | 0 | 0 |
| [gamcdf](https://www.mathworks.com/help/stats/gamcdf.html) | [`gamcdf([0.25 1 4],3,2,'upper')`](../test/parity/library065_cases.m#L45) | 1 × 3 double | 2.2204e-16 | 2.2204e-16 | 2.2204e-16 |
| [gaminv](https://www.mathworks.com/help/stats/gaminv.html) | [`gaminv([0.001 0.5 0.999],3,2)`](../test/parity/library065_cases.m#L46) | 1 × 3 double | 1.7764e-15 | 3.5527e-15 | 1.7764e-15 |
| [gamma](https://www.mathworks.com/help/matlab/ref/gamma.html) | [`gamma([-2.5 0.125 1 8])`](../test/parity/library063_cases.m#L21) | 1 × 4 double | 1.7764e-15 | 1.7764e-15 | 1.7764e-15 |
| [gamma](https://www.mathworks.com/help/matlab/ref/gamma.html) | [`gamma(reshape(1:8,2,2,2))`](../test/parity/library063_cases.m#L31) | 2 × 2 × 2 double | 0 | 0 | 0 |
| [gamma](https://www.mathworks.com/help/matlab/ref/gamma.html) | [`gamma([])`](../test/parity/library064_cases.m#L18) | 0 × 0 double | 0 | 0 | 0 |
| [gammainc](https://www.mathworks.com/help/matlab/ref/gammainc.html) | [`gammainc([0 0.125 1 10 50],2.5)`](../test/parity/library064_cases.m#L3) | 1 × 5 double | 2.1684e-19 | 2.1684e-19 | 2.1684e-19 |
| [gammainc](https://www.mathworks.com/help/matlab/ref/gammainc.html) | [`gammainc([0.125 1 10 50],2.5,'upper')`](../test/parity/library064_cases.m#L4) | 1 × 4 double | 2.1684e-19 | 2.1684e-19 | 2.1684e-19 |
| [gammainc](https://www.mathworks.com/help/matlab/ref/gammainc.html) | [`gammainc(0.125,[1 5 50],'scaledlower')`](../test/parity/library064_cases.m#L5) | 1 × 3 double | 2.2204e-16 | 2.2204e-16 | 2.2204e-16 |
| [gammainc](https://www.mathworks.com/help/matlab/ref/gammainc.html) | [`gammainc([1 50 1000],3,'scaledupper')`](../test/parity/library064_cases.m#L6) | 1 × 3 double | 7.1054e-15 | 7.1054e-15 | 7.1054e-15 |
| [gammainc](https://www.mathworks.com/help/matlab/ref/gammainc.html) | [`gammainc([],1)`](../test/parity/library064_cases.m#L16) | 0 × 0 double | 0 | 0 | 0 |
| [gammainc](https://www.mathworks.com/help/matlab/ref/gammainc.html) | [`gammainc([-2 -1 -0.5],3)`](../test/parity/library065_cases.m#L9) | 1 × 3 double complexe | 2.6645e-15 | 2.6645e-15 | 2.6645e-15 |
| [gammainc](https://www.mathworks.com/help/matlab/ref/gammainc.html) | [`gammainc([-2 -1 -0.5],3,'upper')`](../test/parity/library065_cases.m#L10) | 1 × 3 double complexe | 2.6645e-15 | 2.6645e-15 | 2.6645e-15 |
| [gammainc](https://www.mathworks.com/help/matlab/ref/gammainc.html) | [`gammainc([-2 -1 -0.5],3,'scaledlower')`](../test/parity/library065_cases.m#L11) | 1 × 3 double complexe | 3.3307e-16 | 3.3307e-16 | 3.3307e-16 |
| [gammainc](https://www.mathworks.com/help/matlab/ref/gammainc.html) | [`gammainc([-2 -1 -0.5],3,'scaledupper')`](../test/parity/library065_cases.m#L12) | 1 × 3 double complexe | 4.4409e-16 | 4.4409e-16 | 4.4409e-16 |
| [gammainc](https://www.mathworks.com/help/matlab/ref/gammainc.html) | [`gammainc([-2 -1 -0.5],1.5)`](../test/parity/library065_cases.m#L57) | 1 × 3 double complexe | 2.3076e-15 | 2.3076e-15 | 2.3076e-15 |
| [gammaincinv](https://www.mathworks.com/help/matlab/ref/gammaincinv.html) | [`gammaincinv([0.001 0.5 0.999],2)`](../test/parity/library065_cases.m#L24) | 1 × 3 double | 1.0658e-14 | 1.0658e-14 | 1.0658e-14 |
| [gammaincinv](https://www.mathworks.com/help/matlab/ref/gammaincinv.html) | [`gammaincinv([1e-12 0.1 0.9],0.5,'upper')`](../test/parity/library065_cases.m#L25) | 1 × 3 double | 3.5527e-15 | 3.5527e-15 | 3.5527e-15 |
| [gammaln](https://www.mathworks.com/help/matlab/ref/gammaln.html) | [`gammaln(1)`](../test/parity/library063_cases.m#L1) | 1 × 1 double | 0 | 0 | 0 |
| [gampdf](https://www.mathworks.com/help/stats/gampdf.html) | [`gampdf([0.25 1 4],3,2)`](../test/parity/library065_cases.m#L44) | 1 × 3 double | 6.9389e-18 | 6.9389e-18 | 6.9389e-18 |
| [gauspuls](https://www.mathworks.com/help/signal/ref/gauspuls.html) | [`gauspuls([-0.001 0 0.0005 0.001],1000,0.5,-6)`](../test/parity/toolbox065_cases.m#L64) | 1 × 4 double | 1.1102e-16 | 1.1102e-16 | 1.1102e-16 |
| [gauspuls](https://www.mathworks.com/help/signal/ref/gauspuls.html) | [`gauspuls('cutoff',1200,0.7,-6,-50)`](../test/parity/toolbox065_cases.m#L65) | 1 × 1 double | 0 | 0 | 0 |
| [ge](https://www.mathworks.com/help/matlab/ref/double.ge.html) | [`ge([1 2 4],[3 2 1])`](../test/parity/index062_cases.m#L87) | 1 × 3 logical | 0 | 0 | 0 |
| [geocdf](https://www.mathworks.com/help/stats/geocdf.html) | [`geocdf([0 1 4 9],0.3,'upper')`](../test/parity/toolbox065_cases.m#L11) | 1 × 4 double | 2.7756e-16 | 2.2204e-16 | 2.7756e-16 |
| [geoinv](https://www.mathworks.com/help/stats/geoinv.html) | [`geoinv([0.025 0.37 0.95],0.3)`](../test/parity/toolbox065_cases.m#L12) | 1 × 3 double | 0 | 0 | 0 |
| [geomean](https://www.mathworks.com/help/stats/geomean.html) | [`geomean([1 2 3 6 11])`](../test/parity/toolbox065_cases.m#L45) | 1 × 1 double | 0 | 0 | 0 |
| [geopdf](https://www.mathworks.com/help/stats/geopdf.html) | [`geopdf([0 1 4 9],0.3)`](../test/parity/toolbox065_cases.m#L10) | 1 × 4 double | 5.5511e-17 | 2.7756e-17 | 5.5511e-17 |
| [geopdf](https://www.mathworks.com/help/stats/geopdf.html) | [`geopdf([0 1 2],0.5)`](../test/parity/toolbox065_cases.m#L34) | 1 × 3 double | 2.7756e-17 | 2.7756e-17 | 2.7756e-17 |
| [goertzel](https://www.mathworks.com/help/signal/ref/goertzel.html) | [`goertzel(samples062)`](../test/parity/calcul062_cases.m#L35) | 11 × 2 double complexe | 9.1445e-14 | 8.2434e-14 | 8.2434e-14 |
| [goertzel](https://www.mathworks.com/help/signal/ref/goertzel.html) | [`goertzel(samples062,[1 4.25 8 10.1])`](../test/parity/calcul062_cases.m#L36) | 4 × 2 double complexe | 4.4551e-14 | 4.4551e-14 | 4.4551e-14 |
| [goertzel](https://www.mathworks.com/help/signal/ref/goertzel.html) | [`goertzel(x062,[1.3 2],2)`](../test/parity/calcul062_cases.m#L37) | 2 × 2 × 2 double complexe | 4.4409e-15 | 4.4409e-15 | 4.4409e-15 |
| [gradient](https://www.mathworks.com/help/matlab/ref/gradient.html) | [`gradient([1 4 2 7 9])`](../test/parity/index062_cases.m#L167) | 1 × 5 double | 0 | 0 | 0 |
| [gt](https://www.mathworks.com/help/matlab/ref/double.gt.html) | [`gt([1 2 4],[3 2 1])`](../test/parity/index062_cases.m#L88) | 1 × 3 logical | 0 | 0 | 0 |
| [hamming](https://www.mathworks.com/help/signal/ref/hamming.html) | [`hamming(7)`](../test/parity/index062_cases.m#L206) | 7 × 1 double | 3.3307e-16 | 3.3307e-16 | 3.3307e-16 |
| [hann](https://www.mathworks.com/help/signal/ref/hann.html) | [`hann(7)`](../test/parity/index062_cases.m#L207) | 7 × 1 double | 3.3307e-16 | 3.3307e-16 | 3.3307e-16 |
| [harmmean](https://www.mathworks.com/help/stats/harmmean.html) | [`harmmean([1 2 3 6 11])`](../test/parity/toolbox065_cases.m#L46) | 1 × 1 double | 0 | 0 | 0 |
| [hilb](https://www.mathworks.com/help/matlab/ref/hilb.html) | [`hilb(4)`](../test/parity/library063_cases.m#L28) | 4 × 4 double | 0 | 0 | 0 |
| [horzcat](https://www.mathworks.com/help/matlab/ref/double.horzcat.html) | [`horzcat([1;2],[3;4])`](../test/parity/index062_cases.m#L231) | 2 × 2 double | 0 | 0 | 0 |
| [hypot](https://www.mathworks.com/help/matlab/ref/hypot.html) | [`hypot([2 3 5],[1 7 3])`](../test/parity/index062_cases.m#L96) | 1 × 3 double | 0 | 0 | 0 |
| [idct](https://www.mathworks.com/help/signal/ref/idct.html) | [`idct([1 4 2 7 9])`](../test/parity/index062_cases.m#L177) | 1 × 5 double | 8.8818e-16 | 8.8818e-16 | 8.8818e-16 |
| [idct2](https://www.mathworks.com/help/images/ref/idct2.html) | [`idct2([1 2;3 4])`](../test/parity/index062_cases.m#L183) | 2 × 2 double | 8.8818e-16 | 8.8818e-16 | 8.8818e-16 |
| [ifft](https://www.mathworks.com/help/matlab/ref/ifft.html) | [`ifft([1 4 2 7 9])`](../test/parity/index062_cases.m#L175) | 1 × 5 double complexe | 2.4825e-16 | 2.2204e-16 | 2.2204e-16 |
| [ifft2](https://www.mathworks.com/help/matlab/ref/ifft2.html) | [`ifft2([1 2;3 4])`](../test/parity/index062_cases.m#L178) | 2 × 2 double | 0 | 0 | 0 |
| [ifftn](https://www.mathworks.com/help/matlab/ref/ifftn.html) | [`ifftn([1 2;3 4])`](../test/parity/index062_cases.m#L181) | 2 × 2 double | 0 | 0 | 0 |
| [ifftshift](https://www.mathworks.com/help/matlab/ref/ifftshift.html) | [`ifftshift([1 4 2 7 9])`](../test/parity/index062_cases.m#L173) | 1 × 5 double | 0 | 0 | 0 |
| [imag](https://www.mathworks.com/help/matlab/ref/imag.html) | [`imag([-3.4 0 2.8 2+3i])`](../test/parity/index062_cases.m#L8) | 1 × 4 double | 0 | 0 | 0 |
| [interpft](https://www.mathworks.com/help/matlab/ref/interpft.html) | [`interpft([1 2 3 4],8)`](../test/parity/index062_cases.m#L184) | 1 × 8 double | 0 | 2.2204e-16 | 2.2204e-16 |
| [inv](https://www.mathworks.com/help/matlab/ref/inv.html) | [`inv([4 1;1 3])`](../test/parity/index062_cases.m#L145) | 2 × 2 double | 0 | 0 | 0 |
| [iqr](https://www.mathworks.com/help/matlab/ref/iqr.html) | [`iqr([1 2 3 6 11])`](../test/parity/toolbox065_cases.m#L44) | 1 × 1 double | 0 | 0 | 0 |
| [iscell](https://www.mathworks.com/help/matlab/ref/iscell.html) | [`iscell([0 1 2])`](../test/parity/index062_cases.m#L106) | 1 × 1 logical | 0 | 0 | 0 |
| [ischar](https://www.mathworks.com/help/matlab/ref/ischar.html) | [`ischar([0 1 2])`](../test/parity/index062_cases.m#L108) | 1 × 1 logical | 0 | 0 | 0 |
| [iscolumn](https://www.mathworks.com/help/matlab/ref/double.iscolumn.html) | [`iscolumn([0 1 2])`](../test/parity/index062_cases.m#L118) | 1 × 1 logical | 0 | 0 | 0 |
| [isempty](https://www.mathworks.com/help/matlab/ref/double.isempty.html) | [`isempty([0 1 2])`](../test/parity/index062_cases.m#L104) | 1 × 1 logical | 0 | 0 | 0 |
| [isfinite](https://www.mathworks.com/help/matlab/ref/double.isfinite.html) | [`isfinite([0 1 2])`](../test/parity/index062_cases.m#L103) | 1 × 3 logical | 0 | 0 | 0 |
| [isinf](https://www.mathworks.com/help/matlab/ref/double.isinf.html) | [`isinf([0 1 2])`](../test/parity/index062_cases.m#L102) | 1 × 3 logical | 0 | 0 | 0 |
| [isinterior](https://www.mathworks.com/help/matlab/ref/polyshape.isinterior.html) | [`isinterior(P,[0;0.1;1],[0.2;0.3;1]) · r15`](../test/parity/library063_cases.m#L14) | 3 × 1 logical | 0 | 0 | 0 |
| [isinterior](https://www.mathworks.com/help/matlab/ref/polyshape.isinterior.html) | [`isinterior(P,[0;0.1;1],[0.2;0.3;1]) · r16`](../test/parity/library063_cases.m#L14) | 3 × 1 logical | 0 | 0 | 0 |
| [isinterior](https://www.mathworks.com/help/matlab/ref/polyshape.isinterior.html) | [`isinterior(P,[0 2 3 5 7 8.5],[1 2 2 2 1 0.5]) · r25`](../test/parity/library064_cases.m#L25) | 6 × 1 logical | 0 | 0 | 0 |
| [isinterior](https://www.mathworks.com/help/matlab/ref/polyshape.isinterior.html) | [`isinterior(P,[0 2 3 5 7 8.5],[1 2 2 2 1 0.5]) · r26`](../test/parity/library064_cases.m#L25) | 6 × 1 logical | 0 | 0 | 0 |
| [islogical](https://www.mathworks.com/help/matlab/ref/islogical.html) | [`islogical([0 1 2])`](../test/parity/index062_cases.m#L110) | 1 × 1 logical | 0 | 0 | 0 |
| [ismatrix](https://www.mathworks.com/help/matlab/ref/double.ismatrix.html) | [`ismatrix([0 1 2])`](../test/parity/index062_cases.m#L116) | 1 × 1 logical | 0 | 0 | 0 |
| [ismatrix](https://www.mathworks.com/help/matlab/ref/double.ismatrix.html) | [`ismatrix(reshape(1:8,2,2,2))`](../test/parity/index062_cases.m#L232) | 1 × 1 logical | 0 | 0 | 0 |
| [ismissing](https://www.mathworks.com/help/matlab/ref/ismissing.html) | [`ismissing([0 1 2])`](../test/parity/index062_cases.m#L100) | 1 × 3 logical | 0 | 0 | 0 |
| [isnan](https://www.mathworks.com/help/matlab/ref/double.isnan.html) | [`isnan([0 1 2])`](../test/parity/index062_cases.m#L101) | 1 × 3 logical | 0 | 0 | 0 |
| [isnumeric](https://www.mathworks.com/help/matlab/ref/isnumeric.html) | [`isnumeric([0 1 2])`](../test/parity/index062_cases.m#L111) | 1 × 1 logical | 0 | 0 | 0 |
| [isobject](https://www.mathworks.com/help/matlab/ref/isobject.html) | [`isobject([0 1 2])`](../test/parity/index062_cases.m#L113) | 1 × 1 logical | 0 | 0 | 0 |
| [isreal](https://www.mathworks.com/help/matlab/ref/double.isreal.html) | [`isreal([0 1 2])`](../test/parity/index062_cases.m#L112) | 1 × 1 logical | 0 | 0 | 0 |
| [isrow](https://www.mathworks.com/help/matlab/ref/double.isrow.html) | [`isrow([0 1 2])`](../test/parity/index062_cases.m#L117) | 1 × 1 logical | 0 | 0 | 0 |
| [isscalar](https://www.mathworks.com/help/matlab/ref/double.isscalar.html) | [`isscalar([0 1 2])`](../test/parity/index062_cases.m#L114) | 1 × 1 logical | 0 | 0 | 0 |
| [issparse](https://www.mathworks.com/help/matlab/ref/issparse.html) | [`issparse([0 1 2])`](../test/parity/index062_cases.m#L105) | 1 × 1 logical | 0 | 0 | 0 |
| [isstring](https://www.mathworks.com/help/matlab/ref/isstring.html) | [`isstring([0 1 2])`](../test/parity/index062_cases.m#L109) | 1 × 1 logical | 0 | 0 | 0 |
| [isstruct](https://www.mathworks.com/help/matlab/ref/isstruct.html) | [`isstruct([0 1 2])`](../test/parity/index062_cases.m#L107) | 1 × 1 logical | 0 | 0 | 0 |
| [istril](https://www.mathworks.com/help/matlab/ref/istril.html) | [`istril([4 1;1 3])`](../test/parity/index062_cases.m#L152) | 1 × 1 logical | 0 | 0 | 0 |
| [istriu](https://www.mathworks.com/help/matlab/ref/istriu.html) | [`istriu([4 1;1 3])`](../test/parity/index062_cases.m#L153) | 1 × 1 logical | 0 | 0 | 0 |
| [isvector](https://www.mathworks.com/help/matlab/ref/double.isvector.html) | [`isvector([0 1 2])`](../test/parity/index062_cases.m#L115) | 1 × 1 logical | 0 | 0 | 0 |
| [kaiser](https://www.mathworks.com/help/signal/ref/kaiser.html) | [`kaiser(9,3)`](../test/parity/index062_cases.m#L210) | 9 × 1 double | 7.7716e-16 | 7.7716e-16 | 7.7716e-16 |
| [kurtosis](https://www.mathworks.com/help/stats/kurtosis.html) | [`kurtosis([1 2 3 6 11])`](../test/parity/toolbox065_cases.m#L50) | 1 × 1 double | 4.4409e-16 | 4.4409e-16 | 4.4409e-16 |
| [kurtosis](https://www.mathworks.com/help/stats/kurtosis.html) | [`kurtosis([1 2 3 6 11],0)`](../test/parity/toolbox065_cases.m#L51) | 1 × 1 double | 2.2204e-15 | 2.2204e-15 | 2.2204e-15 |
| [ldivide](https://www.mathworks.com/help/matlab/ref/double.ldivide.html) | [`ldivide([1 2 4],[3 2 1])`](../test/parity/index062_cases.m#L83) | 1 × 3 double | 0 | 0 | 0 |
| [le](https://www.mathworks.com/help/matlab/ref/double.le.html) | [`le([1 2 4],[3 2 1])`](../test/parity/index062_cases.m#L86) | 1 × 3 logical | 0 | 0 | 0 |
| [length](https://www.mathworks.com/help/matlab/ref/double.length.html) | [`length([0 1 2])`](../test/parity/index062_cases.m#L120) | 1 × 1 double | 0 | 0 | 0 |
| [linsolve](https://www.mathworks.com/help/matlab/ref/linsolve.html) | [`linsolve([4 2;1 3],[5;6])`](../test/parity/index062_cases.m#L225) | 2 × 1 double | 0 | 0 | 0 |
| [linspace](https://www.mathworks.com/help/matlab/ref/double.linspace.html) | [`linspace(1,3,7)`](../test/parity/index062_cases.m#L134) | 1 × 7 double | 0 | 0 | 0 |
| [log](https://www.mathworks.com/help/matlab/ref/double.log.html) | [`log([0.125 1 2 4 7])`](../test/parity/index062_cases.m#L23) | 1 × 5 double | 0 | 0 | 0 |
| [log10](https://www.mathworks.com/help/matlab/ref/double.log10.html) | [`log10([0.125 1 2 4 7])`](../test/parity/index062_cases.m#L25) | 1 × 5 double | 1.1102e-16 | 1.1102e-16 | 1.1102e-16 |
| [log1p](https://www.mathworks.com/help/matlab/ref/double.log1p.html) | [`log1p([-0.8 -0.1 0 0.125 0.75])`](../test/parity/index062_cases.m#L31) | 1 × 5 double | 0 | 0 | 0 |
| [log1p](https://www.mathworks.com/help/matlab/ref/double.log1p.html) | [`log1p([-1e-14 1e-15 0.01])`](../test/parity/index062_cases.m#L50) | 1 × 3 double | 0 | 1.9722e-31 | 1.9722e-31 |
| [log2](https://www.mathworks.com/help/matlab/ref/double.log2.html) | [`log2([0.125 1 2 4 7])`](../test/parity/index062_cases.m#L24) | 1 × 5 double | 0 | 0 | 0 |
| [logical](https://www.mathworks.com/help/matlab/ref/logical.html) | [`logical([0 1 2])`](../test/parity/index062_cases.m#L127) | 1 × 3 logical | 0 | 0 | 0 |
| [logncdf](https://www.mathworks.com/help/stats/logncdf.html) | [`logncdf([0.25 1 4],1,2,'upper')`](../test/parity/library065_cases.m#L33) | 1 × 3 double | 0 | 0 | 0 |
| [logninv](https://www.mathworks.com/help/stats/logninv.html) | [`logninv([0.001 0.5 0.999],1,2)`](../test/parity/library065_cases.m#L34) | 1 × 3 double | 4.4409e-16 | 9.541e-18 | 4.4409e-16 |
| [lognpdf](https://www.mathworks.com/help/stats/lognpdf.html) | [`lognpdf([0.25 1 4],1,2)`](../test/parity/library065_cases.m#L32) | 1 × 3 double | 0 | 0 | 0 |
| [logspace](https://www.mathworks.com/help/matlab/ref/logspace.html) | [`logspace(1,3,7)`](../test/parity/index062_cases.m#L135) | 1 × 7 double | 0 | 3.5527e-15 | 3.5527e-15 |
| [lt](https://www.mathworks.com/help/matlab/ref/double.lt.html) | [`lt([1 2 4],[3 2 1])`](../test/parity/index062_cases.m#L89) | 1 × 3 logical | 0 | 0 | 0 |
| [mad](https://www.mathworks.com/help/stats/mad.html) | [`mad([1 2 3 6 11])`](../test/parity/toolbox065_cases.m#L42) | 1 × 1 double | 0 | 0 | 0 |
| [mad](https://www.mathworks.com/help/stats/mad.html) | [`mad([1 2 3 6 11],1)`](../test/parity/toolbox065_cases.m#L43) | 1 × 1 double | 0 | 0 | 0 |
| [mad](https://www.mathworks.com/help/stats/mad.html) | [`mad([1 2 3;4 7 11],1,'all')`](../test/parity/toolbox065_cases.m#L55) | 1 × 1 double | 0 | 0 | 0 |
| [mag2db](https://www.mathworks.com/help/signal/ref/mag2db.html) | [`mag2db([1 2 3 4])`](../test/parity/index062_cases.m#L214) | 1 × 4 double | 0 | 0 | 0 |
| [max](https://www.mathworks.com/help/matlab/ref/double.max.html) | [`max([1 4 2 7 9])`](../test/parity/index062_cases.m#L154) | 1 × 1 double | 0 | 0 | 0 |
| [mean](https://www.mathworks.com/help/matlab/ref/double.mean.html) | [`mean([1 4 2 7 9])`](../test/parity/index062_cases.m#L158) | 1 × 1 double | 0 | 0 | 0 |
| [median](https://www.mathworks.com/help/matlab/ref/double.median.html) | [`median([1 4 2 7 9])`](../test/parity/index062_cases.m#L157) | 1 × 1 double | 0 | 0 | 0 |
| [meshgrid](https://www.mathworks.com/help/matlab/ref/meshgrid.html) | [`meshgrid([1 2 3],[4 5])`](../test/parity/index062_cases.m#L222) | 2 × 3 double | 0 | 0 | 0 |
| [min](https://www.mathworks.com/help/matlab/ref/double.min.html) | [`min([1 4 2 7 9])`](../test/parity/index062_cases.m#L155) | 1 × 1 double | 0 | 0 | 0 |
| [minus](https://www.mathworks.com/help/matlab/ref/double.minus.html) | [`minus([1 2 4],[3 2 1])`](../test/parity/index062_cases.m#L79) | 1 × 3 double | 0 | 0 | 0 |
| [mldivide](https://www.mathworks.com/help/matlab/ref/double.mldivide.html) | [`mldivide([4 2;1 3],[5;6])`](../test/parity/index062_cases.m#L224) | 2 × 1 double | 0 | 0 | 0 |
| [mod](https://www.mathworks.com/help/matlab/ref/double.mod.html) | [`mod([-11 11 -3 3],[4 -4 -2 2])`](../test/parity/index062_cases.m#L14) | 1 × 4 double | 0 | 0 | 0 |
| [mod](https://www.mathworks.com/help/matlab/ref/double.mod.html) | [`mod([-3 0 3],0)`](../test/parity/index062_cases.m#L16) | 1 × 3 double | 0 | 0 | 0 |
| [mod](https://www.mathworks.com/help/matlab/ref/double.mod.html) | [`mod([0.3 0.5 0.7],0.1)`](../test/parity/index062_cases.m#L17) | 1 × 3 double | 0 | 0 | 0 |
| [moment](https://www.mathworks.com/help/stats/moment.html) | [`moment([1 2 3 6 11],4)`](../test/parity/toolbox065_cases.m#L47) | 1 × 1 double | 5.6843e-14 | 0 | 5.6843e-14 |
| [moment](https://www.mathworks.com/help/stats/moment.html) | [`moment(reshape(1:24,2,3,4),2,3)`](../test/parity/toolbox065_cases.m#L54) | 2 × 3 double | 0 | 0 | 0 |
| [movmax](https://www.mathworks.com/help/matlab/ref/movmax.html) | [`movmax([3 7 1 9 2],3)`](../test/parity/index062_cases.m#L189) | 1 × 5 double | 0 | 0 | 0 |
| [movmean](https://www.mathworks.com/help/matlab/ref/movmean.html) | [`movmean([3 7 1 9 2],3)`](../test/parity/index062_cases.m#L186) | 1 × 5 double | 0 | 0 | 0 |
| [movmin](https://www.mathworks.com/help/matlab/ref/movmin.html) | [`movmin([3 7 1 9 2],3)`](../test/parity/index062_cases.m#L188) | 1 × 5 double | 0 | 0 | 0 |
| [movsum](https://www.mathworks.com/help/matlab/ref/movsum.html) | [`movsum([3 7 1 9 2],3)`](../test/parity/index062_cases.m#L187) | 1 × 5 double | 0 | 0 | 0 |
| [mpower](https://www.mathworks.com/help/matlab/ref/mpower.html) | [`mpower([1 2;3 4],3)`](../test/parity/index062_cases.m#L95) | 2 × 2 double | 0 | 0 | 0 |
| [mtimes](https://www.mathworks.com/help/matlab/ref/double.mtimes.html) | [`mtimes([1 2;3 4],[0 1;2 3])`](../test/parity/index062_cases.m#L94) | 2 × 2 double | 0 | 0 | 0 |
| [nbincdf](https://www.mathworks.com/help/stats/nbincdf.html) | [`nbincdf([0 1 4 9],2.5,0.4,'upper')`](../test/parity/toolbox065_cases.m#L8) | 1 × 4 double | 1.249e-16 | 1.249e-16 | 1.249e-16 |
| [nbininv](https://www.mathworks.com/help/stats/nbininv.html) | [`nbininv([0.025 0.37 0.95],2.5,0.4)`](../test/parity/toolbox065_cases.m#L9) | 1 × 3 double | 0 | 0 | 0 |
| [nbinpdf](https://www.mathworks.com/help/stats/nbinpdf.html) | [`nbinpdf([0 1 4 9],2.5,0.4)`](../test/parity/toolbox065_cases.m#L7) | 1 × 4 double | 1.5266e-16 | 1.5266e-16 | 1.5266e-16 |
| [ndims](https://www.mathworks.com/help/matlab/ref/double.ndims.html) | [`ndims([0 1 2])`](../test/parity/index062_cases.m#L119) | 1 × 1 double | 0 | 0 | 0 |
| [ne](https://www.mathworks.com/help/matlab/ref/double.ne.html) | [`ne([1 2 4],[3 2 1])`](../test/parity/index062_cases.m#L85) | 1 × 3 logical | 0 | 0 | 0 |
| [nextpow2](https://www.mathworks.com/help/matlab/ref/double.nextpow2.html) | [`nextpow2([1 2 3 4])`](../test/parity/index062_cases.m#L212) | 1 × 4 double | 0 | 0 | 0 |
| [nnz](https://www.mathworks.com/help/matlab/ref/double.nnz.html) | [`nnz([0 1 2])`](../test/parity/index062_cases.m#L123) | 1 × 1 double | 0 | 0 | 0 |
| [norm](https://www.mathworks.com/help/matlab/ref/norm.html) | [`norm([4 1;1 3])`](../test/parity/index062_cases.m#L148) | 1 × 1 double | 0 | 0 | 0 |
| [normcdf](https://www.mathworks.com/help/stats/normcdf.html) | [`normcdf([-2 0 3],1,2)`](../test/parity/library065_cases.m#L29) | 1 × 3 double | 0 | 0 | 0 |
| [normcdf](https://www.mathworks.com/help/stats/normcdf.html) | [`normcdf([3 6 9],0,1,'upper')`](../test/parity/library065_cases.m#L30) | 1 × 3 double | 0 | 0 | 0 |
| [normcdf](https://www.mathworks.com/help/stats/normcdf.html) | [`normcdf(reshape(1:8,2,2,2))`](../test/parity/library065_cases.m#L52) | 2 × 2 × 2 double | 0 | 0 | 0 |
| [norminv](https://www.mathworks.com/help/stats/norminv.html) | [`norminv([0.001 0.5 0.999],2,3)`](../test/parity/library065_cases.m#L31) | 1 × 3 double | 1.7764e-15 | 1.7764e-15 | 1.7764e-15 |
| [norminv](https://www.mathworks.com/help/stats/norminv.html) | [`norminv([0 1 NaN])`](../test/parity/library065_cases.m#L54) | 1 × 3 double | 0 | 0 | 0 |
| [normpdf](https://www.mathworks.com/help/stats/normpdf.html) | [`normpdf([-2 0 3])`](../test/parity/library065_cases.m#L28) | 1 × 3 double | 0 | 0 | 0 |
| [normpdf](https://www.mathworks.com/help/stats/normpdf.html) | [`normpdf(1,[0;1;2],2)`](../test/parity/library065_cases.m#L58) | 3 × 1 double | 0 | 0 | 0 |
| [not](https://www.mathworks.com/help/matlab/ref/double.not.html) | [`not([0 1 2])`](../test/parity/index062_cases.m#L126) | 1 × 3 logical | 0 | 0 | 0 |
| [nthroot](https://www.mathworks.com/help/matlab/ref/double.nthroot.html) | [`nthroot([-8 1 27],3)`](../test/parity/index062_cases.m#L19) | 1 × 3 double | 0 | 0 | 0 |
| [nthroot](https://www.mathworks.com/help/matlab/ref/double.nthroot.html) | [`nthroot([4 8 81],[2 3 4])`](../test/parity/index062_cases.m#L20) | 1 × 3 double | 0 | 0 | 0 |
| [numboundaries](https://www.mathworks.com/help/matlab/ref/polyshape.numboundaries.html) | [`numboundaries(P)`](../test/parity/library063_cases.m#L11) | 1 × 1 double | 0 | 0 | 0 |
| [numel](https://www.mathworks.com/help/matlab/ref/double.numel.html) | [`numel([0 1 2])`](../test/parity/index062_cases.m#L122) | 1 × 1 double | 0 | 0 | 0 |
| [numsides](https://www.mathworks.com/help/matlab/ref/polyshape.numsides.html) | [`numsides(P)`](../test/parity/library063_cases.m#L10) | 1 × 1 double | 0 | 0 | 0 |
| [nuttallwin](https://www.mathworks.com/help/signal/ref/nuttallwin.html) | [`nuttallwin(7)`](../test/parity/index062_cases.m#L201) | 7 × 1 double | 0 | 0 | 0 |
| [ones](https://www.mathworks.com/help/matlab/ref/ones.html) | [`ones(3,2)`](../test/parity/index062_cases.m#L133) | 3 × 2 double | 0 | 0 | 0 |
| [or](https://www.mathworks.com/help/matlab/ref/double.or.html) | [`or([1 2 4],[3 2 1])`](../test/parity/index062_cases.m#L92) | 1 × 3 logical | 0 | 0 | 0 |
| [pagectranspose](https://www.mathworks.com/help/matlab/ref/pagectranspose.html) | [`pagectranspose(x062)`](../test/parity/calcul062_cases.m#L16) | 3 × 2 × 2 double complexe | 0 | 0 | 0 |
| [pagemtimes](https://www.mathworks.com/help/matlab/ref/pagemtimes.html) | [`pagemtimes(x062,y062)`](../test/parity/calcul062_cases.m#L17) | 2 × 4 × 2 × 3 double complexe | 0 | 0 | 0 |
| [pagemtimes](https://www.mathworks.com/help/matlab/ref/pagemtimes.html) | [`pagemtimes(x062,'ctranspose',x062,'none')`](../test/parity/calcul062_cases.m#L18) | 3 × 3 × 2 double complexe | 0 | 0 | 0 |
| [pagemtimes](https://www.mathworks.com/help/matlab/ref/pagemtimes.html) | [`pagemtimes(y062,'transpose',x062,'ctranspose')`](../test/parity/calcul062_cases.m#L19) | 4 × 2 × 2 × 3 double complexe | 0 | 0 | 0 |
| [pagetranspose](https://www.mathworks.com/help/matlab/ref/pagetranspose.html) | [`pagetranspose(x062)`](../test/parity/calcul062_cases.m#L15) | 3 × 2 × 2 double complexe | 0 | 0 | 0 |
| [parzenwin](https://www.mathworks.com/help/signal/ref/parzenwin.html) | [`parzenwin(7)`](../test/parity/index062_cases.m#L204) | 7 × 1 double | 8.6736e-19 | 8.6736e-19 | 8.6736e-19 |
| [pascal](https://www.mathworks.com/help/matlab/ref/pascal.html) | [`pascal(3)`](../test/parity/library063_cases.m#L5) | 3 × 3 double | 0 | 0 | 0 |
| [pascal](https://www.mathworks.com/help/matlab/ref/pascal.html) | [`pascal(5,1)`](../test/parity/library063_cases.m#L29) | 5 × 5 double | 0 | 0 | 0 |
| [pascal](https://www.mathworks.com/help/matlab/ref/pascal.html) | [`pascal(0)`](../test/parity/library064_cases.m#L19) | 0 × 0 double | 0 | 0 | 0 |
| [pascal](https://www.mathworks.com/help/matlab/ref/pascal.html) | [`pascal(3,2)`](../test/parity/library065_cases.m#L1) | 3 × 3 double | 0 | 0 | 0 |
| [pascal](https://www.mathworks.com/help/matlab/ref/pascal.html) | [`pascal(4,2,'double')`](../test/parity/library065_cases.m#L2) | 4 × 4 double | 0 | 0 | 0 |
| [pascal](https://www.mathworks.com/help/matlab/ref/pascal.html) | [`pascal(6,2,'single')`](../test/parity/library065_cases.m#L3) | 6 × 6 single | 0 | 0 | 0 |
| [pascal](https://www.mathworks.com/help/matlab/ref/pascal.html) | [`pascal(0,2)`](../test/parity/library065_cases.m#L60) | 1 × 0 double | 0 | 0 | 0 |
| [peak2peak](https://www.mathworks.com/help/signal/ref/peak2peak.html) | [`peak2peak([1 2 3;4 7 11],2)`](../test/parity/toolbox065_cases.m#L60) | 2 × 1 double | 0 | 0 | 0 |
| [peak2rms](https://www.mathworks.com/help/signal/ref/peak2rms.html) | [`peak2rms([-3 1 2 7])`](../test/parity/toolbox065_cases.m#L59) | 1 × 1 double | 0 | 0 | 0 |
| [perimeter](https://www.mathworks.com/help/matlab/ref/polyshape.perimeter.html) | [`perimeter(P)`](../test/parity/library063_cases.m#L9) | 1 × 1 double | 0 | 0 | 0 |
| [perimeter](https://www.mathworks.com/help/matlab/ref/polyshape.perimeter.html) | [`perimeter(P)`](../test/parity/library064_cases.m#L22) | 1 × 1 double | 0 | 0 | 0 |
| [permute](https://www.mathworks.com/help/matlab/ref/double.permute.html) | [`permute(reshape(1:24,2,3,4),[3 1 2])`](../test/parity/index062_cases.m#L218) | 4 × 2 × 3 double | 0 | 0 | 0 |
| [pinv](https://www.mathworks.com/help/matlab/ref/pinv.html) | [`pinv([4 1;1 3])`](../test/parity/index062_cases.m#L150) | 2 × 2 double | 1.1102e-16 | 1.1102e-16 | 1.1102e-16 |
| [plus](https://www.mathworks.com/help/matlab/ref/double.plus.html) | [`plus([1 2 4],[3 2 1])`](../test/parity/index062_cases.m#L78) | 1 × 3 double | 0 | 0 | 0 |
| [plus](https://www.mathworks.com/help/matlab/ref/double.plus.html) | [`plus([1;2],[1 2 3])`](../test/parity/index062_cases.m#L93) | 2 × 3 double | 0 | 0 | 0 |
| [poisscdf](https://www.mathworks.com/help/stats/poisscdf.html) | [`poisscdf([0 1 4 9],3.5,'upper')`](../test/parity/toolbox065_cases.m#L5) | 1 × 4 double | 3.3307e-16 | 3.3307e-16 | 3.3307e-16 |
| [poisscdf](https://www.mathworks.com/help/stats/poisscdf.html) | [`poisscdf([25 30 35],3,'upper')`](../test/parity/toolbox065_cases.m#L32) | 1 × 3 double | 6.0151e-30 | 3.5006e-30 | 6.0151e-30 |
| [poissinv](https://www.mathworks.com/help/stats/poissinv.html) | [`poissinv([0.025 0.37 0.95],3.5)`](../test/parity/toolbox065_cases.m#L6) | 1 × 3 double | 0 | 0 | 0 |
| [poisspdf](https://www.mathworks.com/help/stats/poisspdf.html) | [`poisspdf([0 1 4 9],3.5)`](../test/parity/toolbox065_cases.m#L4) | 1 × 4 double | 5.5511e-17 | 5.5511e-17 | 5.5511e-17 |
| [poisspdf](https://www.mathworks.com/help/stats/poisspdf.html) | [`poisspdf([0 1 2 3],1)`](../test/parity/toolbox065_cases.m#L40) | 1 × 4 double | 0 | 0 | 0 |
| [polyder](https://www.mathworks.com/help/matlab/ref/polyder.html) | [`polyder([1 3 2])`](../test/parity/index062_cases.m#L191) | 1 × 2 double | 0 | 0 | 0 |
| [polyint](https://www.mathworks.com/help/matlab/ref/polyint.html) | [`polyint([1 3 2])`](../test/parity/index062_cases.m#L192) | 1 × 4 double | 0 | 0 | 0 |
| [polyshape](https://www.mathworks.com/help/matlab/ref/polyshape.html) | [`polyshape([0 1 0],[0 0 1]) → r07`](../test/parity/library063_cases.m#L7) | 1 × 1 double | 0 | 0 | 0 |
| [polyshape](https://www.mathworks.com/help/matlab/ref/polyshape.html) | [`polyshape([0 6 6 0 NaN 1 3 3 1 NaN 8 9 9 8],[0 0 4 4 NaN 1 1 3 3 NaN 0 0 1 1]) → r20,r21 · r20`](../test/parity/library064_cases.m#L20) | 1 × 1 double | 0 | 0 | 0 |
| [polyshape](https://www.mathworks.com/help/matlab/ref/polyshape.html) | [`polyshape([0 6 6 0 NaN 1 3 3 1 NaN 8 9 9 8],[0 0 4 4 NaN 1 1 3 3 NaN 0 0 1 1]) → r20,r21 · r21`](../test/parity/library064_cases.m#L20) | 1 × 1 double | 0 | 0 | 0 |
| [polyval](https://www.mathworks.com/help/matlab/ref/polyval.html) | [`polyval([1 3 2],[-1 1 2])`](../test/parity/index062_cases.m#L190) | 1 × 3 double | 0 | 0 | 0 |
| [pow2](https://www.mathworks.com/help/matlab/ref/double.pow2.html) | [`pow2([0.125 1 2],[-2 1 3])`](../test/parity/index062_cases.m#L22) | 1 × 3 double | 0 | 0 | 0 |
| [pow2](https://www.mathworks.com/help/matlab/ref/double.pow2.html) | [`pow2([-0.8 -0.1 0 0.125 0.75])`](../test/parity/index062_cases.m#L32) | 1 × 5 double | 2.2204e-16 | 2.2204e-16 | 2.2204e-16 |
| [pow2db](https://www.mathworks.com/help/signal/ref/pow2db.html) | [`pow2db([1 2 3 4])`](../test/parity/index062_cases.m#L216) | 1 × 4 double | 1.7764e-15 | 1.7764e-15 | 1.7764e-15 |
| [power](https://www.mathworks.com/help/matlab/ref/double.power.html) | [`power([1 2 4],[3 2 1])`](../test/parity/index062_cases.m#L80) | 1 × 3 double | 0 | 0 | 0 |
| [prod](https://www.mathworks.com/help/matlab/ref/double.prod.html) | [`prod([1 4 2 7 9])`](../test/parity/index062_cases.m#L161) | 1 × 1 double | 0 | 0 | 0 |
| [psi](https://www.mathworks.com/help/matlab/ref/psi.html) | [`psi([0.125 1 3 10 100])`](../test/parity/library064_cases.m#L12) | 1 × 5 double | 9.992e-16 | 9.992e-16 | 9.992e-16 |
| [psi](https://www.mathworks.com/help/matlab/ref/psi.html) | [`psi(1,[0.125 1 3 10 100])`](../test/parity/library064_cases.m#L13) | 1 × 5 double | 2.8422e-14 | 2.8422e-14 | 2.8422e-14 |
| [psi](https://www.mathworks.com/help/matlab/ref/psi.html) | [`psi(3,[0.125 1 3 10 100])`](../test/parity/library064_cases.m#L14) | 1 × 5 double | 7.276e-12 | 7.276e-12 | 7.276e-12 |
| [psi](https://www.mathworks.com/help/matlab/ref/psi.html) | [`psi(2,reshape(1:8,2,2,2))`](../test/parity/library064_cases.m#L29) | 2 × 2 × 2 double | 8.8818e-16 | 8.8818e-16 | 8.8818e-16 |
| [psi](https://www.mathworks.com/help/matlab/ref/psi.html) | [`psi([])`](../test/parity/library064_cases.m#L31) | 0 × 0 double | 0 | 0 | 0 |
| [psi](https://www.mathworks.com/help/matlab/ref/psi.html) | [`psi(1,single([0.25 1 4]))`](../test/parity/library065_cases.m#L8) | 1 × 3 single | 0 | 0 | 0 |
| [rad2deg](https://www.mathworks.com/help/matlab/ref/rad2deg.html) | [`rad2deg([0 0.1 1 90])`](../test/parity/index062_cases.m#L77) | 1 × 4 double | 0 | 0 | 0 |
| [range](https://www.mathworks.com/help/stats/range.html) | [`range([1 2 3;4 7 11])`](../test/parity/toolbox065_cases.m#L41) | 1 × 3 double | 0 | 0 | 0 |
| [range](https://www.mathworks.com/help/stats/range.html) | [`range([1 2 3;4 7 11],2)`](../test/parity/toolbox065_cases.m#L56) | 2 × 1 double | 0 | 0 | 0 |
| [rank](https://www.mathworks.com/help/matlab/ref/rank.html) | [`rank([4 1;1 3])`](../test/parity/index062_cases.m#L147) | 1 × 1 double | 0 | 0 | 0 |
| [raylcdf](https://www.mathworks.com/help/stats/raylcdf.html) | [`raylcdf([0.1 0.5 2 4],2,'upper')`](../test/parity/toolbox065_cases.m#L23) | 1 × 4 double | 1.1102e-16 | 1.1102e-16 | 1.1102e-16 |
| [raylinv](https://www.mathworks.com/help/stats/raylinv.html) | [`raylinv([0.025 0.37 0.95],2)`](../test/parity/toolbox065_cases.m#L24) | 1 × 3 double | 1.1102e-16 | 1.1102e-16 | 1.1102e-16 |
| [raylinv](https://www.mathworks.com/help/stats/raylinv.html) | [`raylinv([0 0.5 1],1)`](../test/parity/toolbox065_cases.m#L36) | 1 × 3 double | 0 | 0 | 0 |
| [raylpdf](https://www.mathworks.com/help/stats/raylpdf.html) | [`raylpdf([0.1 0.5 2 4],2)`](../test/parity/toolbox065_cases.m#L22) | 1 × 4 double | 5.5511e-17 | 5.5511e-17 | 5.5511e-17 |
| [rdivide](https://www.mathworks.com/help/matlab/ref/double.rdivide.html) | [`rdivide([1 2 4],[3 2 1])`](../test/parity/index062_cases.m#L82) | 1 × 3 double | 0 | 0 | 0 |
| [real](https://www.mathworks.com/help/matlab/ref/real.html) | [`real([-3.4 0 2.8 2+3i])`](../test/parity/index062_cases.m#L7) | 1 × 4 double | 0 | 0 | 0 |
| [real](https://www.mathworks.com/help/matlab/ref/real.html) | [`real(fft([3 2 1 4]))`](../test/parity/index062_cases.m#L226) | 1 × 4 double | 0 | 0 | 0 |
| [reallog](https://www.mathworks.com/help/matlab/ref/double.reallog.html) | [`reallog([0.125 1 2 4 7])`](../test/parity/index062_cases.m#L27) | 1 × 5 double | 0 | 0 | 0 |
| [realpow](https://www.mathworks.com/help/matlab/ref/double.realpow.html) | [`realpow([-2 2 4],3)`](../test/parity/index062_cases.m#L21) | 1 × 3 double | 0 | 0 | 0 |
| [realsqrt](https://www.mathworks.com/help/matlab/ref/double.realsqrt.html) | [`realsqrt([0.125 1 2 4 7])`](../test/parity/index062_cases.m#L28) | 1 × 5 double | 0 | 0 | 0 |
| [rectpuls](https://www.mathworks.com/help/signal/ref/rectpuls.html) | [`rectpuls(t062)`](../test/parity/calcul062_cases.m#L43) | 1 × 17 double | 0 | 0 | 0 |
| [rectwin](https://www.mathworks.com/help/signal/ref/rectwin.html) | [`rectwin(7)`](../test/parity/index062_cases.m#L208) | 7 × 1 double | 0 | 0 | 0 |
| [rem](https://www.mathworks.com/help/matlab/ref/double.rem.html) | [`rem([-11 11 -3 3],[4 -4 -2 2])`](../test/parity/index062_cases.m#L15) | 1 × 4 double | 0 | 0 | 0 |
| [rem](https://www.mathworks.com/help/matlab/ref/double.rem.html) | [`rem([0.3 0.5 0.7],0.1)`](../test/parity/index062_cases.m#L18) | 1 × 3 double | 0 | 0 | 0 |
| [rms](https://www.mathworks.com/help/matlab/ref/rms.html) | [`rms([1 4 2 7 9])`](../test/parity/index062_cases.m#L171) | 1 × 1 double | 0 | 0 | 0 |
| [rot90](https://www.mathworks.com/help/matlab/ref/rot90.html) | [`rot90([4 1;1 3])`](../test/parity/index062_cases.m#L144) | 2 × 2 double | 0 | 0 | 0 |
| [rotate](https://www.mathworks.com/help/matlab/ref/polyshape.rotate.html) | [`rotate(Q,90,[2 -3]) → r18,r19 · r18`](../test/parity/library063_cases.m#L18) | 1 × 1 double | 0 | 0 | 0 |
| [rotate](https://www.mathworks.com/help/matlab/ref/polyshape.rotate.html) | [`rotate(Q,90,[2 -3]) → r18,r19 · r19`](../test/parity/library063_cases.m#L18) | 1 × 1 double | 0 | 0 | 0 |
| [round](https://www.mathworks.com/help/matlab/ref/double.round.html) | [`round([-2.8 0 0.3 1.7])`](../test/parity/index062_cases.m#L12) | 1 × 4 double | 0 | 0 | 0 |
| [rssq](https://www.mathworks.com/help/signal/ref/rssq.html) | [`rssq([1+2i 2-3i 3+4i])`](../test/parity/toolbox065_cases.m#L57) | 1 × 1 double | 0 | 0 | 0 |
| [rssq](https://www.mathworks.com/help/signal/ref/rssq.html) | [`rssq(reshape(1:24,2,3,4),2)`](../test/parity/toolbox065_cases.m#L58) | 2 × 1 × 4 double | 3.5527e-15 | 3.5527e-15 | 3.5527e-15 |
| [sawtooth](https://www.mathworks.com/help/signal/ref/sawtooth.html) | [`sawtooth(4*t062,0.4)`](../test/parity/calcul062_cases.m#L46) | 1 × 17 double | 3.3307e-16 | 3.3307e-16 | 3.3307e-16 |
| [sec](https://www.mathworks.com/help/matlab/ref/double.sec.html) | [`sec([-0.5 0.25 1])`](../test/parity/index062_cases.m#L68) | 1 × 3 double | 0 | 0 | 0 |
| [secd](https://www.mathworks.com/help/matlab/ref/double.secd.html) | [`secd([-60 -30 30 45 60])`](../test/parity/index062_cases.m#L71) | 1 × 5 double | 2.2204e-16 | 2.2204e-16 | 2.2204e-16 |
| [sech](https://www.mathworks.com/help/matlab/ref/double.sech.html) | [`sech([-0.5 0.25 1])`](../test/parity/index062_cases.m#L63) | 1 × 3 double | 1.1102e-16 | 0 | 0 |
| [sgolayfilt](https://www.mathworks.com/help/signal/ref/sgolayfilt.html) | [`sgolayfilt([1 3 8 3 2 1 4 1 3],2,5)`](../test/parity/toolbox065_cases.m#L70) | 1 × 9 double | 7.9936e-15 | 7.9936e-15 | 7.9936e-15 |
| [sgolayfilt](https://www.mathworks.com/help/signal/ref/sgolayfilt.html) | [`sgolayfilt([1 3 8 3 2 1 4 1 3],2,5,[1 2 3 2 1])`](../test/parity/toolbox065_cases.m#L71) | 1 × 9 double | 4.4409e-15 | 4.4409e-15 | 4.4409e-15 |
| [sgolayfilt](https://www.mathworks.com/help/signal/ref/sgolayfilt.html) | [`sgolayfilt(reshape(1:24,2,12),2,5,[],2)`](../test/parity/toolbox065_cases.m#L72) | 2 × 12 double | 2.8422e-14 | 2.8422e-14 | 2.8422e-14 |
| [sign](https://www.mathworks.com/help/matlab/ref/double.sign.html) | [`sign([-3.4 0 2.8 2+3i])`](../test/parity/index062_cases.m#L2) | 1 × 4 double complexe | 0 | 0 | 0 |
| [sign](https://www.mathworks.com/help/matlab/ref/double.sign.html) | [`sign(reshape(1:12,2,2,3))`](../test/parity/index062_cases.m#L74) | 2 × 2 × 3 double | 0 | 0 | 0 |
| [sin](https://www.mathworks.com/help/matlab/ref/double.sin.html) | [`sin([-0.8 -0.1 0 0.125 0.75])`](../test/parity/index062_cases.m#L39) | 1 × 5 double | 0 | 0 | 0 |
| [sinc](https://www.mathworks.com/help/signal/ref/sinc.html) | [`sinc([1 2 3 4])`](../test/parity/index062_cases.m#L211) | 1 × 4 double | 6.163e-33 | 6.163e-33 | 6.163e-33 |
| [sind](https://www.mathworks.com/help/matlab/ref/double.sind.html) | [`sind([-0.8 -0.1 0 0.125 0.75])`](../test/parity/index062_cases.m#L47) | 1 × 5 double | 0 | 0 | 0 |
| [single](https://www.mathworks.com/help/matlab/ref/single.html) | [`single([1/3 1e-8 16777217])`](../test/parity/library065_cases.m#L4) | 1 × 3 single | 0 | 0 | 0 |
| [single](https://www.mathworks.com/help/matlab/ref/single.html) | [`single([1+2i 2-3i])`](../test/parity/library065_cases.m#L6) | 1 × 2 single complexe | 0 | 0 | 0 |
| [single](https://www.mathworks.com/help/matlab/ref/single.html) | [`single(reshape(1:8,2,2,2))`](../test/parity/library065_cases.m#L7) | 2 × 2 × 2 single | 0 | 0 | 0 |
| [single](https://www.mathworks.com/help/matlab/ref/single.html) | [`single([1 2 3])./3`](../test/parity/library065_cases.m#L59) | 1 × 3 single | 0 | 0 | 0 |
| [sinh](https://www.mathworks.com/help/matlab/ref/double.sinh.html) | [`sinh([-0.8 -0.1 0 0.125 0.75])`](../test/parity/index062_cases.m#L37) | 1 × 5 double | 0 | 0 | 0 |
| [sinh](https://www.mathworks.com/help/matlab/ref/double.sinh.html) | [`sinh(reshape(1:12,2,2,3))`](../test/parity/index062_cases.m#L73) | 2 × 2 × 3 double | 0 | 1.4552e-11 | 1.4552e-11 |
| [sinpi](https://www.mathworks.com/help/matlab/ref/double.sinpi.html) | [`sinpi([-2 -1.5 -1 0 0.5 1 1.5 19.25])`](../test/parity/index062_cases.m#L52) | 1 × 8 double | 1.1102e-16 | 0 | 0 |
| [sinpi](https://www.mathworks.com/help/matlab/ref/double.sinpi.html) | [`sinpi(reshape(1:12,2,2,3))`](../test/parity/index062_cases.m#L75) | 2 × 2 × 3 double | 0 | 0 | 0 |
| [size](https://www.mathworks.com/help/matlab/ref/double.size.html) | [`size([0 1 2])`](../test/parity/index062_cases.m#L121) | 1 × 2 double | 0 | 0 | 0 |
| [skewness](https://www.mathworks.com/help/stats/skewness.html) | [`skewness([1 2 3 6 11])`](../test/parity/toolbox065_cases.m#L48) | 1 × 1 double | 3.3307e-16 | 3.3307e-16 | 3.3307e-16 |
| [skewness](https://www.mathworks.com/help/stats/skewness.html) | [`skewness([1 2 3 6 11],0)`](../test/parity/toolbox065_cases.m#L49) | 1 × 1 double | 6.6613e-16 | 6.6613e-16 | 6.6613e-16 |
| [sort](https://www.mathworks.com/help/matlab/ref/double.sort.html) | [`sort([1 4 2 7 9])`](../test/parity/index062_cases.m#L156) | 1 × 5 double | 0 | 0 | 0 |
| [spdiags](https://www.mathworks.com/help/matlab/ref/spdiags.html) | [`spdiags(A) · r3`](../test/parity/diagonals065_cases.m#L6) | 4 × 3 double | 0 | 0 | 0 |
| [spdiags](https://www.mathworks.com/help/matlab/ref/spdiags.html) | [`spdiags(A) · r4`](../test/parity/diagonals065_cases.m#L6) | 3 × 1 double | 0 | 0 | 0 |
| [spdiags](https://www.mathworks.com/help/matlab/ref/spdiags.html) | [`spdiags(D,[-1 0 2 7])`](../test/parity/diagonals065_cases.m#L7) | 4 × 4 double | 0 | 0 | 0 |
| [sqrt](https://www.mathworks.com/help/matlab/ref/double.sqrt.html) | [`sqrt([0.125 1 2 4 7])`](../test/parity/index062_cases.m#L26) | 1 × 5 double | 0 | 0 | 0 |
| [square](https://www.mathworks.com/help/signal/ref/square.html) | [`square(5*t062,32)`](../test/parity/calcul062_cases.m#L45) | 1 × 17 double | 0 | 0 | 0 |
| [squeeze](https://www.mathworks.com/help/matlab/ref/squeeze.html) | [`squeeze(reshape(1:6,2,1,3))`](../test/parity/index062_cases.m#L221) | 2 × 3 double | 0 | 0 | 0 |
| [std](https://www.mathworks.com/help/matlab/ref/double.std.html) | [`std([1 4 2 7 9])`](../test/parity/index062_cases.m#L160) | 1 × 1 double | 0 | 0 | 0 |
| [sum](https://www.mathworks.com/help/matlab/ref/double.sum.html) | [`sum([1 4 2 7 9])`](../test/parity/index062_cases.m#L162) | 1 × 1 double | 0 | 0 | 0 |
| [svd](https://www.mathworks.com/help/matlab/ref/double.svd.html) | [`svd([4 1;1 3])`](../test/parity/index062_cases.m#L151) | 2 × 1 double | 4.4409e-16 | 4.4409e-16 | 4.4409e-16 |
| [tan](https://www.mathworks.com/help/matlab/ref/double.tan.html) | [`tan([-0.8 -0.1 0 0.125 0.75])`](../test/parity/index062_cases.m#L40) | 1 × 5 double | 1.1102e-16 | 1.1102e-16 | 1.1102e-16 |
| [tand](https://www.mathworks.com/help/matlab/ref/double.tand.html) | [`tand([-0.8 -0.1 0 0.125 0.75])`](../test/parity/index062_cases.m#L49) | 1 × 5 double | 4.3368e-19 | 4.3368e-19 | 4.3368e-19 |
| [tanh](https://www.mathworks.com/help/matlab/ref/double.tanh.html) | [`tanh([-0.8 -0.1 0 0.125 0.75])`](../test/parity/index062_cases.m#L35) | 1 × 5 double | 2.2204e-16 | 2.2204e-16 | 2.2204e-16 |
| [tcdf](https://www.mathworks.com/help/stats/tcdf.html) | [`tcdf([-2 0 3],7,'upper')`](../test/parity/library065_cases.m#L42) | 1 × 3 double | 1.1102e-16 | 1.1102e-16 | 1.1102e-16 |
| [times](https://www.mathworks.com/help/matlab/ref/double.times.html) | [`times([1 2 4],[3 2 1])`](../test/parity/index062_cases.m#L81) | 1 × 3 double | 0 | 0 | 0 |
| [tinv](https://www.mathworks.com/help/stats/tinv.html) | [`tinv([0.001 0.5 0.999],7)`](../test/parity/library065_cases.m#L43) | 1 × 3 double | 8.8818e-16 | 8.8818e-16 | 8.8818e-16 |
| [tpdf](https://www.mathworks.com/help/stats/tpdf.html) | [`tpdf([-2 0 3],7)`](../test/parity/library065_cases.m#L41) | 1 × 3 double | 1.1102e-16 | 5.5511e-17 | 1.1102e-16 |
| [translate](https://www.mathworks.com/help/matlab/ref/polyshape.translate.html) | [`translate(P,[2 -3]) → r18,r19 · r18`](../test/parity/library063_cases.m#L17) | 1 × 1 double | 0 | 0 | 0 |
| [translate](https://www.mathworks.com/help/matlab/ref/polyshape.translate.html) | [`translate(P,[2 -3]) → r18,r19 · r19`](../test/parity/library063_cases.m#L17) | 1 × 1 double | 0 | 0 | 0 |
| [transpose](https://www.mathworks.com/help/matlab/ref/double.transpose.html) | [`transpose([4 1;1 3])`](../test/parity/index062_cases.m#L139) | 2 × 2 double | 0 | 0 | 0 |
| [trapz](https://www.mathworks.com/help/matlab/ref/trapz.html) | [`trapz([1 4 2 7 9])`](../test/parity/index062_cases.m#L169) | 1 × 1 double | 0 | 0 | 0 |
| [triang](https://www.mathworks.com/help/signal/ref/triang.html) | [`triang(7)`](../test/parity/index062_cases.m#L205) | 7 × 1 double | 0 | 0 | 0 |
| [tril](https://www.mathworks.com/help/matlab/ref/tril.html) | [`tril([4 1;1 3])`](../test/parity/index062_cases.m#L137) | 2 × 2 double | 0 | 0 | 0 |
| [tripuls](https://www.mathworks.com/help/signal/ref/tripuls.html) | [`tripuls(t062,1.5,-0.25)`](../test/parity/calcul062_cases.m#L44) | 1 × 17 double | 1.1102e-16 | 1.1102e-16 | 1.1102e-16 |
| [triu](https://www.mathworks.com/help/matlab/ref/triu.html) | [`triu([4 1;1 3])`](../test/parity/index062_cases.m#L138) | 2 × 2 double | 0 | 0 | 0 |
| [true](https://www.mathworks.com/help/matlab/ref/true.html) | [`true(3)`](../test/parity/index062_cases.m#L129) | 3 × 3 logical | 0 | 0 | 0 |
| [uminus](https://www.mathworks.com/help/matlab/ref/double.uminus.html) | [`uminus([-3.4 0 2.8 2+3i])`](../test/parity/index062_cases.m#L4) | 1 × 4 double complexe | 0 | 0 | 0 |
| [unidcdf](https://www.mathworks.com/help/stats/unidcdf.html) | [`unidcdf([0 1 4 9],8,'upper')`](../test/parity/toolbox065_cases.m#L14) | 1 × 4 double | 0 | 0 | 0 |
| [unidinv](https://www.mathworks.com/help/stats/unidinv.html) | [`unidinv([0.025 0.37 0.95],8)`](../test/parity/toolbox065_cases.m#L15) | 1 × 3 double | 0 | 0 | 0 |
| [unidpdf](https://www.mathworks.com/help/stats/unidpdf.html) | [`unidpdf([0 1 4 9],8)`](../test/parity/toolbox065_cases.m#L13) | 1 × 4 double | 0 | 0 | 0 |
| [unifcdf](https://www.mathworks.com/help/stats/unifcdf.html) | [`unifcdf([0.1 0.5 2 4],-2,5,'upper')`](../test/parity/toolbox065_cases.m#L17) | 1 × 4 double | 0 | 0 | 0 |
| [unifinv](https://www.mathworks.com/help/stats/unifinv.html) | [`unifinv([0.025 0.37 0.95],-2,5)`](../test/parity/toolbox065_cases.m#L18) | 1 × 3 double | 8.8818e-16 | 8.8818e-16 | 8.8818e-16 |
| [unifpdf](https://www.mathworks.com/help/stats/unifpdf.html) | [`unifpdf([0.1 0.5 2 4],-2,5)`](../test/parity/toolbox065_cases.m#L16) | 1 × 4 double | 0 | 0 | 0 |
| [unifpdf](https://www.mathworks.com/help/stats/unifpdf.html) | [`unifpdf(single([0.1 0.2 0.3]),single(0),single(1))`](../test/parity/toolbox065_cases.m#L35) | 1 × 3 single | 0 | 0 | 0 |
| [upfirdn](https://www.mathworks.com/help/signal/ref/upfirdn.html) | [`upfirdn(samples062,h062,3,2)`](../test/parity/calcul062_cases.m#L29) | 18 × 2 double complexe | 0 | 0 | 0 |
| [upfirdn](https://www.mathworks.com/help/signal/ref/upfirdn.html) | [`upfirdn(samples062(:,1),filters062,2,3)`](../test/parity/calcul062_cases.m#L30) | 8 × 2 double complexe | 0 | 0 | 0 |
| [upfirdn](https://www.mathworks.com/help/signal/ref/upfirdn.html) | [`upfirdn(samples062,filters062)`](../test/parity/calcul062_cases.m#L31) | 13 × 2 double complexe | 0 | 0 | 0 |
| [uplus](https://www.mathworks.com/help/matlab/ref/double.uplus.html) | [`uplus([-3.4 0 2.8 2+3i])`](../test/parity/index062_cases.m#L5) | 1 × 4 double complexe | 0 | 0 | 0 |
| [upsample](https://www.mathworks.com/help/signal/ref/upsample.html) | [`upsample(samples062,3,2)`](../test/parity/calcul062_cases.m#L25) | 33 × 2 double complexe | 0 | 0 | 0 |
| [upsample](https://www.mathworks.com/help/signal/ref/upsample.html) | [`upsample([1 2 3],4,1)`](../test/parity/calcul062_cases.m#L27) | 1 × 12 double | 0 | 0 | 0 |
| [var](https://www.mathworks.com/help/matlab/ref/double.var.html) | [`var([1 4 2 7 9])`](../test/parity/index062_cases.m#L159) | 1 × 1 double | 0 | 0 | 0 |
| [vecnorm](https://www.mathworks.com/help/matlab/ref/vecnorm.html) | [`vecnorm([3 2;4 1])`](../test/parity/index062_cases.m#L185) | 1 × 2 double | 0 | 0 | 0 |
| [vertcat](https://www.mathworks.com/help/matlab/ref/double.vertcat.html) | [`vertcat([1 2],[3 4])`](../test/parity/index062_cases.m#L230) | 2 × 2 double | 0 | 0 | 0 |
| [wblcdf](https://www.mathworks.com/help/stats/wblcdf.html) | [`wblcdf([0.1 0.5 2 4],2,1.5,'upper')`](../test/parity/toolbox065_cases.m#L20) | 1 × 4 double | 0 | 2.7756e-17 | 0 |
| [wblcdf](https://www.mathworks.com/help/stats/wblcdf.html) | [`wblcdf([-2 0 1 Inf],3,2)`](../test/parity/toolbox065_cases.m#L33) | 1 × 4 double | 0 | 1.3878e-17 | 0 |
| [wblinv](https://www.mathworks.com/help/stats/wblinv.html) | [`wblinv([0.025 0.37 0.95],2,1.5)`](../test/parity/toolbox065_cases.m#L21) | 1 × 3 double | 8.3267e-17 | 8.3267e-17 | 8.3267e-17 |
| [wblpdf](https://www.mathworks.com/help/stats/wblpdf.html) | [`wblpdf([0.1 0.5 2 4],2,1.5)`](../test/parity/toolbox065_cases.m#L19) | 1 × 4 double | 2.7756e-17 | 2.7756e-17 | 2.7756e-17 |
| [xcorr](https://www.mathworks.com/help/matlab/ref/xcorr.html) | [`xcorr([2 1 1],[1 2 1])`](../test/parity/index062_cases.m#L194) | 1 × 5 double | 0 | 0 | 0 |
| [xor](https://www.mathworks.com/help/matlab/ref/double.xor.html) | [`xor([1 2 4],[3 2 1])`](../test/parity/index062_cases.m#L91) | 1 × 3 logical | 0 | 0 | 0 |
| [zeros](https://www.mathworks.com/help/matlab/ref/zeros.html) | [`zeros(3,2)`](../test/parity/index062_cases.m#L132) | 3 × 2 double | 0 | 0 | 0 |
| [zscore](https://www.mathworks.com/help/stats/zscore.html) | [`zscore([1 2 3;4 7 11],0,2)`](../test/parity/toolbox065_cases.m#L52) | 2 × 3 double | 0 | 0 | 0 |
| [zscore](https://www.mathworks.com/help/stats/zscore.html) | [`zscore([1 2 3;4 7 11],1)`](../test/parity/toolbox065_cases.m#L53) | 2 × 3 double | 2.2204e-16 | 2.2204e-16 | 2.2204e-16 |
