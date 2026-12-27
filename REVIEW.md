# Revue critique du plugin HackBricks

Revue du dépôt `hackbricks-plugin` (version `0.9.8`) sous trois angles : **organisation**, **syntaxe** et **cohérence**.

## Bilan global

Le plugin est globalement **sain, fonctionnel et bien testé** (75 tests d’intégration dans `tests/`, bonne maîtrise des algorithmes géométriques comme le découpage en rectangles et couches pour limiter les booléens). Il porte toutefois clairement les traces de **deux phases d’évolution** : un cœur initial propre et cohérent, suivi d’ajouts successifs empilés dans le même fichier.

### Points forts notables
- Algorithmes géométriques efficaces (`group_layers`, `rectangles`, `runs`) limitant le nombre d’opérations booléennes.
- Mode `preview` allégeant la géométrie (trous cylindriques simples, pas de chanfreins ni de filetages) pour garder une prévisualisation interactive.
- Syntaxe Rust moderne et lisible (Edition 2024, `let ... else`, `is_some_and`).
- Bonne couverture par 75 cas de test d’intégration JSON dans `tests/`.

---

## 1. Organisation et architecture

- **Monolithe de 4 588 lignes (`src/lib.rs`)** : 98 fonctions de premier niveau dans un seul fichier, sans aucun sous-module. Un découpage naturel serait : `commands`, `params`, `naming`, `placement`, `settings`, `bricks`, `attach`, `mount`, `gears`, `wheel`, `spring`, `cover`, `motors`.
- **Manifeste très dupliqué (`plugin.json`, 1 816 lignes)** : l’éclatement des anciennes entrées `part` / `attach` en entrées individuelles (`brick-*`, `attach-*`) a dupliqué tous les schémas JSON à la main, favorisant les dérives. Un script de génération ou un mécanisme de templates limiterait ce risque.
- **Conception « stringly-typed »** : familles, types de pièces, types de capots, moteurs et motifs circulent sous forme de `&str` / `String` au lieu d’`enum` Rust. Exemple le plus marquant : `canonical_body_name` (`src/lib.rs#L4329-L4406`), où les appelants *sérialisent* leurs paramètres dans une chaîne (`"hex strong h3"`, `"3 s8"`, `"CPC-5x4x3-1"`) uniquement pour que la fonction la *re-parse* avec `split_whitespace`, `strip_prefix('h')`, `split_once('-')` et `rsplit_once('-')`.
- **Fichiers parasites ou non référencés** :
  - `sg90_shaft.sc` (60 Ko) et `widgets-json.md` présents à la racine du dépôt.
  - 3 assets non référencés : `assets/icons/clip.svg`, `assets/icons/mount.svg`, `assets/mounts/breakout.png`.
  - `assets/motors/sg90_center.json` est embarqué via `include_str!` (`src/lib.rs#L694`), mais également copié dans le package via `cp -R assets` dans `scripts/build.sh#L19`.
- **Métadonnées de projet et scripts obsolètes** :
  - `Cargo.toml#L2-L3` conserve `name = "plugin"` et `version = "0.0.0"`.
  - `scripts/bump.sh#L17-L24` utilise une regex qui ne correspond plus à aucun titre de `plugin.json` et ne met pas à jour `solidcraft-workshop.json#L6`.

---

## 2. Syntaxe, duplications et détails Rust

La syntaxe Rust en elle-même est propre. Les défauts se concentrent sur la duplication de code et quelques incohérences locales :

