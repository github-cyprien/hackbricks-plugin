# Widgets et champs JSON des plugins SolidCraft

Ce fichier récapitule **ce qu'un plugin peut demander à SolidCraft d'afficher** : les widgets des
panneaux et, surtout, les champs du **dialogue d'un bouton de commande** (le formulaire qui
s'ouvre quand on clique sur une entrée). Un plugin ne fournit **aucun code d'interface** : il
déclare des données (un schéma JSON et, pour les panneaux, un arbre de widgets) et l'app les
dessine.

Sources : `wit/plugin.wit` de ce dépôt (contrat WIT, interface `ui`), et `docs/plugins.md` du
dépôt `tangency-labs/solidcraft` (version 0.60.1).

---

## 1. Widgets de panneaux (capacité `ui@0.1`)

Pour un panneau ancré ou un espace de travail. Le plugin déclare son interface via
`runtime.ui` dans `plugin.json` et exporte le monde `panel-plugin` / `panel-dialog-plugin`.

### Widgets (`widget` dans le WIT)

| Widget | Rôle |
|---|---|
| `group` | Conteneur qui empile des enfants (index dans `layout.nodes`) |
| `tabs` | Onglets, chacun avec un label et un enfant |
| `split` | Deux zones, vertical ou horizontal |
| `toolbar` | Barre de boutons |
| `button` | Bouton qui lance une entrée du plugin |
| `form` | Formulaire de champs interactifs |
| `item-list` | Liste plate |
| `item-tree` | Arbre |
| `table` | Tableau : colonnes, sélection (aucune/simple/multiple), édition |
| `chart` | Courbe (`line`), barres (`bar`) ou nuage de points (`scatter`) |
| `text` | Texte |
| `progress` | Barre de progression |
| `empty-state` | Message affiché quand il n'y a rien à montrer |

Les dispositions sont **plates** : les nœuds désignent leurs enfants par index (`layout.root`,
`layout.nodes`). Les données passent par `ui.set-data` (chemins du type `/tools/3/dia`) ; les
actions remontent par `ui-provider.on-event` (types d'événement : `press`, `select`, `edit`,
`change`, `enter`, `exit`).

### Champs d'un `form` de panneau

`number`, `length`, `angle`, `text`, `toggle`, `choice`, `selection`. Chaque champ a une clé, un
label, un type, des choix (pour `choice`) et, facultativement, une entrée `on-change` (absente =
lecture seule).

---

## 2. Champs du dialogue d'un bouton (JSON Schema)

C'est ce qu'utilise ce plugin. Le formulaire est le `input_schema` de l'entrée, dans
`plugin.json`. Un JSON Schema standard, plus des annotations `x-solidcraft-*`.

### Types et contraintes utiles

- `integer`, `number`, `string`, `boolean`, `array`, `object` ;
- `title`, `description` (infobulle), `default`, `minimum` / `maximum`, `minItems` / `maxItems`,
  `required` ;
- `enum` : liste de valeurs, devient une liste déroulante qui affiche **les valeurs** ;
- `oneOf` : options `{"const": valeur, "title": texte, "description": ...}`, la liste déroulante
  affiche **les titres** et le plugin reçoit la valeur ;
- `readOnly: true` : **à ne pas utiliser** dans SolidCraft : il ne sait pas le dessiner et refuse
  alors tout le dialogue (« Cette entrée doit être lancée depuis l'agent ou la ligne de
  commande »). `plugin check` ne le signale pas ; seul le dialogue le révèle.

### Annotations `x-solidcraft-*` (dialogue)

