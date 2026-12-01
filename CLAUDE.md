# CLAUDE.md : instructions pour Claude Code

Ce fichier est lu automatiquement à chaque session. Il décrit le projet, les règles de travail et les commandes utiles. Garde-le court et à jour.

## Le projet

Simulateur 3D « bac à sable » : on crée des particules fondamentales (quarks, électrons…), elles s'assemblent en nucléons, atomes puis molécules. Objectif de départ : afficher environ 1000 particules qui bougent en 3D, dans une appli de bureau native.

Le design complet, les règles physiques et la feuille de route sont dans `DESIGN.md`. Lis-le avant de commencer une tâche.

## Stack

- Langage : **Rust** (édition 2021 ou plus récente)
- Moteur 3D : **Bevy** (ECS, rendu GPU)
- Interface : **bevy_egui** (panneau de contrôle, plus tard)
- Plateforme cible : Windows en priorité, le code doit rester portable

## Commandes

- Lancer : `cargo run`
- Version optimisée (le rendu avec beaucoup de particules en a besoin) : `cargo run --release`
- Vérifier sans compiler en entier : `cargo check`
- Tests : `cargo test`
- Formatage : `cargo fmt`
- Lint : `cargo clippy -- -D warnings`

Lance `cargo check` et `cargo test` après chaque modification avant de dire que c'est fini.

## Structure du code

```
src/
├── main.rs        # point d'entrée, configuration de l'app Bevy
├── particles/     # types de particules et leurs données (masse, charge, spin, couleur)
├── physics/       # forces, collisions, intégration du mouvement
├── rules/         # règles d'assemblage (quarks → nucléons → atomes → molécules)
├── spawner.rs     # création de particules (aléatoire, paramétrable)
├── render/        # rendu, caméra, instancing
└── ui/            # interface egui
```

Garde des modules petits et ciblés. Un fichier qui dépasse environ 300 lignes doit probablement être découpé.

## Règles de travail

1. **Une étape à la fois.** Suis l'ordre de la feuille de route dans `DESIGN.md`. Ne saute pas d'étape et n'ajoute pas de fonctionnalité non demandée.
2. **Données séparées du comportement.** Les propriétés des particules (charge, masse…) vivent dans des tables de données, pas codées en dur dans la logique.
3. **Commente le « pourquoi », pas le « quoi ».** Le code doit être lisible pour un débutant en Rust : évite les astuces obscures.
4. **Les constantes physiques** sont dans un module dédié, avec leur unité en commentaire (ex. `MASS_ELECTRON_MEV: f32 = 0.511; // MeV/c²`).
5. **Pas de dépendance ajoutée sans le demander.** Demande d'abord si une bibliothèque est nécessaire.
6. **Explique les choix importants** en une ou deux phrases dans le message de fin de tâche, surtout quand ils touchent à l'architecture.
7. **Ne commit pas et ne pousse pas** sans que je te le demande.

## Définition de « fini »

Une tâche est finie quand :
- `cargo check` et `cargo test` passent sans erreur ;
- le comportement attendu est décrit dans le message de fin (ce que je devrais voir à l'écran) ;
- rien d'autre n'a été modifié en dehors de la tâche.

## Ce que je veux comme réponses

- En **français**.
- Concises : ce qui a été fait, ce que je dois vérifier, et la prochaine étape.
- Si une décision n'est pas claire dans `DESIGN.md`, pose la question avant de coder plutôt que d'inventer.
