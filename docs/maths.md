# Laboratoire de mathématiques

## Construire une figure

Chaque feuille s’ouvre initialement en **Construction**. Ce mode masque les fonctions et leurs tangentes, y compris dans le SVG. Le tracé part des points que vous placez.

1. Cliquez dans le repère pour ajouter A et B. Modifiez le nom ou les coordonnées dans la liste. Une saisie au clavier permet de placer précisément un point.
2. Choisissez un segment, une droite, un vecteur ou un cercle. Sélectionnez les deux points, puis **Tracer**. Pour un cercle, le premier point est le centre et le deuxième définit le rayon.
3. Déplacez un point en le faisant glisser. Les objets associés restent attachés. Supprimer un point retire également les tracés construits à partir de celui-ci.
4. Pour relier tous les points, sélectionnez **Ligne brisée**, **Polygone** ou **Courbe**. Le dernier choix interpole les points dans leur ordre de création par une spline de Catmull–Rom.
5. Pour changer le cadrage, activez la main et faites glisser le repère. Les boutons de zoom, quadrillage et recentrage agissent sur les deux axes. Les graduations s’adaptent au zoom.

Les deux flèches du bandeau annulent et rétablissent les modifications de la figure pendant cette session. La sauvegarde automatique conserve la construction éditable. Le bouton **SVG** exporte une image vectorielle du cadrage courant. Conservez la feuille originale pour pouvoir modifier la géométrie.

## Étudier une fonction

Dans **Fonctions**, saisissez le membre de droite, par exemple `a(x-2)^2 - 8`. Faites varier **a** et ajoutez éventuellement d’autres fonctions. Les expressions utilisent le point décimal et les angles en radians.

- Le paramètre **a** est commun aux six courbes possibles.
- **u** fixe l’abscisse de la tangente à la première courbe. **u** et **v** délimitent le tableau de valeurs, l’intégrale et la recherche d’un zéro. La recherche d’une intersection compare les deux premières fonctions.
- **Calcul polynomial** apparaît pour les expressions reconnues en x, de degré intermédiaire au plus 16, avec des exposants entiers compris entre 0 et 16 et une division possible par un scalaire non nul. Il affiche la forme développée réduite, la dérivée et une famille de primitives. Aux degrés 1 et 2, il donne les zéros réels. Au degré 2, il affiche également la factorisation réelle quand elle existe.

## Calculer

Dans **Calcul**, entrez par exemple `sqrt(9) + 2!` et validez avec Entrée ou **=**. Cliquez sur un résultat pour le réutiliser. Les vingt derniers calculs sont conservés dans la feuille.

Opérateurs et fonctions disponibles dans les deux modes de calcul

- `+`, `-`, `*`, `/`, `^`, `!`, parenthèses, constantes `pi`, `π` et `e`.
- `abs`, `round`, `floor`, `ceil`, `sqrt`, `ln`, `log` en base 10, `exp`.
- `sin`, `cos`, `tan`, `asin`, `acos`, `atan`.
- `min`, `max`, `mean` et `std` sur des nombres séparés par des virgules. L’écart type utilise la population entière.

## Précision et limites

Le calcul utilise des nombres réels en double précision, y compris pour les coefficients des polynômes. Vérifiez les résultats sensibles aux arrondis, par exemple une racine double. Les tracés échantillonnés peuvent manquer des variations rapides ou des discontinuités. La pente est estimée par différences finies, l’intégrale par la méthode de Simpson à 512 subdivisions et la racine par dichotomie avec contrôle du résidu. Utilisez un intervalle continu avec changement de signe. La dichotomie ne recense pas toutes les racines. Un tiret signifie que la méthode ne donne pas de valeur finie exploitable.

Les fonctions implicites générales, la 3D, les constructions angulaires, les transformations, le calcul matriciel et les unités restent à développer.

## Vérification technique

`node --test test/math.test.cjs` vérifie le calcul scalaire, les expressions refusées, les méthodes numériques, les transformations du repère, l’interpolation et le calcul polynomial. La grammaire vient de [mathjs](https://mathjs.org/docs/expressions/expression_trees.html). L’interpréteur local parcourt un arbre borné et accepte une liste fermée de fonctions et d’opérateurs. Il ne compile jamais l’entrée utilisateur en JavaScript. Les données de la figure sont stockées dans `meta.graph` et validées par Zod au chargement.
