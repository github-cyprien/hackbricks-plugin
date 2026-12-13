# HackBricks — plugin SolidCraft

Plugin **commande** pour SolidCraft. Il ajoute un bouton **Bricks**, un bouton **Clips** et un
bouton **Screws** dans l'onglet Model. En haut du formulaire Bricks, le champ **Famille** choisit
la forme de la pièce ; les dimensions qui lui servent apparaissent en dessous. Le bouton **Clips**
regroupe les pièces d'attache ; le bouton **Screws** contient la visserie (vis et écrous).

## Familles

| Famille | Dimensions |
|---|---|
| **C** (Cube, 3 dimensions) | Longueur (Y) × Largeur (X) × Hauteur (Z) |
| **LF** (L à plat, 2 dimensions) | Longueur (Y) × Largeur (X) |
| **L** (L en hauteur, 3 dimensions) | Longueur (Y) × Largeur (X) × Hauteur (Z) |
| **S** (S en hauteur, 4 dimensions) | Longueur (pied, Y) × Largeur (X) × Profondeur (retour, Y) × Hauteur (paroi, Z) |
| **U** (U en hauteur, 4 dimensions) | Longueur (bras bas, Y) × Largeur (X) × Profondeur (bras haut, Y) × Hauteur (paroi, Z) |
| **T** (Twist, longueur seule) | Longueur (Y) |
| **TC** (Twist Corner, 2 dimensions) | Longueur (bras Y) × Largeur (bras X) |

## La brique

Chaque cellule est la brique HackBricks d'origine : un bloc de 8 x 8 x 4 mm, percé d'un trou en
sablier (deux cônes qui se rejoignent à 2,6 mm), avec des chanfreins de 0,2 mm à 45° sur ses douze
arêtes extérieures. Le trou pointe vers le haut, sauf dans les parois du **L**, du **S** et du
**U** : leurs briques sont tournées de 90° et leur trou pointe alors vers l'horizontale (Y). Les
cellules qui se touchent sont jointes
en **un seul corps**. Les chanfreins remplacent les congés du modèle d'origine : la forme
s'assemble de la même façon, mais le modèle a moins de faces courbes, donc il est plus léger et
plus rapide à calculer.

Par exemple, **C** avec longueur = 2, largeur = 2 et hauteur = 1 fait une plaque de 2 x 2 briques
(grille de 16 x 16 mm) ; hauteur = 2 empile une seconde couche.

Le **L** a un pied posé au sol (longueur × largeur) et une paroi au bout du pied, haute de
`hauteur` rangées et épaisse de 4 mm. La paroi est faite d'une seule brique tournée, répétée en X
et en Z : les copies gardent la rotation, donc leurs trous restent horizontaux. Un bloc de coin
plein de 8 x 4 x 4 mm, chanfreiné à 0,2 mm comme les briques, comble le raccord entre le pied et la
paroi. Le tout mesure
`largeur × 8` en X, `longueur × 8 + 4` en Y et `hauteur × 8 + 4` en Z.

Le **S** et le **U** reprennent la construction du **L** : un pied posé au sol, une paroi en
briques tournées, et un retour en haut. Deux blocs de coin chanfreinés (un sous la paroi, un
au-dessus) remplacent le bloc unique du L. Le **S** renvoie le retour du côté opposé au pied ; le
**U** le renvoie du même côté. Ils mesurent `largeur × 8` en X, `longueur × 8 + 4 + profondeur × 8`
en Y pour le S (`max(longueur, profondeur) × 8 + 4` pour le U) et `hauteur × 8 + 8` en Z.

Le **T** (Twist) est un ruban droit le long de Y : `longueur` briques au pas de 8 mm, une seule
brique de large, où chaque brique est tournée de 90° par rapport à la précédente. Les briques des
slots pairs sont à plat, leur trou vers le haut (Z) ; celles des slots impairs sont la même brique
debout, tournée de 90° autour de Y, leur trou vers X et posées sur la moitié +X (centrées à x = 2),
comme une brique à fleur d'un bord. Le ruban « twiste » ainsi de 90° à chaque brique. La pièce est
posée sur Z=0 (centrée en X et Y) et mesure `longueur × 8` en Y, 8 en X, et 8 en Z (fonds à 0,
dessus à 8). Avec une longueur paire, la dernière brique est debout ; une longueur de 1 donne une
seule brique à plat.