### Duplications importantes
- `make_attach_preview` (`src/lib.rs#L3002-L3253`) duplique le parsing, le calcul de compensation de longueur, le nommage et la construction des JSON de sortie de `make_attach` / `make_clip_piece` / `make_screw_part` / `make_nut` / `make_locker`.
- `build_sg90_side_shaft_body` (`src/lib.rs#L581-L657`) et `build_sg90_motor_body` (`src/lib.rs#L892-L987`) sont très proches, avec des nombres magiques (`5.375`, `10.625`, `2.125`, `4.25`, `0.65`, `0.4`) et des ajustements de jointure non nommés (`0.01`, `0.02`).
- `wheel_size` (`src/lib.rs#L308-L324`) et `gear_teeth` (`src/lib.rs#L1419-L1435`) sont identiques à la liste de valeurs autorisées près.
- `settings_key` (`src/lib.rs#L1728-L1748`) réécrit le `match` de `setting_kind` (`src/lib.rs#L1760-L1794`) au lieu de l’appeler.
- Le double cône du trou en sablier est réécrit manuellement dans `make_wheel` (`src/lib.rs#L275-L284`), `build_gear_body` (`src/lib.rs#L1480-L1493`) et `build_cover_brick_x` (`src/lib.rs#L1286-L1304`) au lieu de réutiliser `hole()` (`src/lib.rs#L4248-L4274`).
- L’appel + validation de `component.from_bodies` est dupliqué 4 fois (`src/lib.rs#L294-L304`, `#L1402-L1412`, `#L2084-L2094`, `#L4080-L4090`).
- L’expression `((board_width + BRICK_SIZE + MOUNT_MARGIN) / BRICK_SIZE).ceil() * BRICK_SIZE` est recalculée 3 fois dans `make_mount` (`src/lib.rs#L2025-L2105`).
- La boucle de suffixe unique est dupliquée entre `unique_body_name` (`src/lib.rs#L4298-L4326`) et `unique_feature_name` (`src/lib.rs#L4409-L4439`).

### Helpers contournés et style
- Le helper `cut()` (`src/lib.rs#L2358-L2371`) existe mais est contourné à plusieurs endroits par des appels bruts à `run("solid.combine", ... "operation": "cut")` (`src/lib.rs#L3188`, `#L3351`, `#L3373`, `#L3513`, `#L3522`, `#L3551`, `#L3721`). Un helper `intersect()` manque également.
- Alias inutile : `let easy_extra = ...; let slot_extra = easy_extra;` (`src/lib.rs#L3456-L3457`).
- Test redondant `if matches!(kind, "clip_a" | "clip" | "clip_m4")` dans une branche qui ne matche déjà que ces trois valeurs (`src/lib.rs#L3209`, `#L3580`).
- Boucle `for sample in 0..=flank_segments { ... if sample == 0 { continue; } }` simplifiable en `1..=flank_segments` (`src/lib.rs#L1533-L1547`).
- Allocation inutile `vec![4.0, 12.0, 20.0, 28.0, 36.0]` au lieu d’un tableau (`src/lib.rs#L1016`).
- Comparaisons flottantes exactes (`(*x - 4.0).abs() < f64::EPSILON`, `== 0.0` sur `as_f64()` aux lignes `#L613`, `#L938`, `#L1808-L1812`).
- Constantes dispersées : certaines en tête de fichier (`HEX_STOCK_RADIUS`, `LOCKER_*`), d’autres dans les fonctions (`TEETH`, `AMPLITUDE`, `NUT_CHAMFER`), et de nombreuses valeurs encore en dur (`3.4`, `2.6`, `5.5`, `0.1`, `1.6`).
- Tests unitaires Rust quasi absents : seul `naming_tests` (`src/lib.rs#L4530-L4579`) est présent. Les fonctions pures (`rectangles`, `runs`, `group_layers`, `involute_gear_outline`, `smooth_shank_length`) gagneraient à être testées directement via `cargo test`.
- `.expect(...)` dans `save_remembered` (`src/lib.rs#L1910`) supposant un couplage implicite entre `last_settings_key` et `selector_field`.
- Caractère invisible **Word Joiner `U+2060`** dans `plugin.json#L830` (`"title": "Clip\u{2060}"`).

---

## 3. Cohérence (dont anomalies fonctionnelles potentielles)

1. **Versions minimales contradictoires** :
   - `plugin.json#L5-L6` : `min_host_version: "0.60.0"` et description `"Needs SolidCraft 0.60."`
   - `README.md#L36` : `"Requires SolidCraft 0.64 or later."`
   - `solidcraft-workshop.json#L8` : `min_app_version: "0.64.0"`
