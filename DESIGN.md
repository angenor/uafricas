# DESIGN.md — UAfricas, direction « Carnet de route »

> Source de vérité visuelle de **tout le site public** (née sur les activités, étendue le 2026-12-03).
> Seul le back-office `/admin/**` y échappe : il garde daisyUI.
> Skill de rappel : `.claude/skills/africans-interface` (recette + `audit-cliches.sh`).

## Identité
- Activité / cible : jeux, défis et concours pour comprendre la culture africaine. Tous publics : familles, scolaires, diaspora. Surtout sur mobile, souvent en 3G.
- 3 adjectifs : chaleureux · documenté · vivant — et surtout pas : « gadget » (ni effets d'interface générée, ni folklore).
- Références : le carnet de voyage tenu à la main (tirages photo, tampons, encre), le passeport.
- Direction retenue : **Carnet de route**, 2026-12-03. Planche : `specs/maquettes-activites/directions-visuelles.html`. Analyse : `specs/analyse-immersion-activites.md`.

## Couleurs
Ces valeurs sont celles PAR DÉFAUT des jetons `af-*` (`@theme` de `main.css`). `app.vue` pose `af-carnet af-carnet-texte` sur le `body` hors `/admin` ; le thème nuit `af-cinema` (Télé) redéclare les mêmes jetons. Les couleurs Tailwind brutes (`gray-*`, `amber-*`…) ne s'écrivent plus : un jeton `af-*` pour chaque usage.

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
- Barre supérieure et navigation comprises : Inter n'est plus servie hors back-office. `font-display` / `font-body` (Oswald, Open Sans) des écrans hérités sont redirigés vers Young Serif / Source Sans 3 sous `.af-carnet-texte`.

## Espacements, rayons, ombres
- Espacement : échelle Tailwind (base 4 px).
- Rayons : **2 valeurs**. `rounded-sm`/`rounded` (2–4 px) pour tuiles et tirages ; `rounded-lg` (8 px) pour boutons, feuilles et modales (boutons à 8 px depuis Goodways, 2026-12-25 ; les anciens se corrigent quand on les touche). Pas de `rounded-2xl`/`3xl`. Les pastilles rondes (`rounded-full`) restent pour avatars et compteurs.
- Ombres : aucune sur une carte posée. `shadow-sm` pour un tirage photo, `shadow-md` pour ce qui flotte (modale, feuille de correction). Jamais ombre + bordure épaisse sur le même bloc.

## Composants
- Kit : composants `components/jeu/**` existants, restylés par les jetons.
- Bouton primaire : aplat chocolat, texte crème, `rounded-lg`. Secondaire : filet encre 1 px. Fantôme : texte chocolat souligné au survol.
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
- Les bandeaux de module (photo + titre) gardent le titre sur la photo derrière un voile PLEIN (`bg-black/50`), sans dégradé, en attendant d'être redessinés.

## Éléments validés
- `specs/maquettes-activites/directions-visuelles.html`, direction A : arrivée dans un pays, épreuve « Quatre regards, un mot ».
