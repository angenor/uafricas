# 015 — Internationalisation du front-office (clé-valeur administrable)

Brief partagé par tous les sous-agents. **Ce fichier fait foi** : contrat d'API, conventions de clés, découpage. Ne pas s'en écarter sans le signaler dans son rapport.

## Objectif

Le front-office (pages publiques + espace membre) devient multilingue. Français = langue source et de repli, anglais livré d'emblée, toute nouvelle langue ajoutable **depuis le back-office sans redéploiement** (clé → valeur par langue). Le back-office (`/admin/**`) reste en français.

## Décisions actées

1. **`vue-i18n` v11 en direct** (plugin Nuxt maison), PAS `@nuxtjs/i18n` : ce dernier fige la liste des langues au build.
2. **Sans préfixe d'URL.** Résolution SSR : cookie `uafricas_langue` → `Accept-Language` (borné aux langues actives) → `fr`. Toute route `/admin/**` est servie en `fr` sans toucher au cookie.
3. **Hybride bundle + base** : `fr` et `en` embarqués dans le bundle (`app/i18n/locales/{fr,en}/<module>.json`, filet si l'API tombe), surchargés par `GET /api/i18n/messages/{code}`. Clé absente dans une langue ⇒ repli `fr`.
4. Anglais rédigé par les agents d'extraction, relu ensuite au back-office.
5. Branche `015-i18n`.

## Hors périmètre

Contenus saisis (chaînes, articles, proverbes…), messages d'erreur renvoyés par l'API Rust (restent en français), `hreflang`, back-office.

---

## Base de données — migration `uafricas_backend/doc/bd/schemas/39_i18n.sql` (schéma `shared`)

```sql
shared.langue (
  code          VARCHAR(10) PRIMARY KEY,      -- 'fr', 'en', 'pt', 'sw', 'ar'… (BCP-47 court, CHECK ^[a-z]{2,3}(-[A-Z]{2})?$)
  libelle       VARCHAR(80)  NOT NULL,        -- 'Anglais' (en français, pour le back-office)
  libelle_natif VARCHAR(80)  NOT NULL,        -- 'English' (affiché dans le sélecteur)
  direction     VARCHAR(3)   NOT NULL DEFAULT 'ltr' CHECK (direction IN ('ltr','rtl')),
  actif         BOOLEAN      NOT NULL DEFAULT FALSE,
  est_defaut    BOOLEAN      NOT NULL DEFAULT FALSE,   -- index unique partiel WHERE est_defaut ; seule 'fr' en pratique
  ordre         INTEGER      NOT NULL DEFAULT 0,
  created_at, updated_at TIMESTAMPTZ, deleted_at TIMESTAMPTZ NULL
)
shared.cle_traduction (
  cle           VARCHAR(200) PRIMARY KEY,     -- 'media.tele.vedette.titre' (CHECK ^[a-z0-9_]+(\.[a-zA-Z0-9_]+)+$)
  module        VARCHAR(60)  NOT NULL,        -- 1er segment de la clé
  description   TEXT NULL,                    -- contexte pour le traducteur
  valeur_source TEXT NOT NULL,                -- texte français d'origine (référence)
  created_at, updated_at
)
shared.traduction (
  cle           VARCHAR(200) REFERENCES shared.cle_traduction(cle) ON DELETE CASCADE ON UPDATE CASCADE,
  langue_code   VARCHAR(10)  REFERENCES shared.langue(code) ON UPDATE CASCADE,
  valeur        TEXT NOT NULL,
  modifie_par   UUID NULL REFERENCES iam.utilisateur(id),
  created_at, updated_at,
  PRIMARY KEY (cle, langue_code)
)
```

Seed dans `39_i18n.sql` : langues `fr` (actif, défaut, ordre 0) et `en` (actif, ordre 1) ; permission `i18n.gerer` (`type_ressource='i18n'`, `action='gerer'`) rattachée au rôle Administrateur (même motif que `37_jeu.sql` l. ~597). Les clés/valeurs sont semées par un **second fichier généré** `39b_i18n_seed.sql` (vague 3, `ON CONFLICT DO NOTHING` : une valeur corrigée au back-office n'est jamais écrasée).

Valeur `fr` servie = `COALESCE(traduction fr, valeur_source)`.

## Contrat d'API (enveloppe `ApiResponse { success, data, error }` habituelle)

### Public (sans authentification)

| Méthode | Route | Réponse `data` |
|---|---|---|
| GET | `/api/i18n/langues` | `[{ code, libelle_natif, direction, est_defaut }]` — actives, non supprimées, triées par `ordre` |
| GET | `/api/i18n/messages/{code}` | `{ code, version, messages: { "<cle>": "<valeur>" } }` — dictionnaire **plat** ; 404 si langue inconnue/inactive. `version` = empreinte du `max(updated_at)` ; en-têtes `ETag` + `Cache-Control: public, max-age=60` (304 sur `If-None-Match`) |

### Admin (`verifier_permission!(admin, "i18n", "gerer")`, mutations journalisées via `services::audit::log_action`)

| Méthode | Route | Corps / requête → `data` |
|---|---|---|
| GET | `/api/admin/i18n/langues` | → `[{ code, libelle, libelle_natif, direction, actif, est_defaut, ordre, total_cles, traduites, couverture }]` (`couverture` 0–100, 1 décimale) |
| POST | `/api/admin/i18n/langues` | `{ code, libelle, libelle_natif, direction, actif, ordre }` → langue ; 409 si le code existe |
| PUT | `/api/admin/i18n/langues/{code}` | `{ libelle, libelle_natif, direction, actif, ordre }` → langue ; `fr` ne peut pas être désactivée (400) |
| DELETE | `/api/admin/i18n/langues/{code}` | soft delete ; refusé pour la langue par défaut (400) |
| GET | `/api/admin/i18n/modules` | → `[{ module, total }]` |
| GET | `/api/admin/i18n/cles` | `?langue=en&module=&statut=toutes\|manquantes\|traduites&q=&page=&par_page=` (par_page max 100) → `PaginatedResponse<{ cle, module, description, valeur_source, valeur_fr, valeur, updated_at }>` (`valeur` = traduction dans `langue`, `null` si manquante ; `q` cherche dans cle, valeur_source, valeur) |
| PUT | `/api/admin/i18n/traductions/{langue}` | `{ traductions: [{ cle, valeur }] }` (≤ 500) → `{ mis_a_jour, supprimees }` ; `valeur` vide/null ⇒ suppression (repli fr). **400 si les paramètres `{xxx}` diffèrent** de la valeur fr (détail des clés fautives dans `error`) |
| PUT | `/api/admin/i18n/cles/{cle}` | `{ description }` → clé |
| GET | `/api/admin/i18n/export/{langue}` | `?inclure_manquantes=true` → dictionnaire plat (manquantes à `""`) |
| POST | `/api/admin/i18n/import/{langue}` | `{ messages: { cle: valeur }, ecraser: bool }` → `{ crees, mis_a_jour, ignores, inconnues: [cle] }`. Pour `fr`, une clé inconnue **crée** l'entrée du catalogue (`valeur_source`, `module` = 1er segment) ; pour une autre langue elle est ignorée et listée |

Attention à l'ordre de déclaration des routes actix (un segment littéral doit précéder un `{param}` du même scope).

---

## Front-office — socle (`uafricas_frontend/`)

- Dépendance `vue-i18n@^11`. `nuxt.config.ts` : `imports.presets: [{ from: 'vue-i18n', imports: ['useI18n'] }]` ⇒ `useI18n()` est auto-importé partout.
- `app/plugins/i18n.ts` (universel) : `createI18n({ legacy: false, globalInjection: true, fallbackLocale: 'fr', missingWarn: false, fallbackWarn: false })`, messages du bundle chargés par `import.meta.glob('~/i18n/locales/*/*.json', { eager: true })` (le nom de fichier = 1er segment de clé), surchargés par l'API (dictionnaire plat → dépliage). État transmis SSR → client via `useState` (`i18n-langues`, `i18n-messages`). `router.afterEach` : `/admin/**` ⇒ `fr`, sinon langue du cookie.
- `useLangue()` → `{ langues, langueCourante, changerLangue(code) }` (charge les messages si besoin, cookie 1 an `sameSite: lax`, met à jour `<html lang dir>`).
- `useFormatLocale()` → `formaterDate`, `formaterDateHeure`, `formaterNombre`, `formaterRelatif`… s'appuie sur `app/utils/dates.ts` existant et la locale courante (`date-fns/locale` fr/enUS, sinon `Intl` avec le code).
- `common/SelecteurLangue.vue` (Tailwind pur) monté dans `africans/BarreSuperieure.vue` et `layout/NavBar.vue`.
- `app/i18n/locales/{fr,en}/commun.json` : vocabulaire transversal — **seul l'agent socle l'écrit**.

## Conventions de clés (TOUS les agents)

- Forme : `<module>.<page-ou-composant>.<element>` en `snake_case` ou `camelCase` sans accents : `afrolang.salle.chat.envoyer`, `media.tele.vedette.voir_programmes`.
- **Un fichier par module et par langue** : `app/i18n/locales/fr/<module>.json` et `app/i18n/locales/en/<module>.json`, JSON **imbriqué** (le nom de fichier est le 1er segment, NE PAS le répéter à la racine du JSON). Les deux fichiers ont exactement les mêmes clés.
- `commun.*` : lecture seule pour les agents d'extraction. S'il manque un terme commun, le créer dans son propre module.
- Paramètres nommés : `t('jeu.score.points', { n: 12 })` ↔ `"{n} points"`. Pluriel : `"aucun programme | un programme | {n} programmes"` + `t(cle, n)`.
- **Caractères réservés vue-i18n** dans les valeurs : `@`, `{`, `}`, `|`, `$` → littéral `{'@'}` (ex. adresses e-mail), sinon erreur de compilation du message.
- Texte avec lien ou balise intérieure : composant `<i18n-t keypath="…" tag="p">` avec slots, **jamais** `v-html` sur une traduction.
- Dans `<script setup>` : `const { t } = useI18n()`. Dans les templates : `$t(...)` ou `t(...)`.
- **Jamais de `t()` au niveau module** (constante hors setup, map de libellés exportée) : stocker la **clé** et traduire à l'affichage, ou exposer une fonction/`computed` appelée en contexte composant.
- Libellés d'enum : la valeur envoyée à l'API reste inchangée, seul le libellé passe par `t()`.
- Dates/nombres : `useFormatLocale()` à la place de `toLocaleDateString('fr-FR')`, `format(…, { locale: fr })`, etc.
- Ne pas traduire : données venant de l'API, noms propres et marques (UAfricas, Africans, Afrolang, Vidafrica, Afripulse, Codimoi, Africamood, Humantech, Diapertise, Librafrica, Africantives, INUDA, Championship…), URL, `console.*`.
- Anglais : anglais d'interface naturel et concis (pas de calque). « territoire » → « territory » (l'UI dit « territoire » et non « pays »).

---

## Vague 2 — lots d'extraction (propriété exclusive des fichiers)

Chaque lot traduit ses **pages**, ses **composants**, les **libellés des composables/utils/mocks affichés** de son domaine, les `useHead`/`useSeoMeta`, les toasts/confirmations/validations, et les modales « C'est quoi ? ». Hors de son lot : ne toucher à rien (signaler).

| Lot | Modules JSON (fichiers) | Pages (`app/pages/`) | Composants (`app/components/`) | Composables/utils |
|---|---|---|---|---|
| 1 Coquille | `coquille`, `accueil`, `auth`, `apropos`, `divers` | `index`, `refonte`, `decouvrir`, `actions`, `promotion-valeur`, `mindshiftlab`, `login`, `register`, `verification-email*`, `a-propos/**` | `layout/`, `africans/`, `common/`, `home/` + `app/layouts/*` (hors `admin.vue`) | `useAuth`, `utils/{navigation-*,modulesPlateforme,dates}.ts` (libellés) |
| 2 Médias | `media` | `medias/**`, `mon-compte/{mes-supports,invitations-medias,propositions-medias}` | `media/` | `useMedia*`, `useTelevision`, `useStationsRadio`, `useLecteurMedia`, `useCatalogueTele`, `useContactsSupport`, `utils/media.ts` |
| 3 Langues & vidéo | `afrolang`, `vidafrica` | `afrolang/**`, `vidafrica/**` | `afrolang/`, `vidafrica/` | `useAfrolang*`, `useVidafrica*` |
| 4 Jeu & engagement | `jeu`, `engagement` | `activites/**`, `mon-compte/{engagement,activites}` | `jeu/`, `engagement/` | `useJeu`, `useChampionship`, `useDuels`, `useConcours`, `useEngagement*`, `useCadeaux`, `usePartageExterne` |
| 5 Culture & pays | `opportunite`, `culture`, `centres`, `codimoi` | `opportunite-afrique/**`, `africa-culture`, `centres/**`, `codi-moi/**` | `opportunite-afrique/`, `africa-culture/`, `centres-culturels/`, `codi-moi/` | `useOpportuniteAfrique`, `useCentresCulturels`, `useCodiMoi`, `utils/{afripulse,carteAfrique}.ts` |
| 6 Social | `amis`, `arbre`, `social`, `publications`, `profil` | `retrouve-amis/**`, `arbre-genealogique/**`, `publications/**`, `profil/**`, `notifications`, `mon-compte/amis` | `retrouve-amis/`, `arbre-genealogique/`, `social/`, `publications/`, `profil/` | `useRetrouveAmis*`, `useArbre*`, `useAssistantArbre`, `useMessagerie`, `useAppels`, `useRendezVous`, `useNotifications`, `useAmitie*` |
| 7 Savoirs | `universite`, `evenements`, `experts`, `bibliotheque` | `universite/**`, `evenements/**`, `experts/**`, `bibliotheque/**`, `bibliotheques`, `devenir-expert` | `universite/`, `evenements/`, `experts/`, `bibliotheque/` | `useFormations`, `useEvenements*`, `useExperts*`, `useBibliotheque*`, `useLivres` |
| 8 Échanges & compte | `marche`, `sabbatique`, `africantives`, `projets`, `forums`, `compte` | `marche-africain/**`, `echanges-sabbatiques/**`, `africantives/**`, `financer-projet`, `soumettre-projet`, `devenir-partenaire`, `mon-compte/{profil,contributions,recommandations-accompagnateur}` | `marche/`, `sabbatique/`, `africantives/`, `projets/`, `forums/`, `compte/` | `useMarcheAfricain`, `useAnnonces*`, `useSabbatiques`, `useAfricantives*`, `useProjets*` |

Un composable non listé ⇒ le lot du domaine qui l'affiche ; en cas de doute, le laisser et le signaler.

**Règles d'extraction** : ne modifier ni la logique, ni le style, ni les noms de fichiers. Ne pas lancer `pnpm build`/`pnpm dev` (builds concurrents sur `.nuxt`) — la vague 3 compile. Valider ses JSON (`node -e "JSON.parse(...)"`) et la parité fr/en des clés.

**Rapport attendu** : fichiers modifiés, nombre de clés par module, textes laissés volontairement en français et pourquoi, fichiers hors lot qui mériteraient traitement, risques (composables partagés avec l'admin, `t()` hors setup…).

## Vague 3

- **V1 Cohérence** : `uafricas_frontend/scripts/i18n-verifier.mjs` (clés utilisées ⊂ fr ∩ en, parité fr/en, clés orphelines, heuristique de texte français resté en dur dans les templates hors `/admin`), `scripts/i18n-generer-seed.mjs` → `39b_i18n_seed.sql`, `pnpm build`, `cargo build`.
- **V2 Recette** : navigateur, site en `en`, échantillon de pages par lot, ajout d'une 3ᵉ langue depuis `/admin/traductions/langues`, traduction d'une clé, repli fr vérifié.

---

## Annexe — socle livré (agent B)

### Fichiers

- `app/plugins/i18n.ts` — instance vue-i18n (`legacy: false`, `globalInjection`, repli `fr`), bundle + API, état SSR→client (`useState` `i18n-langues`, `i18n-messages`, `i18n-langue`), `<html lang dir>`, bascule admin/front. Expose `$i18nSocle` (`charger`, `changer`, `appliquerPour`) — n'y touchez pas, passez par `useLangue`.
- `app/i18n/socle.ts` — `COOKIE_LANGUE`, `LANGUE_DEFAUT`, type `LanguePublique`.
- `app/composables/useLangue.ts`, `app/composables/useFormatLocale.ts`, `app/components/common/SelecteurLangue.vue`.
- `app/utils/dates.ts` — gagne `ancienneteDepuis(iso)` (seuils sans texte) ; `dateRelativeDepuis` (français) a été supprimée une fois ses consommateurs passés à `formaterRelatif`.

### `useLangue()`

| Membre | Type | Rôle |
|---|---|---|
| `langues` | `Ref<LanguePublique[]>` | langues actives `{ code, libelle_natif, direction, est_defaut }` |
| `langueCourante` | `ComputedRef<string>` | langue EFFECTIVE (`fr` sur `/admin/**`) |
| `languePreferee` | `Ref<string>` | choix de l'utilisateur (cookie) |
| `direction` | `ComputedRef<'ltr'\|'rtl'>` | sens de la langue effective |
| `changerLangue(code)` | `Promise<void>` | charge les messages, cookie 1 an, bascule |

### `useFormatLocale()` (à appeler dans `setup`, réactif à la langue)

Entrées acceptées : `Date | string ISO | number | null | undefined` → `''` si absente/invalide.

| Fonction | Exemple fr / en |
|---|---|
| `formaterDate(d, options?)` | « 8 décembre 2026 » / « 8 December 2026 » (`options` = `Intl.DateTimeFormatOptions`, remplace le défaut) |
| `formaterDateCourte(d)` | « 08/12/2026 » |
| `formaterDateHeure(d, options?)` | « 8 décembre 2026 à 14:30 » |
| `formaterHeure(d)` | « 14:30 » — accepte aussi `"14:30:00"` (colonne `TIME`) |
| `formaterJour(d)` | « lundi 8 décembre » / « Monday 8 December » |
| `formaterNombre(n, options?)` | « 12 345,6 » / « 12,345.6 » (`Intl.NumberFormatOptions`) |
| `formaterNombreCompact(n)` | « 12,3 k » / « 12.3K » |
| `formaterRelatif(d)` | « il y a 3 h » / « 3h ago » — mêmes seuils que `dateRelativeDepuis` |
| `formaterRelatifLong(d)` | « il y a 3 jours » / « 3 days ago » (`Intl.RelativeTimeFormat`) |
| `formaterDuree(s)` | « 4:07 », « 1:05:09 » |
| `localeIntl` | `ComputedRef<string>` : `fr-FR`, `en-GB`, sinon le code |
| `localeDateFns` | `ComputedRef<Locale \| undefined>` : `format(d, 'PPP', { locale: localeDateFns.value })` |

### Clés `commun.*` (lecture seule ; fr et en)

- `commun.actions.` enregistrer, annuler, fermer, valider, confirmer, supprimer, modifier, ajouter, creer, publier, envoyer, repondre, rechercher, filtrer, trier, reinitialiser, effacer, retirer, choisir, selectionner, afficher, masquer, ouvrir, voir, voir_plus, voir_moins, voir_tout, en_savoir_plus, lire, ecouter, regarder, telecharger, copier, copier_lien, partager, signaler, commenter, aimer, retour, suivant, precedent, continuer, commencer, terminer, charger_plus, reessayer, se_connecter, se_deconnecter, s_inscrire, rejoindre, quitter, mettre_a_jour
- `commun.etats.` chargement (« Chargement… »), enregistrement, envoi, aucun_resultat, aucun_resultat_pour `{terme}`, erreur_generique, erreur_chargement, enregistre, lien_copie, en_direct, nouveau, en_attente, publie, brouillon, rejete, suspendu, verifie, connexion_requise
- `commun.formulaire.` obligatoire, facultatif, champ_requis, email_invalide, recherche_placeholder
- `commun.general.` oui, non, ok, tous, toutes, ou, et, accueil, territoire, langue, description, titre, date, lieu, contact, details, commentaires, photo, video, lien
- `commun.temps.` a_l_instant, il_y_a_heures `{n}`, il_y_a_jours `{n}`, aujourd_hui, hier, demain, minutes `{n}`, heures `{n}`
- `commun.compteurs.` (pluriels `t(cle, n)` : « aucun … | {n} … | {n} … ») resultats, commentaires, jaime, partages, vues, membres, elements ; page_sur `{page}` `{total}`
- `commun.langue.` choisir, langue_actuelle `{langue}`, liste

Attention : « Se Connecter » (majuscule) des barres = `commun.actions.se_connecter` (« Se connecter ») : la casse unifiée est voulue.

### Exemple de composant converti

```vue
<template>
  <section>
    <h2>{{ t('media.carte_programme.titre') }}</h2>
    <p class="text-af-atone">{{ formaterDate(programme.date_publication) }} · {{ formaterRelatif(programme.updated_at) }}</p>
    <p>{{ t('media.carte_programme.episodes', programme.nb_episodes) }}</p>
    <button type="button" @click="partager">{{ t('commun.actions.partager') }}</button>

    <!-- Texte avec lien : JAMAIS v-html sur une traduction -->
    <i18n-t keypath="media.carte_programme.conditions" tag="p">
      <template #lien>
        <NuxtLink to="/a-propos/conditions">{{ t('media.carte_programme.conditions_lien') }}</NuxtLink>
      </template>
    </i18n-t>
  </section>
</template>

<script setup lang="ts">
const props = defineProps<{ programme: Programme }>()
const { t } = useI18n()                         // auto-importé
const { formaterDate, formaterRelatif } = useFormatLocale()

useHead({ title: () => t('media.carte_programme.titre_page') })   // getter : suit la langue
const toast = () => alert(t('commun.etats.lien_copie'))

// Libellés d'enum : la CLÉ dans la constante, t() à l'affichage
const LIBELLES_CADENCE = { quotidienne: 'media.cadence.quotidienne', hebdomadaire: 'media.cadence.hebdomadaire' } as const
const libelleCadence = computed(() => t(LIBELLES_CADENCE[props.programme.cadence]))
</script>
```

```json
// app/i18n/locales/fr/media.json  (PAS de racine "media")
{ "carte_programme": {
    "titre": "Programme",
    "titre_page": "Programme — Africans Télé",
    "episodes": "aucun épisode | un épisode | {n} épisodes",
    "conditions": "En publiant, vous acceptez les {lien}.",
    "conditions_lien": "conditions d'utilisation" },
  "cadence": { "quotidienne": "Quotidienne", "hebdomadaire": "Hebdomadaire" } }
```

### Pièges

- Pluriel : `t(cle, n)` ; pour aussi passer d'autres paramètres : `t(cle, { n, nom }, n)`. `{n}` est rempli automatiquement par le 2ᵉ argument numérique.
- `@`, `{`, `}`, `|`, `$` littéraux dans une valeur ⇒ `{'@'}` (e-mails : `contact{'@'}africans-world.org`). Une valeur mal formée ne casse pas le rendu (vue-i18n renvoie le texte brut) mais s'affiche fausse.
- `useI18n()` / `useFormatLocale()` uniquement dans `setup` (ou un composable appelé depuis `setup`). Jamais au niveau module, jamais dans un `defineNuxtRouteMiddleware`/plugin.
- `useHead({ title: t('…') })` figerait le titre : passer un getter `() => t('…')` ou un `computed`.
- Un composable partagé avec `/admin` : le libellé traduit reste correct (l'admin est en `fr`, et `t()` y renvoie le français).
- Dates : ne plus écrire `toLocaleDateString('fr-FR')` ni importer `fr` de `date-fns/locale` dans un composant public.

## Annexe — écarts backend acceptés (agent A)

- `version`/`ETag` = empreinte du **contenu** du dictionnaire (une suppression ne fait monter aucun `updated_at`).
- `COALESCE(traduction, valeur_source)` vaut pour la langue par défaut (`fr`) ; les autres langues ne servent que leurs traductions (repli fr côté front).
- POST d'un code de langue soft-supprimé ⇒ restauration (409 seulement pour un code vivant).
- Import : `parametres_incoherents: [cle]` en plus (clés écartées, comptées dans `ignores`) ; valeurs vides ignorées ; plafond 20 000 clés.
- `PUT /traductions/{langue}` tout-ou-rien (clé inconnue ⇒ 400) ; pour `fr`, une valeur égale à `valeur_source` supprime la surcharge.
- Service partagé `src/services/i18n.rs` (formats, extraction des paramètres, empreinte). `39b_i18n_seed.sql` reste à inclure dans `schema.sql` (vague 3).

## Annexe — raccords inter-lots à traiter en vague 3 (relevés dans les rapports de vague 2)

Chaque point est à VÉRIFIER d'abord (deux lots ont parfois vu des états différents d'un même fichier), puis à corriger s'il est encore vrai.

1. `utils/carteAfrique.ts` expose `nomTerritoireLocalise(code, locale, nomFr?)` et un champ `cle` sur `PALIERS_CHALEUR`/`PALIERS_RANG` : brancher `t(palier.cle)` et `nomTerritoireLocalise(id, localeIntl.value, NOMS_PAYS_FR[id])` (+ tri `localeCompare(…, localeIntl)`) dans `common/CarteAfriqueValeurs.vue`, `pages/retrouve-amis/index.vue`, `pages/activites/championship.vue`, `jeu/ReponseCarte.vue`.
2. `useGouvernance` : catégories BadGoodhabits / objectif Ideaforces encore en français dans les cartes de `universite/gouvernance/**` et `publications/CarteContribution` — exposer le code brut et traduire par les clés existantes `universite.gouvernance.modale_ideaforces.categories.*`, `modale_badhabits.categories_*`.
3. `compte/PanneauNavigation.vue` : doit afficher `t(entree.cle)` (le lot 8 dit l'avoir fait, le lot 1 dit que non).
4. `pages/universite/formations/index.vue` : utiliser le champ `cle` de `MODULES_AFRICANS` (`t(\`${cle}.label\`)`).
5. Consommateurs restants de `dateRelativeDepuis` (`CarteAvisFil`, `CarteAnnonceFil`, `CarteProgrammeFil`, `CarteExpertFil`, et tout autre `grep`) → `formaterRelatif`.
6. `pages/index.vue` : `getCategoryLabel(c)` de `useCodiMoi` → passer `t` (`getCategoryLabel(c, t)`).
7. `pages/evenements/forums/**` : `formatDate` du mock forums encore en `fr`, et `TYPES_FORUM.cle` à brancher.
8. Libellés experts (`OBJECTIFS_EXPERTISE`/`PROFILS_PROFESSIONNELS` ont un champ `cle`) dans `sabbatique/CandidatureModal.vue` et `mon-compte/profil.vue`.
9. `useMarcheAfricain` : `CATEGORIES`/`TYPES_ECHANGE`/`DEVISES` ont un `label` qui contient désormais une CLÉ — vérifier qu'aucun consommateur (y compris admin, mur, recherche) n'affiche `label` brut.
10. `VidafricaProposerVideoModal` affiche `PAYS_AFRICAINS` (noms fr) : si un code ISO est disponible, afficher via `nomTerritoireLocalise`, sinon laisser. Pagination de `pages/vidafrica/index.vue` : remplacer les clés empruntées `afrolang.accueil.page_*` par `commun.actions.precedent/suivant`.
11. Grep final de tous les `formatDate*`/`toLocale*('fr-FR')`/`date-fns/locale` restants hors `/admin` dans les fichiers publics.

Hors périmètre noté : `public/whiteboard/index.html` (iframe Excalidraw) ne suit pas la langue.

Bugs préexistants repérés (hors i18n, NON corrigés, à proposer séparément) : `bibliotheque/humaine.vue` (`obtenirMaDemande` synchrone dans un `computed`), `arbre-genealogique/[id].vue` (bouton appelle `supprimer` inexistant au lieu de `confirmerEtSupprimer`), `retrouve-amis/public/[slug].vue` (méta « Aidez true à retrouver… »), sections Afripulse émettant `require-login` non déclaré.

## Annexe — finitions après recette

- Territoires localisés dans tous les filtres publics : `isoDepuisNomFr` (`utils/carteAfrique.ts`) + `useNomTerritoire()` ; valeurs d'option / API inchangées.
- Notifications : table centrale `mocks/notifications.ts` (`TYPES_NOTIFICATION`, `cleTypeNotification`), ~55 types libellés, repli générique `social.notifications.types.defaut`.
- Grands nombres via `formaterNombre`/`formaterNombreCompact` (pluriel sur le brut, nombre formaté dans `{nb}`).
- FontAwesome transpilé dans `nuxt.config.ts` : icônes présentes au SSR, plus de mismatch d'hydratation en prod.
- Seed régénéré : 6 200 clés. Recette navigateur : aucun défaut bloquant.

## Annexe — espagnol et portugais (016, branche `016-i18n-es-pt`)

- **Langues** : migration `39a_i18n_langues_es_pt.sql` (`es` « Español », `pt` « Português », actives, ordres 2 et 3), incluse par `schema.sql` AVANT `39b` (clé étrangère `traduction.langue_code`). Ajouter une langue au bundle exige désormais sa ligne `shared.langue` dans une migration antérieure au seed.
- **Bundle** : `app/i18n/locales/{es,pt}/*.json`, même jeu de clés que `fr` (contrôlé par `pnpm i18n:verifier`, qui compare toute langue du bundle au français). Espagnol neutre au tutoiement ; portugais de norme européenne/africaine (AO 1990 : « utilizador », « ecrã », « registar », 3ᵉ personne de politesse), d'où `pt` et `Intl` en `pt-PT`.
- **Seed** : `pnpm i18n:seed` sème toute langue du bundle autre que `fr` (plus de liste figée). Toujours `ON CONFLICT DO NOTHING`.
- **Chargement** : seul `fr` est embarqué d'emblée dans le plugin ; `en`, `es`, `pt` sont des imports dynamiques (`import.meta.glob` non eager) chargés par `chargerBundle` avant la création de l'instance (serveur et client, pour une hydratation identique) et lors d'un changement de langue. Sans cela, chaque langue ajoutée au bundle alourdissait le JS de toutes les pages d'environ 400 Ko.
- **Formats** : `useFormatLocale` embarque les locales date-fns `es` et `pt`.

## Annexe — arabe et langues africaines (017, branche `017-i18n-langues-africaines`)

- **Langues** : migration `39c_i18n_langues_africaines.sql` — `ar` (arabe standard moderne, `rtl`), `ha` (haoussa), `am` (amharique), `zu` (zoulou), `yo` (yorouba), `mg` (malgache), `ig` (igbo), `wo` (wolof), `ln` (lingala), `ff` (fulfulde **du Niger** ; le code court s'impose car les dossiers n'admettent pas `ff-NE`, `Intl` reçoit `ff-Latn-NE`). Incluse avant `39b`.
- **Traductions** : un glossaire par langue puis 5 lots de modules, rédigés sans relecture native, publiés directement (la plateforme n'est pas encore annoncée) ; corrections au back-office.
- **Droite-à-gauche** : `<html dir="rtl">` en arabe ; 530 classes physiques de 220 fichiers publics converties en classes logiques (`ms-/me-/ps-/pe-`, `text-start/end`, `rounded-s/e/ss/se/es/ee`, `border-s/e`), rendu LTR identique. Les positions absolues `left-/right-` ne sont PAS converties (un `left-1/2 -translate-x-1/2` deviendrait décentré en RTL).
- **Écritures** : Noto Sans Arabic et Noto Sans Ethiopic en polices de secours de `--font-af`, `--font-display`, `--font-body` ; téléchargées seulement si la page contient ces écritures (`unicode-range` de Google Fonts).
- **Nombres** : l'arabe garde les chiffres latins (`ar-u-nu-latn`).