2. **Valeur par défaut divergente pour `LF`** :
   - `plugin.json#L121` (`brick-lf`) et `plugin.json#L1394` (`part`) : `default: 2`.
   - `src/lib.rs#L1944` : `count(params, "length", 4)?`.
3. **Permissions inutilisées dans `plugin.json`** : `document.metadata` (`#L18`) et `body.rename` (`#L28`) sont déclarées mais jamais appelées.
4. **Descriptions copiées-collées et documentation périmée** :
   - Dans `plugin.json`, `brick-c` / `brick-l` / `brick-s` / `brick-u` conservent des mentions propres aux anciennes entrées globales (`"(the X arm for TC)"`, `"(S, U)"`). Les descriptions `attach-*` décrivent encore toutes les autres variantes (`"Locker: wider..."` sur un écrou, `"Nuts: tighter thread..."` sur un locker).
   - Le commentaire de tête de `src/lib.rs#L1-L22` ne mentionne que `part` et `attach` (omet `gears`, `spring`, `motors`, `wheel`, `cover`).
   - `make_nut` (`src/lib.rs#L3775-L3776`) documente `(4, 8, 12, 16 or 20 mm)` alors que le code et `plugin.json` acceptent `1..=10` (4 à 40 mm).
   - `README.md#L21` parle d’un profil de dent trapézoïdal alors que `src/lib.rs#L1437` implémente une développante polygonale (`involute_gear_outline`).
5. **Mélange de langues et d’orthographe** :
   - Anglais/français : message d’erreur `"uncheck Placer à côté"` (`src/lib.rs#L4210`) alors que le libellé est `"Place beside"` ; identifiants `M4_FRAISE_*` / `fraise` (`src/lib.rs#L110`, `#L3543`) alors que les commentaires disent `countersink`.
   - Britannique/américain dans le même fichier (`centre` vs `center`, `millimetres` vs `color`).
6. **Conventions d’appels SolidCraft et réponses JSON hétérogènes** :
   - `axis` tantôt en chaîne (`"Z"`), tantôt en vecteur (`Z`) ; `operation` tantôt `"new_body"`, tantôt `"new"`.
   - Références de sketchs tantôt explicites (`"sketch": sketch`), tantôt implicites (`src/lib.rs#L603`, `#L927`).
   - `unique_feature_name` (`src/lib.rs#L4409`) n’est utilisé que pour `spring` et `sg90_center`, pas pour `wheel`, `gears`, `board_text` ou les supports SG90 (risque de collision de noms en prévisualisation répétée).
   - Formats de sortie variables selon les entrées (`body` vs `bodies`, présence ou non de `preview`, `offset`, `component`).
   - Axes inversés dans `make_mount` : `x_shift` déplace selon **Y** et `y_shift` selon **X** (`src/lib.rs#L56`), et `solid.box` prend `length`=X / `width`=Y alors que le domaine appelle `length`=Y / `width`=X.
   - `make_spring` (`src/lib.rs#L386`) ne réduit pas son échantillonnage en mode `preview` (contrairement à `wheel` et `gears`) : avec `spring_length = 30`, la prévisualisation génère ~3 900 points.
   - `count_range` (`src/lib.rs#L4456`) refuse les chaînes numériques (`"2"`), tandis que `wheel_size` et `gear_teeth` les acceptent.
   - `initial_dialog_values` (`src/lib.rs#L1796-L1842`) code en dur les valeurs par défaut de `plugin.json` : toute modification de défaut dans le manifeste casse silencieusement la restauration des réglages mémorisés.
   - `wheel` n’expose pas `remember` dans `plugin.json` et n’est pas géré dans `settings_key` / `remembered_params`, alors que `execute` tente génériquement de sauvegarder les réglages.

---

## 4. Optimisation de la création de structures

