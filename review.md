# Revue en cours — HackBricks

Périmètre : dépôt commité sur `main` à `9bfb1d4` (version `0.9.9`). Les modifications urgentes non commitées dans `plugin.json` et `src/lib.rs`, ainsi que les fichiers locaux non suivis, sont hors périmètre. Revue statique ; aucun test n’a été lancé.

## Constats

### [P1] Le manifeste autorise SolidCraft 0.60 alors que le plugin exige 0.64

`plugin.json` déclare `min_host_version: "0.60.0"` et sa description indique SolidCraft 0.60, tandis que le README et `solidcraft-workshop.json` exigent 0.64. La CI construit et vérifie aussi le plugin avec `solidcraft-cli` 0.64.0. Un utilisateur sur 0.60 peut donc passer le contrôle d’installation du manifeste alors que cette version n’est pas annoncée comme prise en charge.

Emplacements : `plugin.json:5-6`, `README.md:36`, `solidcraft-workshop.json:8`, `.github/workflows/ci.yml:15`.

### [P2] Le défaut de longueur LF diffère entre l’interface et le moteur

L’entrée `brick-lf` fournit une longueur par défaut de 2, mais `make_part` utilise 4 quand le champ `length` est absent. Une invocation sans ce champ produit donc une LF de longueur différente selon que la valeur par défaut du schéma a été appliquée avant l’appel.

Emplacements : `plugin.json:117-123`, `src/lib.rs:1943-1945`.

### [P2] L’aperçu du ressort génère autant de points que le rendu complet

`make_spring` calcule `samples = spring * 64 + 24` sans tenir compte de `preview`. À la longueur maximale de 30 modules, l’esquisse contient 3 890 points, à chaque aperçu. Cette charge peut ralentir l’interaction alors que d’autres générateurs réduisent leur géométrie en mode aperçu.

Emplacements : `src/lib.rs:380-402` ; maximum défini dans le schéma `spring` de `plugin.json`.

### [P3] La documentation décrit incorrectement le profil des engrenages

Le README qualifie le profil de dent de trapézoïdal, mais le générateur construit un profil involute polygonal. Cette description induit en erreur sur la géométrie effectivement générée.

Emplacements : `README.md:19-21`, `src/lib.rs:1437-1439`.

## Suite de la revue

Les autres points de l’ancien `REVIEW.md` restent à vérifier séparément avant d’être repris ici. Cette liste ne prétend pas couvrir tout le dépôt.
