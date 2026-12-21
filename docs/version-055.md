# Version 0.55.0 · Expériences reproductibles

[Code source](https://github.com/MariusYvard/matlab-free-vscode/tree/9142f24) · [Audit et découpage](architecture-055.md) · [Performances](performances-055.md) · [Compatibilité](compatibilite.md)

## Faits marquants

| Chantier | Réalisation | Vérification |
|---|---|---|
| Simulation | Réutilisation de la topologie de certains modèles continus, sans reprise de la trajectoire précédente. RK4 spécialisé pour deux états. | [Algorithme et limites](simulation-055.md), [tests du cache](../core/src/simulation/frames.rs) |
| FFT | Réutilisation d’un ancien tampon de sortie si sa taille convient et si aucune variable ne le partage. Chemin vectoriel direct pour les entrées éligibles. | [Test des alias, dimensions et sens](../core/src/fourier.rs), [quatre tailles comparées à MATLAB](../test/parity/spectral055.m) |
| Matrices, SVD, worker | Mise à jour de huit bandes, colonnes de droite sous conditions, vérification des données de SVD et distinction des délais de démarrage. | [Contrats et risques](matrices-055.md) |
| Organisation | Deux journaux de session soumis à une politique commune, séparation des modules Rust et suite Node commune. | [Audit de suivi](architecture-055.md) |
| Compatibilité | Restauration de sessions mixtes, méthodes d’instance et inspection de certaines références de cellules MAT v7.3. | [Projet de démonstration](../examples/project055/main055.m), [données](donnees-055.md) |
| Systèmes | Réutilisation des tableaux temporaires en MIMO discret et vérification de conservation entre deux capacités thermiques. | [Exemple MIMO](../examples/feedback055.m) et [test analytique](../core/tests/simulation055.rs) |

## Reprendre une session

Ouvrir un espace de travail local approuvé et exécuter ce calcul.

```matlab
labels = ["vitesse", "", "<missing>"];
labels(2) = missing;
z = [1+2i 3];
unit = 'Hz';
```

Dans la palette, choisir **MATLAB: Enregistrer la session**, redémarrer le moteur puis choisir **MATLAB: Restaurer la session**. La restauration refuse une session non vide. Vérifier la deuxième position et la composante imaginaire.

```matlab
disp(ismissing(labels))
disp(fillmissing(labels,'constant',"Hz"))
disp(imag(z(1)))
```

Le fichier est écrit en clair dans le stockage local VS Code de cet espace. Ne pas y conserver de données confidentielles. Une sauvegarde remplace le dernier fichier de la version actuelle via un fichier temporaire. La suppression confirmée concerne aussi l’ancienne copie numérique. La restauration utilise la copie v1 uniquement en l’absence du fichier récent.

- Au plus 128 variables, 65 536 coefficients numériques ou éléments de tableaux de chaînes au total, 256 Kio de texte UTF-8 et 2 Mio pour le fichier.
- Une sauvegarde entièrement numérique conserve le format MAT v1 si la relecture préserve les coefficients bit à bit. Le nom de stockage actuel est session-v2.mfv.
- Une session mixte ajoute un en-tête MFVS0002 et une longueur sur quatre octets en ordre petit-boutiste. La partie JSON typée est limitée à 512 Kio et peut précéder un MAT numérique. Le lecteur valide les dimensions, les collisions et la représentation canonique avant de remplacer la session.
- La commande d’export MAT garde ses propres restrictions. Les structures, cellules, objets et fonctions anonymes ne sont pas inclus dans cette sauvegarde. La compaction automatique du journal reste réservée au format numérique v1.

## Portée

L’édition portable et les cinq éditions natives partagent les mêmes changements de langage et les mêmes règles de session. Les noyaux gardent les variantes propres aux architectures. Le chemin de FFT vectoriel vise les données partagées de 256 à 32 768 coefficients. Un seul ancien résultat est retenu pour la réutilisation éventuelle de son tampon, au plus 512 Kio de coefficients. Les longues transformations, tenseurs et options de dimension restent sur le chemin général. Le traitement des vecteurs réels pairs conserve sa décomposition spectrale dédiée.

L’[écart documenté avec shinyypig](version-054.md#comparaison-avec-shinyypig) est complété par la reprise des chaînes absentes, la navigation dans les méthodes d’instances simples et la lecture de cellules sans exécution du projet. Les méthodes héritées, les classes MATLAB arbitraires et les toolboxes complètes restent hors de portée. Cette version ne mesure pas directement les temps de l’extension concurrente.

## Validation scientifique

Les [quatre parcours de référence Linux](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50848157355) ont chacun validé 412 sorties sur 95 978 éléments, contre 406 sur 91 569 en 0.54. Les 4 409 éléments supplémentaires proviennent des deux sorties du bouclage discret et des quatre vecteurs spectraux. La [qualification des cellules](donnees-055.md#contrôle-sur-un-fichier-matlab-réel) porte sur les métadonnées et la pagination du fichier réel. Les tests de conservation thermique comparent le bilan énergétique au modèle analytique et ne constituent pas une validation complète de Simscape.

## Recette des distributions

La [compilation GitHub](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50848157625) a produit six VSIX dont les SHA-256 ont été revérifiés après téléchargement.

| Niveau | 0.54 | 0.55 |
|---|---:|---:|
| Tests Rust | 335 | 343 |
| Tests Node par cible native | 171 | 176 |
| Tests Node portables | 168 | 173 |
| Cas Node réservés au natif | 3 | 3 |
| Panneau Tests de VS Code sous Windows, par édition installée | 22 | 22 |

- Sur Windows x64, chacune des éditions native et portable extraites a passé 58 contrôles complémentaires. Le rejeu des références MATLAB a validé 412 sorties en mode natif, en mode portable et en sélection automatique, sans incident de démarrage observé sur ce passage. Le délai plus long avant repli peut masquer une attente. L’absence de panne pendant la recette ne garantit pas la continuité d’une session lors d’un futur repli.
- La comparaison avec une transformée de Fourier discrète calculée indépendamment couvre 10 376 composantes par édition, avec une erreur absolue maximale inférieure à 2,51 × 10⁻¹². Les 24 192 éléments des produits ont la valeur attendue et les contrôles du réseau RC ont réussi. Voir les [contrôles complémentaires](controle-054.md) pour le protocole.
- Dix profils VS Code isolés ont servi à la recette. Dans les deux éditions, vérification de F12 sur probe.measure, de la signature, du survol, de la complétion sans membre privé, de la sauvegarde mixte avec valeur manquante, du refus d’écraser une session, de l’arrêt et de la reprise du calcul. Le débogage avancé en natif couvre une expression surveillée avec index, un compteur de passages, le pas dans une fonction privée, l’inspection de matrice et un arrêt conditionnel en package. Le renommage F2 et son annulation sur disque ont été testés en portable.
- Playwright a contrôlé le panneau Tests. Les vues Variables et MAT ont été exercées en français et en anglais dans les deux éditions. Le parcours comprend tri, filtre, pagination, édition, annulation et refus d’une modification obsolète, ainsi que l’import de 80 valeurs complexes et le refus d’une collision. L’empreinte du MAT source a été préservée. Les processus de recette se sont fermés normalement. VS Code a journalisé un avertissement DisposableStore dans AgentHost à la fermeture du dernier profil, après succès du test. Son origine reste à établir.
- Aucun parcours graphique Linux ou macOS n’est revendiqué. La qualification de ces cibles porte sur leurs exécutables et les tests automatisés. Le workflow Marketplace n’a pas été déclenché pour cette version.

Le [rapport interactif](performances-055.html) a été contrôlé sous Edge headless avec Playwright sur les six onglets, les deux quantiles, les filtres et les exports. Le JSON téléchargé correspond octet pour octet au fichier du dépôt. Un contrôle de largeur à 390 pixels a été effectué sur la vue de profilage. La fermeture de la préversion a été lente. La dernière exécution s’est terminée normalement.

## Six prochaines priorités proposées

1. Isoler la détection des trois bandes et le coût de préparation des panneaux. Comparer les mises à jour successives de A et de B sur les cinq processeurs cibles et en WebAssembly.
2. Distinguer les pauses du worker, les copies de matrices 256 × 256 et la SVD. Mesurer les extrêmes avec des séries plus longues sur un poste réservé.
3. Vérifier la stabilité des plans FFT pour vecteurs contigus, lignes et colonnes, avec et sans réutilisation de la sortie.
4. Versionner les autres messages binaires, tester un repli provoqué en session mixte et mesurer le coût du délai de démarrage. Poursuivre la séparation du répartiteur et des vues.
5. Qualifier les cellules imbriquées et les structures HDF5 avant import, et étendre la résolution des méthodes héritées sans proposer de membres inaccessibles.
6. Comparer une boucle MIMO à plusieurs périodes et un réseau physique contraint à des références indépendantes, avec contrôle du bilan d’énergie et des événements.