### Ce qui est déjà bien optimisé
- **`C` et `LF`** (`make_cells`, `src/lib.rs#L2552-L2596`) : regroupement des couches identiques (`group_layers`) puis découpage en rectangles maximaux contigus (`rectangles` / `runs`), permettant de bâtir chaque rectangle avec **une seule brique** suivie de `solid.pattern.rectangular`. Un bloc `C 10×10×3` (300 briques) ne coûte que 1 `brick_up` et 2 patterns.
- **`L`, `S`, `U`** (`make_vertical`, `src/lib.rs#L2708-L2807`) : pied, blocs de jonction, mur et retour sont tous répétés par `pattern` (3 à 5 unions au total).
- **`T` et `TC`** (`twist_arm`, `src/lib.rs#L2824-L2884`) : construction d’une paire `[plate + verticale]` répétée au pas de 16 mm.
- **Mode `preview`** : évite les chanfreins, filetages et trous coniques sur la majorité des briques et fixations.

### Principaux axes d’optimisation

#### 1. Regrouper les découpes booléennes séquentielles / privilégier les sketchs
- **Roues et engrenages (`64 mm` / `64 dents`)** : `make_wheel` (`src/lib.rs#L263-L285`) et `build_gear_body` (`src/lib.rs#L1465-L1494`) exécutent chacun jusqu’à **26 `solid.cone` (`operation: "cut"`) séquentiels** (13 trous × 2 cônes).
  - *Gain* : créer les cônes outils (ou répéter une paire via `solid.pattern.rectangular` avec `join: false`) puis effectuer **un seul `solid.combine` `cut`** groupé.
  - *Bonus `preview`* : `make_wheel` n’a aucun `if !preview` sur ses trous (contrairement à `build_gear_body`) et exécute donc les 26 découpes à chaque aperçu.
- **Écrou hexagonal (`nut_hex`)** (`make_nut`, `src/lib.rs#L3790-L3834`) : cylindre + 3 boîtes + 2 rotations + **3 `intersect` séquentiels**, puis trou.
  - *Gain* : 1 sketch (hexagone de 6 points + cercle central) + 1 `solid.extrude` (0 booléen pour la forme de base et le trou).
- **Fente des clips** (`make_clip_piece`, `src/lib.rs#L3451-L3530`) : 3 boîtes + 2 rotations + 1 booléen intermédiaire avant soustraction.
  - *Gain* : extruder un sketch trapézoïdal (4 points) directement comme outil de coupe.
- **Graduations des supports `M`** (`graduations`, `src/lib.rs#L2270-L2313`) : jusqu’à **6 appels `cut()` séparés** (4 faces + 2 bouts).
  - *Gain* : accumuler tous les cutters et exécuter **un seul `cut()`** final.
- **Locker renforcé** (`cut_locker_profile`, `src/lib.rs#L3318-L3384`) : 2 `cut()` successifs (flancs puis encoche) regroupables en un seul.
- **Molette `easy_knob`** (`src/lib.rs#L3894-L3927`) : 5 cylindres joints alors qu’un profil 2D extrudé (ou un seul lobe répété) réduit le nombre de booléens.

#### 2. Utiliser `pattern` sur les moteurs SG90 et capots
- **SG90** (`build_sg90_motor_body`, `src/lib.rs#L934-L954` ; `build_sg90_side_shaft_body`, `src/lib.rs#L610-L624`) : le motif `around` crée jusqu’à **11 briques individuellement** (22 cônes, 132 chanfreins recalculés) avant le `join`.
  - *Gain* : 1 brique prototype par rangée (avant + côtés) répétée par `pattern` (3 prototypes max au lieu de 11).
- **Capots (`CP`, `CPV`, `CPW`, `CPC`)** (`make_cover`, `src/lib.rs#L1060-L1228`) :
  - Les 4 coins sont générés 4 fois individuellement au lieu d’un coin répété en `2×2` via `solid.pattern.rectangular` (`spacing1 = width_mm - 8`, `spacing2 = length_mm - 8`).
  - `build_cover_box` crée jusqu’à **11 corps** (fond + 6 murs + 4 coins) puis les joint ; un profil rectangulaire creux extrudé pour le pourtour réduit fortement les unions.

