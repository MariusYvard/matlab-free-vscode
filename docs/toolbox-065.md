# Statistiques et traitement du signal en 0.65

Le [script de contrôle](../test/parity/toolbox065_cases.m) contient 72 expressions portant sur 48 fonctions supplémentaires. Le moteur Rust calcule ces résultats hors ligne. La production de références MathWorks requiert une installation distincte de MATLAB avec Statistics and Machine Learning Toolbox et Signal Processing Toolbox. Aucune bibliothèque propriétaire ne figure dans les paquets.

## Estimer le risque de dépassement

```matlab
%% Nombre de défauts sur une série de 200 cartes
seuil = binoinv(0.99,200,0.02);
risque = binocdf(seuil,200,0.02,'upper');
disp([seuil risque])

%% Queue de Poisson très petite
k = [25 30 35];
disp(poisscdf(k,3,'upper'))
```

Le seuil est le plus petit entier pour lequel la probabilité cumulée atteint 99 %. La seconde ligne mesure la probabilité d’en observer strictement plus. Le calcul direct de la queue évite la perte de précision liée à la soustraction d’une valeur très proche de 1.

| Loi et paramètres | Densité ou masse | Répartition | Quantile |
|---|---|---|---|
| [Binomiale](https://www.mathworks.com/help/stats/binocdf.html), essais et probabilité | binopdf | binocdf | binoinv |
| [Poisson](https://www.mathworks.com/help/stats/poisscdf.html), moyenne | poisspdf | poisscdf | poissinv |
| [Binomiale négative](https://www.mathworks.com/help/stats/nbincdf.html), nombre de succès et probabilité | nbinpdf | nbincdf | nbininv |
| [Géométrique](https://www.mathworks.com/help/stats/geocdf.html), échecs avant le premier succès | geopdf | geocdf | geoinv |
| [Uniforme discrète](https://www.mathworks.com/help/stats/unidcdf.html), entiers de 1 à n | unidpdf | unidcdf | unidinv |
| [Uniforme continue](https://www.mathworks.com/help/stats/unifcdf.html), bornes inférieure et supérieure | unifpdf | unifcdf | unifinv |
| [Weibull](https://www.mathworks.com/help/stats/wblcdf.html), échelle puis forme | wblpdf | wblcdf | wblinv |
| [Rayleigh](https://www.mathworks.com/help/stats/raylcdf.html), échelle | raylpdf | raylcdf | raylinv |
| [Gumbel pour minima](https://www.mathworks.com/help/stats/evcdf.html), position et échelle | evpdf | evcdf | evinv |
| [F de Fisher](https://www.mathworks.com/help/stats/fcdf.html), deux degrés de liberté | fpdf | fcdf | finv |

Les [lois](../core/src/value/distributions.rs) utilisent les [intégrales bêta et gamma](../core/src/value/integrals.rs), la recherche dichotomique du quantile et des expressions logarithmiques. Les entrées réelles denses doivent avoir la même taille ou être scalaires. Les fonctions de répartition acceptent `'upper'`. Les échelles doivent être strictement positives. La borne des recherches discrètes est dix millions. Les paramètres hors domaine donnent généralement NaN. Une option inconnue ou une taille incompatible interrompt l’expression. Les variantes d’ajustement, intervalles de confiance, objets de distribution et jeux de paramètres extrêmes restent à qualifier.

## Étudier des échantillons et filtrer un signal

```matlab
%% Une observation par colonne
x = [1 3 8 3 2 1 4 1 3];
y = sgolayfilt(x,2,5,[1 2 3 2 1]);
disp([x;y])
disp([mad(x,1) peak2rms(x) rssq(x-y)])

%% Largeur de bruit équivalente à 8 kHz, en Hz
w = chebwin(129,80);
disp(enbw(w,8000))
```

| Groupe | Opérations et conventions |
|---|---|
| Dispersion et moyennes | `range`, `iqr`, [mad](https://www.mathworks.com/help/stats/mad.html), [geomean](https://www.mathworks.com/help/stats/geomean.html), [harmmean](https://www.mathworks.com/help/stats/harmmean.html). Le second argument de mad sélectionne l’écart absolu moyen (0) ou médian (1). Les quartiles utilisent les points de probabilité (i − 0,5) / n. |
| Moments et centrage | [moment](https://www.mathworks.com/help/stats/moment.html) jusqu’à l’ordre 64, [skewness](https://www.mathworks.com/help/stats/skewness.html) et [kurtosis](https://www.mathworks.com/help/stats/kurtosis.html) avec correction du biais sur demande, [zscore](https://www.mathworks.com/help/stats/zscore.html) avec division de la variance par n − 1 ou n. La kurtosis inclut le terme de référence 3. |
| Niveaux | [rssq](https://www.mathworks.com/help/signal/ref/rssq.html) et [peak2rms](https://www.mathworks.com/help/signal/ref/peak2rms.html) acceptent les amplitudes complexes. L’accumulation par hypoténuse évite le débordement des carrés pour des valeurs comme 10²⁵⁰. [peak2peak](https://www.mathworks.com/help/signal/ref/peak2peak.html) calcule l’écart maximal réel. |
| Formes d’onde | [diric](https://www.mathworks.com/help/signal/ref/diric.html) gère les multiples de 2π selon la parité. [gauspuls](https://www.mathworks.com/help/signal/ref/gauspuls.html) renvoie la composante en phase ou le temps de coupure avec `'cutoff'`. |
| Spectre | [chebwin](https://www.mathworks.com/help/signal/ref/chebwin.html) synthétise une fenêtre paire ou impaire par transformée inverse du polynôme de Chebyshev déphasé. [enbw](https://www.mathworks.com/help/signal/ref/enbw.html) calcule la bande de bruit en intervalles spectraux ou en Hz si la fréquence d’échantillonnage est fournie. |
| Filtrage | [cconv](https://www.mathworks.com/help/signal/ref/cconv.html) replie les séquences modulo n avant le produit spectral. [sgolayfilt](https://www.mathworks.com/help/signal/ref/sgolayfilt.html) construit le projecteur polynomial par factorisation QR pondérée. Les lignes latérales du projecteur traitent les extrémités. |

Les [réductions](../core/src/value/measurements.rs) parcourent la première dimension non singleton par défaut, avec un axe explicite possible. Le [module de traitement du signal](../core/src/value/waveforms.rs) réutilise RustFFT et nalgebra déjà présents. Le filtre polynomial demande une fenêtre impaire au plus égale à la longueur du signal et à 511, un ordre inférieur à la fenêtre et au plus égal à 10, des poids positifs et au plus 32 millions de termes. La convolution et la fenêtre spectrale restent limitées à 262 144 points. Les sorties multiples, les groupes de dimensions, les options générales de traitement des valeurs manquantes et l’équivalence de tous les avertissements restent hors périmètre.

## Reproduire les vérifications

Depuis la racine du dépôt, définir `MFV_CLI` vers le binaire local, ou `MFV_VSIX` et `MFV_EXPECT` vers un paquet et son mode. Le [comparateur](../test/parity/toolbox065.py) vérifie séparément classe MATLAB déclarée, partie complexe, forme, valeurs et emplacements des NaN. La tolérance relative vaut 2 × 10⁻¹¹ en double et 2 × 10⁻⁶ en single, la tolérance absolue 3 × 10⁻¹² sauf pour la petite queue de Poisson, vérifiée exclusivement en relatif.

```sh
cargo test --locked --manifest-path core/Cargo.toml --test toolbox065
python test/parity/toolbox065.py --scipy
matlab -batch "cd test/parity; toolbox065"
python test/parity/toolbox065.py
```

Le premier passage local du CLI Windows GNU avec SciPy et NumPy a comparé 272 valeurs sur 72 sorties, avec un écart absolu maximal de 1,78 × 10⁻¹⁴. Les références du filtre pondéré proviennent d’un ajustement indépendant par fenêtre. Les [tests Rust](../core/tests/toolbox065.rs) vérifient aussi les quantiles minimaux, les formes tensorielles, les cas invalides et le retour arrière. Consulter le [bilan de qualification](performances-065.md) pour les résultats distincts des campagnes MATLAB et des paquets.
