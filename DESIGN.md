# DESIGN.md — UAfricas, univers des activités

> Source de vérité visuelle des **activités** (`pages/activites/**`, `components/jeu/**`, gabarit `africans-jeu`).
> Le reste de la plateforme suit la refonte « Africans » (jetons `af-*`, Inter) décrite dans `app/assets/css/main.css`.

## Identité
- Activité / cible : jeux, défis et concours pour comprendre la culture africaine. Tous publics : familles, scolaires, diaspora. Surtout sur mobile, souvent en 3G.
- 3 adjectifs : chaleureux · documenté · vivant — et surtout pas : « gadget » (ni effets d'interface générée, ni folklore).
- Références : le carnet de voyage tenu à la main (tirages photo, tampons, encre), le passeport.
- Direction retenue : **Carnet de route**, 2026-12-03. Planche : `specs/maquettes-activites/directions-visuelles.html`. Analyse : `specs/analyse-immersion-activites.md`.

## Couleurs
La bascule tient dans la classe **`af-carnet`** (même mécanisme que `af-cinema`) : elle redéclare les jetons `af-*`, aucun composant n'a deux jeux de classes.

| Rôle | Jeton | Valeur | Usage |
|---|---|---|---|
| Fond | `--color-af-fond` | `#F1EADC` | papier du carnet |
| Surface | `--color-af-surface` | `#FFFDF8` | tirages, cartes, feuilles, champs |
| Texte | `--color-af-encre` | `#2A251E` | titres, encre (12,7:1 sur le papier) |
| Texte courant | `--color-af-corps` | `#4A4238` | paragraphes (8,3:1) |
| Texte secondaire | `--color-af-atone` | `#6E6352` | métadonnées, crédits (4,9:1) |
| Inactif | `--color-af-atone-2` | `#A39782` | placeholders, cases vides — jamais du texte à lire |
| Bordure | `--color-af-bordure` | `#DDD1BB` | filets, contours de tuile |
| Primaire | `--color-af-chocolat` | `#A74916` | actions principales, une par écran |
| Tampon | `--color-af-tampon` | `#8E2F1A` | tampons, cachets, mentions manuscrites |
| Accent de jeu | `--color-af-orange` | `#FF8746` | pastilles, progression, bouton d'appel sur fond sombre ; texte encre dessus, jamais blanc |
| Récompense | `--color-af-or` | `#FFC24B` | étoiles, score — jamais en texte sur le papier |
| Duel / défi | `--color-af-indigo` | `#2B2D6E` | inchangé |
| Juste / faux | `--color-af-vert` / `--color-af-faux` | `#1C8C1C` / `#B3261E` | toujours doublés d'une icône ou d'un mot |

Mode sombre : non pour le carnet. Le Musée de nuit reste possible plus tard pour les Découvertes.

## Typographie
- Titres (`h1`–`h3` dans le carnet) : **Young Serif** 400, une seule graisse, jamais de gras synthétique.
- Texte : **Source Sans 3** 400 / 600 / 700.
- Chiffres du HUD et des classements : Source Sans 3 en `tabular-nums`.
- Échelle : 12 / 14 / 16 / 18 / 22 / 28 / 36. Interlignage texte 1.5, titres 1.15.
- Hors des pages d'activités, la barre supérieure et la navigation gardent Inter (dimensionnées au pixel contre elle).

## Espacements, rayons, ombres
- Espacement : échelle Tailwind (base 4 px).
- Rayons : **2 valeurs**. `rounded-sm`/`rounded` (2–4 px) pour tuiles, boutons, tirages ; `rounded-lg` (8 px) pour feuilles et modales. Pas de `rounded-2xl`/`3xl`. Les pastilles rondes (`rounded-full`) restent pour avatars et compteurs.
- Ombres : aucune sur une carte posée. `shadow-sm` pour un tirage photo, `shadow-md` pour ce qui flotte (modale, feuille de correction). Jamais ombre + bordure épaisse sur le même bloc.

## Composants
- Kit : composants `components/jeu/**` existants, restylés par les jetons.
- Bouton primaire : aplat chocolat, texte crème, `rounded`. Secondaire : filet encre 1 px. Fantôme : texte chocolat souligné au survol.
- Icônes : FontAwesome (déjà global), style plein, une seule taille par contexte.
- Tampon : SVG (cercle double, nom du pays en Oswald capitales, date) en `af-tampon`, posé de travers (−8° à −14°).

## Images et illustrations
- Photos réelles, créditées (auteur · licence · source), recadrées sans filtre ni retouche de couleur.
- Un tirage = photo + liseré blanc 8 px + crédit dessous, rotation ±1° au plus, et seulement pour une photo à la une (pas sur une grille de réponses).
- Le texte ne se pose jamais sur une photo à travers un voile dégradé : il va sous la photo ou dans un bloc plein.
- Illustrations : SVG à trait simple (griot, habitants), un seul style.

## Mouvement
- 150–300 ms, `ease-out`. Le mouvement accompagne une action : le pion voyage, le tampon frappe (`tampon-pose`), le paquet s'ouvre, la page tourne.
- Interdits : rebond décoratif (`animate-bounce`), pulsation hors chargement, flou animé, lueur.
- `prefers-reduced-motion` : état final sans transition.
- `animate-pulse` réservé aux squelettes de chargement.

## Interdits (clichés d'interface générée)
- Dégradés décoratifs (`bg-gradient-*`, `bg-linear-*`), texte en dégradé.
- Flou et verre dépoli (`backdrop-blur`, `blur-*`), halos lumineux.
- Arrondis XXL, ombres larges sur chaque carte.
- Émojis en guise d'icônes ou de puces.
- Clichés africains : motif wax en fond, coucher de soleil sur la savane, typographie « tribale ».

## Voix et ton
- Le griot parle, l'interface se tait : peu de texte d'interface, des verbes (« Partir », « Valider », « Continuer »).
- Des retours précis plutôt que des superlatifs : « Le fonio pousse en 60 jours » plutôt que « Incroyable ! ».
- À éviter : « Découvrez », « immersif », « révolutionnaire », « en quelques clics ».

## Hors périmètre pour l'instant
- La carte du Tour d'Afrique et le Puzzle gardent leur fond nuit (aplat `#12241a`) : la carte « papier » viendra avec la suite du 025.
- Les modales téléportées héritent des couleurs du carnet (classe sur le `body`) mais pas de ses polices.

## Éléments validés
- `specs/maquettes-activites/directions-visuelles.html`, direction A : arrivée dans un pays, épreuve « Quatre regards, un mot ».