| Annotation | Emplacement | Effet |
|---|---|---|
| `x-solidcraft-field-order: "declared"` | racine `input_schema` | ordonner les champs comme dans `properties` (sinon : requis d'abord, puis alphabétique) |
| `x-solidcraft-visible-when` | champ | **masquer** le champ et **retirer sa clé** des valeurs envoyées, selon une condition sur le frère |
| `x-solidcraft-enabled-when` | champ | **griser** le champ (visible, valeur conservée et envoyée) |
| `x-solidcraft-section` | champ | titre de section au-dessus du champ ; `""` dessine un simple séparateur |
| `x-solidcraft-sections: "collapsible"` | racine | permet de replier chaque section (jusqu'au titre ou séparateur suivant) |
| `x-solidcraft-unit-from` | champ `number` | afficher après le nombre l'unité choisie dans un autre champ (ex. mm/in) |
| `unit: "mm"` | champ `number` | champ de longueur : touches dans les unités du dessin, saisie d'expressions, le plugin reçoit des mm |
| `x-solidcraft-help` | champ | lien « En savoir plus » sous le champ (URL https avec nom de domaine) |
| `x-solidcraft-font: true` | champ `string` | liste des polices installées (filtrable à la saisie) |
| `x-solidcraft-grant: "read"` | champ dossier | demander l'accès lecture au dossier choisi (uniquement avec le groupe `file`) |
| `x-solidcraft-selection` | champ `array` | sélection dans la vue (profils, arêtes, faces, corps, points et courbes d'esquisse) |
| `x-solidcraft-when` | option d'un `oneOf` | n'offrir cette option que si la condition est vraie |
| `x-solidcraft-defaults` | champ | valeur par défaut conditionnelle : `[{"when": condition, "value": ...}]` |
| `x-solidcraft-icon` | racine ou option | icône **SVG** (bouton, menu, en-tête du dialogue, option) |
| `x-solidcraft-image` | option | **photo PNG/JPEG** de l'option (vignette + grande image), jusqu'à 512 Kio / 1024 × 1024 |
| `x-solidcraft-swatch` | option | pastille matière PNG/JPEG dont les couleurs sont conservées, ≤ 64 Kio / 256 × 256 |
| `x-solidcraft-preview: false` | racine | retirer la case **Aperçu** du dialogue |

### Conditions (`visible-when`, `enabled-when`, `when`, `defaults`)

Un contrôleur doit être une **propriété sœur scalaire**. Une seule forme par condition (pas
d'expression) :

```json
{"field": "storage", "eq": "drawers"}
{"field": "storage", "in": ["shelves", "drawers"]}
{"all": [condition, ...]}   /* vrai si toutes vraies ; liste vide = vrai */
{"any": [condition, ...]}   /* vrai si au moins une vraie ; liste vide = faux */
{"not": condition}
```

Règles :

- un champ **masqué** (`visible-when` faux) n'est **pas requis** et sa clé n'est **pas envoyée**,
  même si un programme la fournit ;
- un champ **grisé** (`enabled-when` faux) garde sa valeur et l'envoie ;
- un contrôleur absent ou masqué ne satisfait ni `eq` ni `in` ;
- `x-solidcraft-when` sur une option : si le choix courant devient indisponible, le dialogue
  choisit un défaut conditionnel, sinon la première option disponible ;
- les conditions sont vérifiées au chargement (propriétés inconnues, types, boucles de
  dépendance) ; `solidcraft-cli plugin check` les signale.

### Images et icônes : SVG ou PNG ?

- **Icône** (`x-solidcraft-icon`) : **SVG** uniquement, sous-ensemble strict (palette de rôles,
  `viewBox="0 0 64 64"`, pas de texte ni de raster), ≤ 64 Kio.
- **Photo d'option** (`x-solidcraft-image`) : **PNG/JPEG**, couleurs conservées,
  ≤ 512 Kio et ≤ 1024 × 1024 px (512 × 512 recommandé). C'est ce qu'utilisent les familles de ce
  plugin.
- **Pastille** (`x-solidcraft-swatch`) : PNG/JPEG, ≤ 64 Kio, ≤ 256 × 256 px (128 × 128 conseillé).
- Les images ne font pas partie du hash d'approbation : les changer ne change que l'affichage.

### Champs calculés (hook `dialog@0.1`)

Les conditions déclaratives suffisent pour du visible/enabled/choix. Pour une valeur **calculée**
(taille déduite d'un diamètre, liste construite à partir d'un fichier), une entrée peut déclarer
`"dialog_hook": true` et exporter `dialog-provider.update-fields`. Le hôte renvoie un objet
`{champ: {visible?, enabled?, choices?, default?, value?, hint?}}`. Aucun champ ne peut être
ajouté et le schéma reste roi ; un `hint` s'affiche sous le champ tant que la réponse tient.

### Aperçu et exécution

- Un dialogue de commande **édite** un aperçu : si la case **Aperçu** est cochée, le plugin tourne
  sur une **copie jetable** du dessin pendant la saisie (rien n'est conservé). L'entrée peut le
  savoir via la commande `plugin.preview` (`{"preview": true}`), sans droit particulier.
- `"x-solidcraft-preview": false` retire la case : rien ne tourne avant **Exécuter**.
- **Exécuter** est une seule étape d'annulation ; en cas d'erreur, tout est annulé.

---

## 3. Ce qu'il n'y a **pas**

Pas de zone libre, de pied de page ni de positionnement arbitraire dans le dialogue : on ne peut
placer un texte qu'en **champ** (en fin de liste, pour simuler un pied de page) ou via une
**section**. Pour un bouton secondaire ou un texte dans un coin, il faut un **panneau** `ui@0.1`
(qui, lui, se dessine finement mais demande un plugin de panneau).

Pour indiquer la version sans bloquer le dialogue, la mettre dans le `title` de la racine du
`input_schema` (affiché en en-tête) ou dans un `label` de slot ; pas dans un champ `readOnly`.

Pas de texte rich : `text` est du texte brut.

---

## 4. Exemple minimal (les familles de ce plugin)

```json
"input_schema": {
  "type": "object",
  "title": "HackBricks 0.4.0",
  "x-solidcraft-icon": "assets/logo.svg",
  "x-solidcraft-field-order": "declared",
  "properties": {
    "family": {
      "type": "string", "title": "Famille", "default": "C",
      "oneOf": [
        {"const": "C",  "title": "C (Cube, 3 dimensions)", "x-solidcraft-image": "assets/families/C.png"},
        {"const": "LF", "title": "LF (L à plat, 2 dimensions)", "x-solidcraft-image": "assets/families/LF.png"}
      ]
    },
    "length": {"type": "integer", "title": "Longueur (Y)", "default": 2, "minimum": 1, "maximum": 30},
    "width": {
      "type": "integer", "title": "Largeur (X)", "default": 2, "minimum": 1, "maximum": 30,
      "x-solidcraft-visible-when": {"field": "family", "in": ["C", "LF"]}
    },
    "height": {
      "type": "integer", "title": "Hauteur (Z)", "default": 1, "minimum": 1, "maximum": 30,
      "x-solidcraft-visible-when": {"field": "family", "in": ["C", "L", "S", "U"]}
    }
  }
}
```