#### 3. Ressort (`make_spring`) : éviter la polyligne de ~3 900 points
- Dans `make_spring` (`src/lib.rs#L380-L431`), `samples = spring * 64 + 24` génère `2 * (samples + 1)` points dans un unique `sketch.line`, **sans réduction en mode `preview`**. Pour `spring_length = 30`, cela représente **3 890 points** envoyés à SolidCraft à chaque aperçu.
- *Gain rapide* : réduire drastiquement la densité en mode `preview` (ou utiliser un zigzag/rectangle simple).
- *Gain structurel* : la sinusoïde est périodique tous les `4 mm` (`angle = FRAC_PI_2 * y`, soit 2 périodes par module de `8 mm`). Extruder une seule période (~32 segments) et la répéter via `solid.pattern.rectangular` (avec les deux ancrages aux extrémités) maintient un sketch minimal quelle que soit `spring_length`.

#### 4. Éviter les solides coïncidents en union booléenne (`TC`)
- Dans `make_twist_corner` (`src/lib.rs#L2900-L2921`), les deux bras construisent chacun la brique de coin `(0, 0)`, puis `join` fusionne deux géométries strictement superposées.
- En B-rep, les faces coïncidentes/chevauchantes sont plus lentes et plus fragiles numériquement. Faire démarrer le bras X à la cellule `1` (longueur `width - 1`) élimine ce doublon.

#### 5. Réduire les allers-retours WASM / `document.inspect`
À chaque exécution, plusieurs appels d’inspection traversent la frontière WASM :
- `is_preview()` → `plugin.preview` (`src/lib.rs#L3947`)
- `unique_body_name()` → `document.inspect(bodies: "names")` (`src/lib.rs#L4299`), appelé jusqu’à **3 fois** dans `make_mount` avec `opposite_mount = true` (`#L2002`, `#L2022`, `#L2048`)
- `unique_feature_name()` → `document.inspect(timeline: "summary")` (`src/lib.rs#L4410`)
- `settle_bodies()` → `document.inspect(bodies: true, measure: true)` (`src/lib.rs#L4103`), **toujours appelé** car `ground_z` est systématiquement `true`.

*Gain* : effectuer un seul `document.inspect` par exécution (mis en cache dans un contexte `BuildCtx`) et réserver `measure: true` aux cas où `place_beside` est actif avec d’autres corps existants.

### Priorités d’optimisation (meilleur ratio gain / effort)
- [ ] `make_spring` : alléger le mode `preview` (puis motif périodique de 4 mm).
- [ ] `make_wheel` : sauter/simplifier les trous en `preview`, et regrouper les `solid.cone` en un seul `cut` (idem dans `build_gear_body`).
- [ ] `graduations` (`M`) et `cut_locker_profile` : regrouper tous les cutters en un seul `cut()`.
- [ ] `nut_hex` et fente des clips : remplacer les cascades booléennes par un sketch + extrusion.
- [ ] SG90 et `cover` : remplacer les boucles de `brick_up` par des `pattern`, et supprimer le doublon de coin dans `TC`.
- [ ] Mettre en cache `document.inspect` dans un contexte d’exécution unique.

---

## 5. Développement, déploiement et CI/CD

### Ce qui est déjà bien fait
- **CI/CD solide (`.github/workflows/ci.yml`)** : `cargo fmt --check`, build WASM, téléchargement caché de `solidcraft-cli` (`0.64.0`), `plugin check`, `plugin test --require-cases`, vérification que le tag `vX.Y.Z` correspond à `plugin.json` et `updates.github`, puis publication automatique de la release GitHub.
- **Installation à chaud déjà scriptée (`scripts/update.sh#L33-L58`)** : utilise `plugin.install` avec `replace: true` et `--keep-plugin-approvals` pour remplacer le plugin sans le décharger ni redémarrer SolidCraft.

### Défauts et trous repérés
1. **Bug critique sous Windows (`scripts/build.ps1#L23`)** : `Compress-Archive` n’incluait que `plugin.json` et `$id.wasm` et **omettait `assets/`** (contrairement à `scripts/build.sh#L20`), ce qui faisait disparaître toutes les icônes et images de prévisualisation sur un build PowerShell *(corrigé)*.
2. **Parité Linux/Windows incomplète** : pas d’équivalents `update.ps1` ni `watch.ps1`.
3. **`scripts/bump.sh` incomplet** :
   - Ne met pas à jour `version` dans `solidcraft-workshop.json#L6`.
   - Contient une regex morte (`#L20`) ciblant d’anciens titres `HackBricks ... x.y.z`.
