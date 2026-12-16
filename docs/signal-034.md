# Spectrogrammes et fenêtres en 0.34.0

L’exemple [temps_frequence.m](../examples/temps_frequence.m) représente un signal dont la fréquence augmente de 16 à 112 Hz en une seconde. Il affiche la forme d’onde et sa densité spectrale dans deux vues de VS Code. La grille de couleur utilise des indices de ligne et de colonne. Les variables `f` et `temps` donnent les coordonnées physiques.

## Calcul

```matlab
[S,f,t,P] = spectrogram(x,tukeywin(64,0.5),48,128,512);
```

Le moteur prend un vecteur réel ou complexe fini. La fenêtre est un vecteur de poids réels ou une longueur entière pour une fenêtre de Hamming symétrique. Chaque colonne de `S` contient la FFT d’une fenêtre complète, avec des zéros ajoutés jusqu’à la taille indiquée. La fin incomplète du signal est ignorée. L’exemple ci-dessus décale les fenêtres de 16 échantillons.

| Sortie | Contenu |
|---|---|
| `S` | Coefficients complexes bruts de Fourier, fréquences en lignes et temps en colonnes. |
| `f` | Vecteur colonne de fréquences en Hz. |
| `t` | Vecteur ligne des milieux des fenêtres en secondes. La première valeur vaut la moitié de la longueur de fenêtre divisée par la fréquence d’échantillonnage. |
| `P` | Densité spectrale de puissance par Hz. La normalisation divise le module au carré par la fréquence d’échantillonnage et l’énergie de la fenêtre. En unilatéral, la puissance double sauf à zéro et à Nyquist. |

Un sixième argument règle le domaine fréquentiel. `'onesided'` est le choix par défaut pour les signaux réels. `'twosided'` couvre les fréquences de zéro inclus à la fréquence d’échantillonnage exclue et s’applique par défaut aux signaux complexes. `'centered'` place zéro au centre et conserve la fréquence positive de Nyquist pour les FFT de longueur paire. Voir la [définition MATLAB de spectrogram](https://www.mathworks.com/help/signal/ref/spectrogram.html).

## Fenêtres disponibles

- [tukeywin(n,r)](https://www.mathworks.com/help/signal/ref/tukeywin.html) utilise une fraction de cosinus de 0,5 par défaut. Avec `r <= 0` la fenêtre est rectangulaire. Avec `r >= 1` elle correspond à Hann symétrique.
- [gausswin(n,alpha)](https://www.mathworks.com/help/signal/ref/gausswin.html) utilise un coefficient strictement positif de 2,5 par défaut.
- [blackmanharris(n)](https://www.mathworks.com/help/signal/ref/blackmanharris.html) renvoie la fenêtre symétrique à quatre termes. Le second argument accepte `'symmetric'` ou `'periodic'`.

## Limites et contrôles

Préciser les cinq premiers arguments et demander une à quatre sorties. La longueur de FFT doit couvrir la fenêtre et rester au plus à 65 536 points. Le produit de cette longueur par le nombre de fenêtres ne peut pas dépasser un million. Le chevauchement est un nombre entier d’échantillons compris entre zéro et la longueur de fenêtre exclue. Les grilles de fréquences arbitraires, les spectres réassignés, la syntaxe de tracé automatique sans affectation et les données multicanaux restent hors couverture.

Les [tests Rust](../core/tests/spectrogram.rs) vérifient les axes, l’énergie, le lien avec Welch, les erreurs et l’exemple. Le groupe [timefreq.m](../test/parity/timefreq.m) ajoute 19 sorties à comparer à MATLAB R2025b. Le script `python test/parity/check_timefreq.py` reproduit ces scénarios avec NumPy et SciPy sur la CLI locale. Définir `MFV_CLI` pour changer de binaire. Pour rejouer les 147 sorties d’une archive MATLAB de la version 0.33.0, définir `MFV_BASELINE_033=1` uniquement pendant l’appel à `test/parity/compare.py`.
