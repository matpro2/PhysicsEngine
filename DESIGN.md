# DESIGN.md : conception du simulateur

Document vivant. On le met à jour à chaque décision importante. Les points marqués **(à valider)** sont des choix par défaut à confirmer.

## 1. Objectif

Un bac à sable 3D où l'on lance des particules fondamentales et où l'on observe ce qui se passe : elles s'attirent, se repoussent, fusionnent en nucléons, puis en atomes et en molécules.

Priorités, dans l'ordre :
1. Un rendu 3D fluide et agréable à regarder.
2. Un comportement plausible, mais simplifié (pas une simulation scientifique exacte).
3. Une architecture qui permet d'ajouter des règles sans tout réécrire.

## 2. Périmètre

**Inclus**
- Quarks (up, down), électrons, et neutrinos **(à valider)**.
- Protons et neutrons formés à partir des quarks.
- Atomes : noyau + électrons, avec une couche de valence simplifiée.
- Liaisons simples entre atomes (ex. H₂O, CH₄, CO₂).
- Caméra libre, panneau de contrôle, lancement de N particules aléatoires.

**Exclus pour l'instant**
- Mécanique quantique exacte, spin et intrication.
- Simulation de la chromodynamique réelle (gluons, confinement exact).
- Calcul sur GPU pour plus de 10 000 particules (à voir en v2).

## 3. Particules

| Particule | Charge | Masse (MeV/c²) | Composition |
|---|---|---|---|
| Quark up | +2/3 | ≈ 2,2 | — |
| Quark down | −1/3 | ≈ 4,7 | — |
| Électron | −1 | 0,511 | — |
| Neutrino électronique **(à valider)** | 0 | ≈ 0 | — |
| Proton | +1 | 938,3 | uud |
| Neutron | 0 | 939,6 | udd |

Les masses servent à l'affichage (taille, inertie). Elles ne sont pas toutes à l'échelle visuelle : on les compresse pour que le rendu reste lisible.

## 4. Règles d'assemblage (version sandbox)

Les règles sont des données, pas du code en dur. Chaque règle contient : les ingrédients, le résultat, une distance maximale et une probabilité.

- **Nucléon** : 3 quarks proches (distance < R₁) avec la bonne combinaison (uud → proton, udd → neutron).
- **Atome** : un noyau de nucléons proches plus des électrons en orbite. Le nombre de protons définit l'élément.
- **Liaison** : deux atomes proches dont les électrons de valence sont compatibles forment une liaison, selon la règle de l'octet simplifiée.

## 5. Physique simplifiée

- **Coulomb** : force entre particules chargées, proportionnelle à q₁·q₂ / r². Attraction si les signes sont opposés.
- **Force forte à courte portée** : colle les quarks dans un nucléon. Force qui augmente avec la distance, mais seulement à très courte portée.
- **Répulsion de contact** : évite que les particules se superposent (potentiel Lennard-Jones simplifié).
- **Amortissement** : petite perte d'énergie à chaque pas, pour que le système se stabilise.

Pas de pas de temps fixe dans `Update` : utiliser un pas fixe (`FixedUpdate` de Bevy) pour que la physique reste stable quel que soit le nombre d'images par seconde.

## 6. Architecture technique

- **Bevy ECS** : chaque particule est une `Entity` avec des composants `Particle`, `Position`, `Velocity`, `Charge`, `Mass`.
- **Grille spatiale** : découpe l'espace en cases pour ne comparer que les voisins proches. Sans elle, 10 000 particules donneraient 50 millions de comparaisons par image.
- **Rendu** : instancing pour dessiner des milliers de sphères avec un seul appel GPU. Couleur selon le type de particule.
- **Séparation** : `particles` (données), `physics` (calculs), `rules` (assemblage), `render` (affichage). Aucun module de rendu n'appelle directement la physique.

## 7. Feuille de route

Chaque étape a un **critère de réussite** à vérifier à l'écran.

1. **Fenêtre 3D** : caméra libre (souris), fond sombre, une sphère affichée.
   - Critère : je peux tourner autour d'une sphère avec la souris.
2. **1000 sphères** : lancement de 1000 particules à positions aléatoires, qui bougent lentement.
   - Critère : 1000 sphères visibles, mouvement fluide (à confirmer dans la barre de titre ou un compteur d'images par seconde).
3. **Forces de base** : attraction et répulsion selon la charge (Coulomb), avec grille spatiale.
   - Critère : les charges opposées se rapprochent, les charges identiques s'écartent.
4. **Quarks → nucléons** : formation de protons et de neutrons par les règles d'assemblage.
   - Critère : des triplets de quarks deviennent des nucléons visibles (couleur différente).
5. **Atomes** : noyau et électrons en orbite.
   - Critère : un noyau entouré d'électrons, à l'écran.
6. **Molécules** : liaisons entre atomes (H₂O, CH₄, CO₂).
   - Critère : on obtient une molécule d'eau à partir d'hydrogènes et d'oxygènes.
7. **Interface** : panneau egui avec nombre de particules, température, forces, bouton de réinitialisation.
   - Critère : les réglages changent le comportement en direct.
8. **Effets visuels** : lueurs, traînées, couleurs.
   - Critère : purement esthétique, ne doit pas faire baisser les images par seconde sous 60.

## 8. Questions ouvertes

- [ ] Les neutrinos sont-ils dans la v1 ?
- [ ] Faut-il afficher les liaisons comme des bâtons entre les sphères ?
- [ ] Veut-on une température qui fait bouger les particules, ou seulement des forces ?

## 9. Journal des décisions

- **Rust + Bevy** plutôt que Python : performance et rendu GPU nécessaires pour 1000+ particules.
- **Bevy ECS** plutôt que des objets classiques : adapté aux milliers d'entités.
- **Physique simplifiée** : choix assumé, le but est le spectacle et la compréhension, pas la précision scientifique.