4. **Parsing JSON fragile** : `scripts/build.sh#L7` et `scripts/update.sh#L17` extrayaient `"id"` avec `sed` alors que `jq` est déjà requis *(corrigé)*.
5. **Trous dans `.github/workflows/ci.yml`** :
   - `cargo test` n’est jamais exécuté (`naming_tests` dans `src/lib.rs#L4530-L4579` n’est donc pas vérifié en CI).
   - Pas de `cargo clippy`.
   - Pas de vérification de cohérence entre `plugin.json` (`min_host_version: "0.60.0"`), `solidcraft-workshop.json` (`min_app_version: "0.64.0"` / `version`), `README.md` (`0.64`) et `SOLIDCRAFT_VERSION` (`0.64.0`).
   - Pas de cache Cargo (`target/` recompilé à chaque push).
6. **Aucune documentation dev dans `README.md`** : les prérequis (`wasm-tools`, `solidcraft-cli`, `jq`, `inotify-tools`) et l’usage des scripts ne sont pas documentés.

### Pourquoi la boucle locale était lente / pénible
- `Cargo.toml#L14-L17` active `lto = true` et `opt-level = "s"` sur `release`, et `scripts/build.sh#L13` compilait toujours en `--release`.
- `scripts/update.sh#L30` relançait systématiquement les **75 tests géométriques complets** (`--require-cases`) à chaque sauvegarde avant de réinstaller.
- `scripts/watch.sh#L20` n’avait **aucun debounce** ni filtre sur les fichiers temporaires d’éditeur, déclenchant des builds en cascade.

### Améliorations recommandées
- [x] **Mode rapide de dev** : profil Cargo sans LTO (`[profile.dev-wasm]`), flag `--dev` dans `scripts/build.sh`, flags `--dev` / `--no-test` / `--fast` dans `scripts/update.sh`.
- [x] **Durcir `scripts/watch.sh`** : mode `--fast` par défaut (option `--full`), debounce de 1 s et exclusion des fichiers temporaires d’éditeur.
- [x] **Inclure `assets` dans `scripts/build.ps1`** (en gardant `tests/` exclu).
- [x] **Remplacer `sed` par `jq`** pour lire `"id"` dans `scripts/build.sh` (avec fallback `sed`) et `scripts/update.sh`.
- [x] **Mettre à jour `scripts/bump.sh`** (mettre à jour `solidcraft-workshop.json` et retirer la regex morte).
- [x] **Compléter `.github/workflows/ci.yml`** (`cargo test`, `cargo clippy`, cache Rust, vérification de cohérence des versions).
- [ ] **Ajouter des équivalents Windows** (`scripts/update.ps1`, `scripts/watch.ps1`).
- [ ] **Documenter la section « Development » dans `README.md`** (ou exposer `dev`, `watch`, `test`, `release` via un `Makefile` / `justfile`).

---

## 6. Skills pour les agents IA

Le dépôt gagnerait à définir quelques **skills** dédiés (par ex. dans `.agents/skills/` ou équivalent selon l’outil utilisé) afin que les agents respectent systématiquement les conventions HackBricks / SolidCraft sans devoir tout redécouvrir dans les 4 588 lignes de `src/lib.rs` et les 1 816 lignes de `plugin.json`. Dans ce dépôt, ils sont regroupés sous `skills/` et référencés depuis `AGENTS.md`.

### Skills pertinents à créer
- [x] **`hackbricks-new-part` (ajouter / modifier une pièce ou une entrée)** :
  - Checklist de synchronisation entre `plugin.json` (schéma, icône, description sans copier-coller générique), `route_entry`, `settings_key` / `remembered_params` / `initial_dialog_values`, `canonical_body_name`, mode `preview` et tests JSON dans `tests/`.
  - Rappel des conventions physiques HackBricks (pas `8 mm`, hauteur `4 mm`, chanfrein `0.2 mm`, trou en sablier `3.4 → 2.6 → 3.4`, filetage `Custom Tr5.3x1.25`).
