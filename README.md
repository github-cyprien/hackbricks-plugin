# HackBricks — plugin SolidCraft

Plugin **commande** pour SolidCraft. Il ajoute un bouton **Brick** dans l'onglet Model et le menu
HackBricks. Le formulaire demande :

- **Briques en largeur (X)** : nombre de briques le long de X ;
- **Briques en longueur (Y)** : nombre de briques le long de Y.

Il reproduit la brique du modèle d'origine (`hackbricks-models/hackbricks.sc`) : un bloc de
8 x 8 x 4 mm, percé d'un trou en sablier (deux cônes qui se rejoignent à 2,6 mm), avec des congés
de 0,4 mm sur ses douze arêtes extérieures, puis répété en grille. Les copies qui se touchent sont
jointes en un seul corps.

Les valeurs par défaut **1 x 3** reproduisent exactement le modèle d'origine (une rangée de trois
briques le long de Y). Pour une grille 2 x 4, mets largeur = 2 et longueur = 4.

Chaque exécution place la pièce dans **son propre composant**, nommé d'après le corps (par exemple
`HackBrick`), pour pouvoir la lier à une autre pièce avec une liaison.

Si le design contient déjà un corps nommé `HackBrick`, le plugin prend le nom libre suivant
(`HackBrick 2`, `HackBrick 3`, …) au lieu d'écraser l'existant.

## Dépôt et mises à jour

Dépôt : https://github.com/github-cyprien/hackbricks-plugin

`plugin.json` déclare `updates.github`. SolidCraft vérifie les nouvelles versions au démarrage et
une fois par jour. Le workflow `.github/workflows/ci.yml` construit, vérifie et teste chaque push,
et publie `hackbricks.zip` quand un tag de version est poussé.

Pour publier une mise à jour :

1. incrémente `version` dans `plugin.json` (par exemple `0.2.3`) ;
2. commit et push ;
3. pousse le tag correspondant : `git tag v0.2.3 && git push origin v0.2.3`.

Le tag doit correspondre exactement à `v` + `version`. SolidCraft proposera alors « Update to
0.2.3 » sur la carte du plugin.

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

- `basic-brick` : 1 x 3, le modèle d'origine ;
- `grid-2x4` : 2 x 4, la grille dans les deux directions ;
- `invalid-count` : un nombre de briques invalide est refusé ;
- `on-existing` : un design qui a déjà un corps `HackBrick` reçoit `HackBrick 2`.

Pour voir le détail d'un échec :

```sh
solidcraft-cli plugin test dist/hackbricks --json --out /tmp/hackbricks-tests
```

## Installer

Dans SolidCraft : **Preferences › Plugins › Install plugin…**, puis choisir
`dist/hackbricks.zip`. Le bouton **Brick** apparaît dans l'onglet Model et le menu HackBricks.

## Modifier le plugin

| Fichier | Rôle |
|---|---|
| `plugin.json` | Manifeste : id, nom, version, commandes autorisées, entrées et formulaires. |
| `src/lib.rs` | Code : `execute(entry, params)` reçoit le nom de l'entrée et les valeurs du formulaire. |
| `wit/plugin.wit` | Contrat entre SolidCraft et le plugin, copié de SolidCraft 0.60.1. Ne pas modifier. |
| `tests/*.json` | Un cas de test par fichier : entrée, paramètres, réponse et modèle attendus. |
| `scripts/` | Scripts de build Linux/macOS et Windows. |

Le plugin appelle, dans l'ordre :

1. `document.inspect` pour lire les noms de corps déjà présents ;
2. `solid.box` pour la brique de base ;
3. `solid.cone` deux fois pour le trou en sablier ;
4. `solid.fillet` pour les douze arêtes extérieures ;
5. `solid.pattern.rectangular` pour la grille en X et Y ;
6. `component.from_bodies` pour placer la pièce dans son propre composant.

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