Le **TC** (Twist Corner) reprend le ruban du T et le fait **tourner de 90° dans le plan** : deux
bras, l'un de `longueur` briques le long de Y et l'autre de `largeur` briques le long de X,
partagent la même brique de coin. Les briques debout penchent vers l'intérieur du coin (vers +X sur
le bras Y, vers +Y sur le bras X), d'où le « corner ». La brique de coin est à plat (trou en Z) ;
le debout du bras Y a son trou en X, celui du bras X son trou en Y. Le coin étant partagé, la pièce
compte `longueur + largeur − 1` briques. Elle est posée sur Z=0 (centrée en X et Y) et mesure
`largeur × 8` en X, `longueur × 8` en Y et 8 en Z (fonds à 0, dessus à 8) : par exemple TC 5 x 3
fait 7 briques dans une boîte de 24 × 40 × 8 mm.

Chaque exécution place la pièce dans **son propre composant**, nommé d'après le corps (par exemple
`HackBrick C 2x2x1`), pour pouvoir la lier à une autre pièce avec une liaison.

Si le design contient déjà un corps de ce nom, le plugin prend le nom libre suivant
(`HackBrick C 2x2x1b`, `HackBrick C 2x2x1c`, …) au lieu d'écraser l'existant.

Chaque dimension va de **1 à 30** briques.


## Le bouton Clips

Le deuxième bouton, **Clips**, regroupe les pièces qui attachent les HackBricks les unes aux
autres. Le champ **Type** propose, dans l'ordre, **Clip A** (par défaut), **Clip** (`clip-x`),
**Locker** (la cheville) et **Clip M4**.

### Le clip (clip-x)

Le clip est un barreau de `4 × longueur` mm le long de X, fait de trois cônes coaxiaux (Ø 6,3 en
bout gauche, 5,0 puis 5,3 au centre, 6,5 en bout droit) ramenés à **3,2 mm d'épaisseur** (Z). Une
fente trapézoïdale le traverse dans l'épaisseur : **2,0 mm** au fond fermé (−X), **3,2 mm** à
l'ouverture (+X). Le champ **Longueur** (`length`, 2 à 8, défaut 3) donne sa longueur.

### Le clip A (clip-a)

Le clip A garde le même barreau de `4 × longueur` mm et les mêmes cônes (Ø 6,3 aux deux bouts,
5,0 puis 5,3 au centre), mais il est plus épais — **4,6 mm** — et sa fente est **étroite** :
**0,8 mm** au fond fermé (−X), **1,2 mm** à l'ouverture (+X). C'est la variante « serrée ».

### Le clip M4 (clip-m4)

Le clip M4 reprend le corps du clip A (4,6 mm d'épaisseur, fente 0,8 → 1,2 mm) et le perce d'un
trou traversant le long de X — Ø 3,0 mm au bout −X, Ø 3,6 mm au bout +X — avec un fraisage de
Ø 5,8 mm sur 3 mm à l'ouverture +X.

Chaque clip est centré sur l'origine et placé dans son propre composant (`HackBrick Clip 3`,
`HackBrick Clip A 3`, `HackBrick Clip M4 3`).

### Le locker

Le locker est un cylindre de Ø 5,1 mm dont la section est un trapèze qui s'élargit vers le haut :
1,8 mm en bas, 2,9 mm en haut ; les faces avant et arrière restent arrondies. Le champ
**Longueur** (`length`, 2 à 8, défaut 3) fixe sa hauteur : `4 × longueur − 1,8` mm, soit 10,2 mm
pour 3. La case **Renforcé** (`strong`) rend le locker un peu plus large — 2,0 mm en bas et
3,0 mm en haut — et perce en plus une encoche de 1,5 × 1,5 × 0,6 mm au centre du dessus.

Chaque locker est centré sur l'origine et placé dans son propre composant (`HackBrick Locker 3`,
`HackBrick Locker 3 strong`), comme les briques.


## Le bouton Screws