- [x] **`hackbricks-geometry-perf` (optimisation CAO / SolidCraft)** :
  - Règles pour limiter les booléens : privilégier `solid.pattern.rectangular`, regrouper les cutters dans un seul `cut()` / `join()`, éviter les solides coïncidents en union, alléger systématiquement le mode `preview` (trous, chanfreins, densité des polylignes), utiliser `unique_feature_name()` pour les sketchs, et limiter les `document.inspect`.
- [x] **`hackbricks-dev-workflow` (build, test, déploiement à chaud)** :
  - Commandes `scripts/update.sh --fast`, `scripts/watch.sh`, `scripts/build.sh`, `solidcraft-cli plugin check/test`, et `cargo test`.
  - Explication du format des tests JSON dans `tests/` (fixtures attendues, `bbox`, `volume_mm3`, cas d’erreur).
- [x] **`hackbricks-release` (release et cohérence des versions)** :
  - Checklist de mise à jour conjointe de `plugin.json` (`version`, `min_host_version`), `solidcraft-workshop.json` (`version`, `min_app_version`), `README.md`, `ci.yml` (`SOLIDCRAFT_VERSION`), `cargo fmt`, `cargo test`, `scripts/build.sh` et création du tag `vX.Y.Z`.
- [x] **`solidcraft-plugin-api` (référence commandes & WIT)** :
  - Résumé des commandes SolidCraft déclarées dans `plugin.json`, conventions `axis` / `operation` / `sketch`, et usage des capacités `commands@0.2` et `dialog@0.1` (notamment le format des patches retournés par `update_fields`).

---

## Plan de refactoring recommandé

### 1. Corrections rapides (impact immédiat)
- [x] Aligner `min_host_version` entre `plugin.json`, `README.md` et `solidcraft-workshop.json`.
- [x] Corriger la valeur par défaut de `LF` (`2` vs `4`).
- [x] Supprimer le caractère invisible `U+2060` dans `"Clip"`.
- [x] Retirer les capacités inutilisées `document.metadata` et `body.rename` de `plugin.json`.
- [x] Corriger `"Placer à côté"`, les descriptions copiées-collées de `plugin.json` et les docstrings périmées.
- [x] Nettoyer `Cargo.toml` (`name` / `version`) et retirer les assets sans référence.

### 2. Factorisation légère
- [x] Utiliser `cut()` / `join()` partout, ajouter `intersect()` et un helper commun pour `component.from_bodies`.
- [x] Extraire `row_spacing` dans `make_mount`.
- [x] Faire appeler `setting_kind()` par `settings_key()`.
- [x] Paramétrer `hole()` par l’axe et le réutiliser dans `wheel`, `gears` et `cover`.
- [x] Réduire `samples` dans `make_spring` en mode `preview`.
- [x] Utiliser `unique_feature_name()` pour les sketchs de `wheel`, `gears`, `board_text` et des supports SG90.

### 3. Outillage & CI/CD
- [x] Ajouter `[profile.dev-wasm]`, `--dev`, `--no-test`, `--fast` et le debounce dans `scripts/watch.sh`.
- [x] Corriger `scripts/build.ps1` pour inclure `assets/` dans le zip.
- [x] Remplacer `sed` par `jq` dans `scripts/build.sh` et `scripts/update.sh`.
- [x] Mettre à jour `scripts/bump.sh` et compléter `.github/workflows/ci.yml`.
- [x] Créer les skills agents décrits en section 6.

### 4. Structuration durable
- [x] Découper `src/lib.rs` en modules thématiques.
- [x] Remplacer les chaînes par des `enum` (en particulier pour `route_entry` et `canonical_body_name`).
- [x] Mutualiser ou générer les schémas répétitifs de `plugin.json`.
- [x] Ajouter des tests unitaires Rust pour la logique géométrique pure.
