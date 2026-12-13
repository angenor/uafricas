---
name: africans-interface
description: Use before creating, restyling or reviewing any screen, page, component, modal, card or CSS in uafricas_frontend (Nuxt, Tailwind v4) — especially pages/activites/**, components/jeu/**, the africans-jeu layout, or when a request says "rendu", "design", "UI", "plus propre", "ça fait IA", "moins générique", "élégant". Also use when an edit adds Tailwind classes such as rounded-xl, shadow-lg, gradient, blur, font-extrabold, scale or raw colors.
---

# Interface UAfricas : « Carnet de route » sans clichés

## Ce que la skill impose

Avant la première modification d'interface de la session, **dire à l'utilisateur en une ligne** :
« Je travaille sur l'interface : j'applique DESIGN.md (Carnet de route) et je lancerai l'audit des clichés avant de conclure. »

Puis suivre la recette ci-dessous. La source de vérité reste `DESIGN.md` à la racine : le relire s'il a changé depuis la dernière lecture.

## Recette, dans l'ordre

1. **Situer l'écran.**
   - Tout le site public (accueil, modules, compte, activités, gabarits `africans`, `africans-jeu`, `default`, `auth`) → direction **Carnet de route** : papier, encre, Young Serif pour h1–h3, Source Sans 3 pour le reste. `app.vue` pose `af-carnet af-carnet-texte` sur le `body` : ne pas les reposer dans un composant.
   - Télé (`africans-cinema`) → même vocabulaire, jetons redéclarés en nuit par `.af-cinema`.
   - Back-office `/admin/**` → daisyUI, hors de cette skill.
2. **Réutiliser avant de créer.** Chercher dans `components/jeu/` (`EnTeteJeu`, `BoutonJeu`, `EtatVide`, `CarteEpreuve`, `BarreAction`, `TuileActivite`…) et `components/africans/`.
3. **Écrire avec ce vocabulaire seulement :**

| Besoin | Classes à employer |
|---|---|
| Fond, carte, feuille | `bg-af-fond`, `bg-af-surface`, filet `border border-af-bordure` |
| Texte | `text-af-encre` (titres), `text-af-corps` (paragraphes), `text-af-atone` (métadonnées) |
| Action principale (une par écran) | aplat `bg-af-chocolat text-af-surface rounded` |
| Action secondaire | `border border-af-encre rounded` ; fantôme : `text-af-chocolat hover:underline` |
| Juste / faux | `text-af-vert` / `text-af-faux` **+ icône ou mot** |
| Rayons | `rounded-sm` / `rounded` (tuiles, boutons) · `rounded-lg` (feuilles, modales) · `rounded-full` (avatars, compteurs) |
| Ombres | aucune sur une carte posée · `shadow-sm` tirage photo · `shadow-md` ce qui flotte |
| Graisses | `font-normal` 400, `font-semibold` 600, `font-bold` 700 — rien au-delà (Source Sans 3 n'en charge pas plus) |
| Titres h1–h3 | balise sémantique seulement ; la police et la graisse viennent du CSS (`.af-carnet-texte :is(h1,h2,h3)`) |
| Chiffres (score, rang, HUD) | `tabular-nums` |
| Mouvement | 150–300 ms `ease-out`, lié à une action ; `animate-pulse` réservé aux squelettes |
| Photo | réelle, créditée, sans voile dégradé ; le texte va dessous ou dans un bloc plein |
| Texte d'interface | verbes courts (« Partir », « Valider », « Continuer »), retours précis |

4. **Ne jamais écrire** : dégradés (`bg-gradient-*`, `bg-linear-*`, texte en dégradé), flou ou verre (`backdrop-blur`, `blur-*`, `drop-shadow`), `rounded-xl` et au-delà ou `rounded-[14px]`, `shadow-lg` et au-delà, `font-extrabold` / `font-black`, `hover:scale-*` / `scale-[1.0x]` / `animate-bounce` / `animate-ping`, `ring-4` et plus, couleurs Tailwind brutes (`text-gray-600`, `bg-amber-100`…) au lieu des jetons, émojis comme icônes, « Découvrez / immersif / Incroyable ».
   Exception unique : `bg-white/NN`, `text-white`, `bg-black/NN` **posés sur un média ou un fond nuit** (carte du Tour, Puzzle, vidéo), là où la couleur doit rester blanche quel que soit le thème.
5. **Auditer avant de conclure :**

```bash
bash .claude/skills/africans-interface/audit-cliches.sh            # périmètre activités
bash .claude/skills/africans-interface/audit-cliches.sh $(cd uafricas_frontend/app && ls -d pages/* components/* layouts | grep -v admin)  # tout le site public
bash .claude/skills/africans-interface/audit-cliches.sh pages/medias # un autre dossier, relatif à uafricas_frontend/app
```

   Aucune nouvelle ligne ne doit venir des fichiers touchés. Relire à la main les `animate-pulse` et les `couleur brute` signalés.
6. **Regarder le rendu** dans le navigateur (mobile 375 px et bureau) avant de dire « fini ».

## Rationalisations à refuser

| Pensée | Réponse |
|---|---|
| « Un `rounded-xl` / `shadow-lg` rend la carte plus moderne » | C'est précisément le cliché retiré ; deux rayons, pas d'ombre posée. |
| « `scale` au survol donne du peps » | Le mouvement accompagne une action, pas un survol. |
| « `font-extrabold` pour faire ressortir le score » | 700 est la graisse maximale chargée ; utiliser la taille et `text-af-chocolat`. |
| « Le composant existant a déjà ces classes, je reste cohérent » | Cohérent avec DESIGN.md, pas avec la dette : corriger les classes de la zone touchée. |
| « Juste un dégradé léger sous le titre de la photo » | Le texte ne se pose jamais sur une photo à travers un voile. |
| « L'utilisateur est pressé, l'audit attendra » | L'audit prend 2 s ; on le lance. |

## Signaux d'alerte

Vous venez d'écrire une classe avec `gradient`, `blur`, `xl`, `2xl`, `extrabold`, `scale`, `bounce`, `ping`, un nombre de couleur Tailwind (`-500`), ou un émoji → arrêter, reprendre le tableau de l'étape 3.