Le troisième bouton, **Screws**, contient la visserie : vis et écrous partagent un **filetage
trapézoïdal modélisé** (Custom Tr5.3x1.25, pas 1,25 mm), donc ils se vissent ensemble. Le champ
**Type** propose, dans l'ordre, **Vis à tête facile** (par défaut), **Écrou à tête facile**,
**Vis fraisée fendue** et **Écrou hexagonal** ; **Longueur** (2 à 8) ne concerne que les vis.

### Les vis

- **Vis fraisée fendue** (`screw_slot`) : tige filetée Ø5,3 mm de `4 × longueur + 3` mm, tête
  fraisée Ø6,8→5,2 sur 2 mm, fente 1 × 7 × 1,2 mm.
- **Vis à tête facile** (`screw_easy`) : même tige, tête à **4 lobes** (moyeu Ø8,2, lobes de
  pointe Ø~11) et col conique de raccord.

Les deux vis ont un petit bout lisse de **0,5 mm** à chaque extrémité, au **diamètre du fond de
filet** (Ø3,75) : le bout du haut guide l'écrou, celui du bas raccorde la tête. Le filet s'arrête
donc à 0,5 mm des deux bouts.

### Les écrous

- **Écrou hexagonal** (`nut_hex`) : 6 pans sur plats 8 mm, hauteur 4 mm, trou taraudé.
- **Écrou à tête facile** (`nut_easy`) : même tête à 4 lobes, hauteur 4 mm, trou taraudé.

Le filet est coupé par `solid.thread` (modélisé), avec 0,15 mm de jeu dans les écrous pour
l'impression FDM ; une vis et un écrou partagent la même désignation, donc ils s'assemblent.
Chaque pièce est centrée sur l'origine et placée dans son propre composant (`HackBrick Screw slot 3`,
`HackBrick Nut hex`, …).

