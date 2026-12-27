# Revue en cours — HackBricks

Revue statique du dépôt à partir de `9bfb1d4`, mise à jour après le point 1 du plan de refactoring. Les changements urgents de géométrie SG90 restent hors de la revue. Aucun test n’a été lancé.

## Constats ouverts

### [P2] L’aperçu du ressort génère autant de points que le rendu complet

`make_spring` calcule `samples = spring * 64 + 24` sans tenir compte de `preview`. À la longueur maximale de 30 modules, l’esquisse contient 3 890 points à chaque aperçu. Cette charge peut ralentir l’interaction alors que d’autres générateurs réduisent leur géométrie en mode aperçu.

Emplacements : `src/lib.rs:380-402` ; maximum défini dans le schéma `spring` de `plugin.json`.

## Constats résolus dans le point 1

- Le manifeste, le README et la fiche Workshop indiquent tous SolidCraft 0.64.
- Le défaut LF dans Rust correspond au défaut du schéma : 2.
- La description de profil d’engrenage correspond au profil involute polygonal généré.
- Les descriptions copiées-collées, le titre `Clip`, le message de placement et les docstrings relevées ont été corrigés.
- Les capacités non utilisées et les trois assets sans référence ont été retirés.