> Remarque : la tête à 4 lobes est une reconstruction paramétrique (le STL importé d'origine
> n'était pas fourni).


## Placement automatique

Les trois boutons ont une case **Placer à côté** (cochée par défaut). Cochée, la pièce est comparée
aux autres corps du dessin : si sa boîte englobante chevauche la leur, elle est décalée par pas de
**8 mm vers +X** jusqu'à une place libre (des boîtes qui se touchent conviennent). La réponse donne
le décalage `offset`. Au-delà de 512 mm sans place, l'ajout est refusé.

En plus, les **briques** du bouton Bricks sont **posées sur Z=0** (centrées en X et Y) : un export
de plusieurs briques vers le slicer les met toutes sur le plateau. Les clips et la visserie restent
centrés sur l'origine.

Décoche la case pour poser la pièce exactement à l'origine, par exemple pour l'engager dans un
trou. Le contrôle se fait sur les **boîtes englobantes** : jamais de chevauchement, parfois un
décalage un peu plus grand que nécessaire.


## Dépôt et mises à jour

Dépôt : https://github.com/github-cyprien/hackbricks-plugin

`plugin.json` déclare `updates.github`. SolidCraft vérifie les nouvelles versions au démarrage et
une fois par jour. Le workflow `.github/workflows/ci.yml` construit, vérifie et teste chaque push,
et publie `hackbricks.zip` quand un tag de version est poussé.

Pour publier une mise à jour :

1. incrémente `version` dans `plugin.json` (par exemple `0.2.4`) ;
2. commit et push ;
3. pousse le tag correspondant : `git tag v0.2.4 && git push origin v0.2.4`.

Le tag doit correspondre exactement à `v` + `version`. SolidCraft proposera alors « Update to
0.2.4 » sur la carte du plugin.

## Prérequis

- Rust avec la cible WebAssembly :
  `rustup target add wasm32-unknown-unknown`
- `wasm-tools` : `cargo install wasm-tools`
- `solidcraft-cli` (fourni avec SolidCraft)

## Build

```sh
scripts/build.sh
```

Résultat :

- `dist/hackbricks/` : le paquet (`plugin.json`, `hackbricks.wasm`, `tests/`) ;
- `dist/hackbricks.zip` : le paquet sans les tests, à installer.

Sous Windows :

```powershell
powershell -ExecutionPolicy Bypass -File scripts\build.ps1
```

## Mettre à jour en une commande

```sh
scripts/update.sh
```

Le script enchaîne : build, `plugin check`, `plugin test`, puis `plugin.install` avec
`replace: true` dans le dossier de plugins de SolidCraft. Il passe `--keep-plugin-approvals` pour
que l'approbation soit enregistrée dans le dossier des plugins, partagée avec l'application.
L'installation ou le remplacement prend effet immédiatement, sans redémarrer SolidCraft. Il faut
`jq`, `wasm-tools` et `solidcraft-cli` (ou la variable `SOLIDCRAFT_CLI=/chemin/vers/solidcraft-cli`).

Pour une mise à jour distribuée via GitHub, incrémente aussi `version` dans `plugin.json` et pousse
un tag `v…` : SolidCraft proposera alors la mise à jour sur la carte du plugin.

## Rebuild à chaque sauvegarde (optionnel)

```sh
scripts/watch.sh
```

Il lance `update.sh` une première fois, puis le relance à chaque modification de `src/`, `tests/`,
`wit/`, `assets/` ou `plugin.json`. Nécessite `inotify-tools` (`inotifywait`). Ctrl+C pour arrêter.

## Vérifier et tester

```sh
solidcraft-cli plugin check dist/hackbricks
solidcraft-cli plugin test dist/hackbricks --require-cases
```

`plugin check` valide le manifeste, les permissions, les limites, la taille du paquet et le
composant WIT, sans exécuter le plugin. `plugin test` installe le paquet dans un dossier
temporaire et joue chaque cas de `tests/` sur une vraie session SolidCraft :

- `c-2x2x1` : C, 2 x 2 x 1 ;
- `c-2x2x2` : C, 2 x 2 x 2 ;
- `c-3x1x1` : C, 3 x 1 x 1 ;
- `lf-4x2` : LF, 4 x 2 ;
- `lf-3x3` : LF, 3 x 3 ;
- `l-2x2x1`, `l-2x2x2`, `l-3x2x3`, `l-1x1x1` : L, avec la paroi tournée à 90° ;
- `t-2`, `t-3`, `t-5` : T (Twist), rubans de 2, 3 et 5 briques alternées ;
- `tc-2-2`, `tc-3-4`, `tc-5-3` : TC (Twist Corner), deux bras partageant la brique de coin ;
- `clip-piece-2`, `clip-piece-3`, `clip-piece-default`, `clip-piece-8` : le clip (clip-x), à
  différentes longueurs ;
- `clip-a-2`, `clip-a-3`, `clip-a-8` : le clip A (fente étroite) ;
- `clip-m4-2`, `clip-m4-3`, `clip-m4-8` : le clip M4 (trou et fraisage) ;
- `clip-locker-2`, `clip-locker-3`, `clip-locker-strong-2` : le locker, sans puis avec la case
  **Renforcé** ;
- `clip-invalid-length`, `clip-invalid-type` : une longueur hors 2–8 ou un type inconnu est refusé ;
- `screw-slot-2`, `screw-slot-3`, `screw-slot-8` : vis fraisée fendue ;
- `screw-easy-2`, `screw-easy-3` : vis à tête facile ;
- `nut-hex`, `nut-easy` : écrous taraudés ;
- `screw-invalid-type` : un type de visserie inconnu est refusé ;
- `ground-brick` : une brique repose sur Z=0 (centrée en X/Y) pour un export slicer à plat ;
- `place-beside`, `place-beside-off`, `place-clip` : placement automatique sur un dessin déjà
  occupé (décalage de 8 mm, étape multiple, ou posé à l'origine si décoché) ;
- `invalid-family` : une famille inconnue est refusée.

Pour voir le détail d'un échec :

```sh
solidcraft-cli plugin test dist/hackbricks --json --out /tmp/hackbricks-tests
```

## Installer

Dans SolidCraft : **Preferences › Plugins › Install plugin…**, puis choisir
`dist/hackbricks.zip`. Les boutons **Bricks** et **Clips** apparaissent dans l'onglet Model.

## Modifier le plugin

| Fichier | Rôle |
|---|---|
| `plugin.json` | Manifeste : id, nom, version, commandes autorisées, entrées et formulaires. |
| `src/lib.rs` | Code : `execute(entry, params)` reçoit le nom de l'entrée et les valeurs du formulaire. |
| `wit/plugin.wit` | Contrat entre SolidCraft et le plugin, copié de SolidCraft 0.60.1. Ne pas modifier. |
| `tests/*.json` | Un cas de test par fichier : entrée, paramètres, réponse et modèle attendus. |
| `widgets-json.md` | Récapitulatif des widgets et annotations de champs JSON disponibles pour les plugins. |
| `scripts/` | Scripts de build Linux/macOS et Windows. |

Le plugin appelle, dans l'ordre :

1. `document.inspect` pour lire les noms de corps déjà présents ;
2. `plugin.preview` pour savoir si c'est un aperçu du dialogue ;
3. pour C et LF, chaque couche (Z) est découpée en rectangles : un rectangle plein donne
   **une seule** répétition à deux directions en X et Y, un LF en donne deux (le pied et la
   branche) ;
4. par rectangle : `solid.box` pour une brique, `solid.cone` deux fois pour le trou,
   `solid.chamfer` pour les douze arêtes, puis `solid.pattern.rectangular` en X et Y ;
5. pour L, S et U, le pied est une répétition X/Y, puis la brique de paroi est tournée de 90° avec
   `solid.move` (axe X) et répétée en X et Z (pas de 8 mm) ; les blocs de coin pleins, chanfreinés
   à 0,2 mm, sont répétés en X (un pour le L, deux pour le S et le U) ; le retour du S et du U est
   une répétition X/Y posée sur le bloc du haut ;
5 bis. pour T (et chaque bras de TC), deux répétitions au pas de 16 mm : les briques à plat (slots
   pairs) et les briques debout (slots impairs), tournées de 90° avec `solid.move` (axe Y, trou
   vers X pour un bras Y ; axe X, trou vers Y pour le bras X de TC) ;
6. `solid.combine` joint le pied, la paroi et les blocs de coin (ou les rectangles et couches de
   C et LF, les briques à plat et debout de T, ou les deux bras de TC qui partagent le coin) ;
7. `component.from_bodies` pour placer la pièce dans son propre composant.

Le bouton **Clips** suit sa propre voie. Pour les **clips** : trois `solid.cone` le long de X,
réunis par `solid.combine` en `join`, une boîte d'épaisseur (3,2 mm pour clip-x, 4,6 mm pour
clip-a et clip-m4) en `intersect`, puis une fente trapézoïdale taillée en `cut` par deux boîtes
tournées (`solid.move`, axe Z). Pour le **clip M4**, deux `solid.cone` de plus (le trou et le
fraisage) sont coupés en `cut`. Pour le **locker** : `solid.cylinder` pour le fût Ø 5,1 mm, deux
boîtes de coupe tournées (axe Y) pour les faces trapézoïdales, puis l'élargissement et l'encoche
de la version renforcée. Le tout finit dans un composant.

Le bouton **Screws** utilise `solid.thread` (filet modélisé) sur la tige de la vis et dans le trou
de l'écrou, puis `solid.cone`/`solid.cylinder` pour les têtes : la tête à 4 lobes est un moyeu et
quatre petits cylindres réunis par `solid.combine`.

En **aperçu** (case Aperçu), les trous et les chanfreins sont laissés de côté : la silhouette est la
même et le redessin est bien plus rapide. L'exécution réelle les ajoute.

Toutes ces commandes sont listées dans `runtime.commands` de `plugin.json`. Pour en ajouter une,
liste-la aussi, sinon l'exécution échoue avec `permission_denied`.
Découvrir les commandes disponibles :

```sh
solidcraft-cli commands
solidcraft-cli commands --id solid.box
solidcraft-cli exec solid.box '{"length":40,"width":20,"height":10}'
```

## Rappels

- Un plugin n'a **pas d'accès réseau** ; les fichiers passent par des permissions de dossiers.
- Une exécution est **un seul pas d'annulation** ; en cas d'erreur, tout est annulé.
- Une commande non listée dans `runtime.commands` provoque `permission_denied`.
- Si une limite est dépassée : `exhausted` (fuel, mémoire, temps, host calls).
- Le composant doit être construit pour `wasm32-unknown-unknown`, **pas** pour WASI.

Documentation de référence :

- Guide pas-à-pas : `docs/book/src/dev/plugins.md` du dépôt `tangency-labs/solidcraft`
- Référence complète : `docs/plugins.md`
- Template communautaire : `https://github.com/AlpDmr/solidcraft-plugin-template`
