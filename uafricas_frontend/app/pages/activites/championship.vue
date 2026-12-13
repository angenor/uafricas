<script setup lang="ts">
/**
 * Championship panafricain (feature 013) : les trois classements d'une saison.
 *
 *  - tous les membres ;
 *  - les membres du pays du lecteur (son pays de rattachement) ;
 *  - les pays entre eux.
 *
 * Consultable sans connexion. Un membre connecté voit en plus sa position, même
 * hors des premières places.
 *
 * Deux vues des pays : le classement, et la carte de l'Afrique. La carte ne
 * fait que lire le classement des pays ; choisir un pays ouvre sa fiche dans le
 * rail, d'où l'on peut lancer une partie qui ne porte que sur lui. La liste
 * reste la vue par défaut : la carte n'a pas de survol au doigt, et sur un
 * écran étroit la même information se lit mieux en liste (FR-068).
 */
import { messageErreurJeu, type MonJeuAPI } from '~/composables/useJeu'
import { PALIERS_RANG, COULEUR_SANS_JOUEUR, couleurRangPays } from '~/utils/carteAfrique'
import type { PlacePodium } from '~/components/jeu/Podium.vue'
import type {
  ClassementMembresAPI,
  LignePaysAPI,
  SaisonAPI,
  SaisonsAPI,
} from '~/composables/useChampionship'

definePageMeta({ layout: false })

const { t, te } = useI18n()
const { formaterDate, formaterNombre } = useFormatLocale()
const suffixeRang = useSuffixeRang()
useHead({ title: () => t('jeu.titre_page', { titre: 'Championship' }) })

const { saisons: chargerSaisons, classementMembres, classementPays } = useChampionship()
const { monJeu, creerPartie } = useJeu()
const { redirigerVersConnexion } = useAuth()
const userStore = useUserStore()

// ── Carte ────────────────────────────────────────────────────────────────────
const vue = ref<'classement' | 'carte'>('classement')
const isoChoisi = ref<string | null>(null)
const ficheRef = ref<HTMLElement | null>(null)
const lancementPays = ref(false)
const erreurPays = ref('')

/** Valeur portée par chaque pays sur la carte : son score de saison. */
const scoresParIso = computed<Record<string, number>>(() =>
  Object.fromEntries(pays.value.filter(p => p.iso2).map(p => [p.iso2!, p.score])),
)
const paysParIso = computed(() => new Map(pays.value.filter(p => p.iso2).map(p => [p.iso2!, p])))
const paysChoisi = computed(() => (isoChoisi.value ? paysParIso.value.get(isoChoisi.value) ?? null : null))

const couleurPays = (_valeur: number, iso: string) => couleurRangPays(paysParIso.value.get(iso)?.rang)
const bullePays = (_valeur: number, iso: string) => {
  const p = paysParIso.value.get(iso)
  if (!p || p.rang == null) return t('jeu.championship.bulle_vide')
  const rang = `${p.rang}${p.rang === 1 ? t('jeu.bilan.suffixe_premier') : suffixeRang(p.rang)}`
  return t('jeu.championship.bulle', { rang, score: formaterNombre(p.score), joueurs: t('jeu.championship.joueurs', { nb: formaterNombre(p.joueurs) }, p.joueurs) })
}

const choisirPays = async (iso: string) => {
  isoChoisi.value = iso
  erreurPays.value = ''
  // Sous 1280 px le rail passe SOUS la carte : sans ce défilement, la fiche
  // naîtrait hors champ et rien ne dirait que le clic a produit quelque chose.
  await nextTick()
  ficheRef.value?.scrollIntoView({ behavior: 'smooth', block: 'nearest' })
}

const jouerSurPays = async ({ module, paysId }: { module: string, paysId: string }) => {
  if (!userStore.isAuthenticated) {
    redirigerVersConnexion()
    return
  }
  lancementPays.value = true
  erreurPays.value = ''
  try {
    const partie = await creerPartie(module, { paysId })
    if (partie) await navigateTo(`/activites/partie/${partie.id}`)
  }
  catch (e) {
    // Plus d'épreuve neuve sur ce pays : c'est la page du module qui annonce l'entraînement.
    erreurPays.value = messageErreurJeu(e, t('jeu.module_page.echec_lancement'))
  }
  finally {
    lancementPays.value = false
  }
}

type Onglet = 'membres' | 'mon-pays' | 'pays'
const TAILLE = 50

const saisons = ref<SaisonsAPI | null>(null)
const saisonId = ref<string>('')
const onglet = ref<Onglet>('membres')
const page = ref(1)

const moi = ref<MonJeuAPI | null>(null)
const membres = ref<ClassementMembresAPI | null>(null)
const pays = ref<LignePaysAPI[]>([])

const chargement = ref(true)
const chargementListe = ref(false)
const erreur = ref('')

/** Saisons sélectionnables : celle en cours d'abord, puis les archives. */
const choixSaisons = computed<SaisonAPI[]>(() => [
  ...(saisons.value?.courante ? [saisons.value.courante] : []),
  ...(saisons.value?.archives ?? []),
])
const saison = computed(() => choixSaisons.value.find(s => s.id === saisonId.value) ?? null)

const onglets = computed(() => [
  { valeur: 'membres', libelle: t('jeu.championship.onglet_membres') },
  // « Mon pays » n'a de sens que pour un membre rattaché à un pays.
  ...(moi.value?.pays_rattachement
    ? [{ valeur: 'mon-pays', libelle: moi.value.pays_rattachement.nom }]
    : []),
  { valeur: 'pays', libelle: t('jeu.championship.onglet_pays') },
])

const totalPages = computed(() => Math.max(1, Math.ceil((membres.value?.total ?? 0) / TAILLE)))
const moiId = computed(() => userStore.user?.id ?? null)

/** Le membre est-il visible dans la page affichée ? Sinon, on montre sa position à part. */
const moiVisible = computed(
  () => membres.value?.elements.some(l => l.utilisateur_id === moiId.value) ?? false,
)

/** Le classement des pays, lu une fois : chiffres de l'en-tête et pays du joueur. */
const paysEnTete = ref<LignePaysAPI[]>([])
const monPays = computed(() =>
  moi.value?.pays_rattachement ? paysEnTete.value.find(p => p.pays_id === moi.value!.pays_rattachement!.id) ?? null : null,
)
const drapeau = (iso: string | null) => (iso ? `/medias-jeu/drapeaux/${iso.toLowerCase()}.svg` : null)

/** Centres des pays sur la carte : les médaillons du podium s'y posent. */
const centresCarte = ref<Record<string, { x: number, y: number }>>({})
const MEDAILLES_CARTE: Record<number, string> = { 1: '#FFC24B', 2: '#e3e6eb', 3: '#e09a64' }
const isoDePlace = (place: PlacePodium) =>
  pays.value.find(p => p.rang === place.rang && p.nom === place.nom)?.iso2?.toLowerCase() ?? null

/** Podium : les trois premiers, en première page seulement. */
const podiumMembres = computed<PlacePodium[]>(() =>
  page.value === 1
    ? (membres.value?.elements ?? []).slice(0, 3).map(l => ({
        rang: l.rang,
        nom: `${l.prenom} ${l.nom}`,
        score: l.score,
        image: urlMedia(l.photo_url) ?? null,
        moi: l.utilisateur_id === moiId.value,
      }))
    : [],
)
const podiumPays = computed<PlacePodium[]>(() =>
  pays.value.filter(p => p.rang != null && p.rang <= 3).map(p => ({
    rang: p.rang!,
    nom: p.nom,
    score: p.score,
    image: drapeau(p.iso2),
    alternative: `Drapeau : ${p.nom}`,
    drapeau: true,
    moi: p.pays_id === moi.value?.pays_rattachement?.id,
  })),
)

const ordinal = (n: number) => `${n}${n === 1 ? 'er' : 'e'}`

const dateCourte = (iso: string) =>
  formaterDate(iso, { day: 'numeric', month: 'long', year: 'numeric' })

const chargerListe = async () => {
  if (!saisonId.value) return
  chargementListe.value = true
  erreur.value = ''
  try {
    if (onglet.value === 'pays' || vue.value === 'carte') {
      pays.value = await classementPays(saisonId.value)
    }
    else {
      membres.value = await classementMembres({
        saison: saisonId.value,
        pays: onglet.value === 'mon-pays' ? moi.value?.pays_rattachement?.id : undefined,
        page: page.value,
        taille: TAILLE,
      })
    }
  }
  catch {
    erreur.value = t('jeu.championship.echec_classement')
  }
  finally {
    chargementListe.value = false
  }
}

onMounted(async () => {
  try {
    // « Mon jeu » n'existe que connecté ; son échec ne doit pas masquer la page.
    const [s, m] = await Promise.all([
      chargerSaisons(),
      userStore.isAuthenticated ? monJeu().catch(() => null) : Promise.resolve(null),
    ])
    saisons.value = s
    moi.value = m
    saisonId.value = choixSaisons.value[0]?.id ?? ''
    await chargerListe()
    if (saisonId.value) paysEnTete.value = await classementPays(saisonId.value).catch(() => [])
  }
  catch {
    erreur.value = t('jeu.championship.echec_championship')
  }
  finally {
    chargement.value = false
  }
})

watch(vue, (v) => {
  // La carte lit le classement des pays : on s'y place.
  if (v === 'carte') onglet.value = 'pays'
  chargerListe()
})

watch(saisonId, async (id) => {
  if (chargement.value || !id) return
  paysEnTete.value = await classementPays(id).catch(() => [])
})

watch([saisonId, onglet], () => {
  if (chargement.value) return
  page.value = 1
  chargerListe()
})
watch(page, () => { if (!chargement.value) chargerListe() })
</script>

<template>
  <NuxtLayout name="africans">
    <template #fil-ariane>
      <AfricansFilAriane :segments="[{ libelle: t('jeu.activites'), vers: '/activites' }, { libelle: 'Championship' }]" />
    </template>

    <div class="flex flex-col gap-6 pb-24">
      <JeuEnTeteJeu
        :sur-titre="saison ? `${saison.nom} · ${t('jeu.championship.periode', { debut: dateCourte(saison.debut_at), fin: dateCourte(saison.fin_at) })}${saison.etat === 'close' ? ` ${t('jeu.championship.terminee')}` : ''}` : 'Championship'"
        :titre="t('jeu.championship.titre')"
        accroche="Chaque bonne réponse fait monter votre pays au classement de la saison."
        :images="['/medias-jeu/sites/tz-kilimandjaro.jpg', '/medias-jeu/sites/eg-abou-simbel.jpg']"
        :regles="['Jouez', 'Marquez', 'Faites gagner votre pays']"
        :stats="[
          ...(moi?.saison?.rang ? [{ valeur: ordinal(moi.saison.rang), libelle: 'mon rang' }] : []),
          ...(moi?.saison ? [{ valeur: moi.saison.score, libelle: 'mes points' }] : []),
          ...(monPays?.rang ? [{ valeur: ordinal(monPays.rang), libelle: monPays.nom }] : []),
        ]"
      >
        <template #action>
          <JeuBoutonJeu icone="fa-solid fa-play" vers="/activites">Marquer des points</JeuBoutonJeu>
          <label v-if="choixSaisons.length > 1" class="inline-flex items-center gap-2 text-[13px] font-semibold text-white/85">
            {{ t('jeu.resume_joueur.saison') }}
            <select
              v-model="saisonId"
              class="h-10 rounded-full border border-white/25 bg-white/10 px-3 text-[13px] font-bold text-white focus-visible:outline-2 focus-visible:outline-af-or [&>option]:text-af-encre"
            >
              <option v-for="s in choixSaisons" :key="s.id" :value="s.id">
                {{ s.nom }}{{ s.etat === 'en_cours' ? ` ${t('jeu.championship.en_cours')}` : '' }}
              </option>
            </select>
          </label>
        </template>
        <template v-if="monPays" #scene>
          <div class="relative mx-auto w-full max-w-[15rem]">
            <img
              v-if="monPays.iso2"
              :src="drapeau(monPays.iso2)!"
              :alt="`Drapeau : ${monPays.nom}`"
              class="w-full rotate-[-4deg] rounded-lg border-4 border-white"
            >
            <span
              v-if="monPays.rang"
              class="absolute -right-3 -bottom-4 grid size-20 rotate-12 place-items-center rounded-full bg-af-or text-[22px] font-bold text-[#3a2200] ring-2 ring-white"
              :aria-label="`${monPays.nom} : ${ordinal(monPays.rang)}`"
            >{{ ordinal(monPays.rang) }}</span>
          </div>
        </template>
      </JeuEnTeteJeu>

      <div v-if="chargement" class="h-80 animate-pulse rounded-lg bg-af-bordure" />

      <!-- Hors saison : on joue quand même, mais rien ne compte pour un classement -->
      <section
        v-else-if="choixSaisons.length === 0"
        class="rounded-lg border border-af-bordure bg-af-surface p-8 text-center"
      >
        <font-awesome-icon icon="fa-solid fa-trophy" class="text-4xl text-af-atone" />
        <h2 class="mt-4 text-[17px]/[1.4] font-bold text-af-encre">{{ t('jeu.championship.aucune_saison') }}</h2>
        <p class="mt-2 text-[14px]/[1.5] text-af-corps">
          {{ t('jeu.championship.aucune_saison_texte') }}
        </p>
        <AfricansBouton class="mt-6" vers="/activites">{{ t('jeu.module_page.voir_activites') }}</AfricansBouton>
      </section>

      <template v-else>
        <p
          v-if="saisons && !saisons.courante"
          class="rounded-lg border border-af-bordure bg-af-surface px-4 py-3 text-[14px]/[1.5] text-af-corps"
        >
          {{ t('jeu.championship.archive') }}
        </p>

        <!-- Membre sans pays : il est classé parmi tous, dans aucun pays -->
        <p
          v-if="moi && !moi.pays_rattachement"
          class="flex flex-wrap items-center gap-3 rounded-lg border border-af-chocolat/40 bg-af-chocolat/[0.06] px-4 py-3 text-[14px]/[1.5] text-af-encre"
        >
          <font-awesome-icon icon="fa-solid fa-circle-info" class="text-af-chocolat" />
          <span class="flex-1">
            {{ t('jeu.championship.sans_pays') }}
          </span>
          <NuxtLink to="/mon-compte/profil" class="font-bold text-af-chocolat underline-offset-2 hover:underline">
            {{ t('jeu.resume_joueur.completer_profil') }}
          </NuxtLink>
        </p>

        <div class="flex flex-wrap items-center justify-between gap-4">
          <AfricansBascule
            v-model="vue"
            :libelle="t('jeu.championship.affichage')"
            :options="[
              { valeur: 'classement', libelle: t('jeu.concours_page.classement'), icone: 'fa-solid fa-list' },
              { valeur: 'carte', libelle: t('jeu.championship.carte'), icone: 'fa-solid fa-earth-africa' },
            ]"
          />
        </div>

        <AfricansOnglets v-if="vue === 'classement'" v-model="onglet" :onglets="onglets" />

        <!-- Carte de l'Afrique sur fond de nuit (comme le Tour) : le podium en
             or, argent, bronze, avec son médaillon ; les autres en orangés. -->
        <section
          v-if="vue === 'carte'"
          class="carte-championnat relative overflow-hidden rounded-lg bg-[#12241a] p-3 text-white sm:p-5"
        >
          <p class="mb-1 flex items-center gap-2 text-[13px] font-bold text-white/80">
            <font-awesome-icon icon="fa-solid fa-hand-pointer" class="text-af-or" />
            Touchez un pays : son rang, ses meilleurs joueurs, et jouer pour lui.
          </p>
          <ClientOnly>
            <CommonCarteAfriqueValeurs
              :comptes="scoresParIso"
              :selected-iso="isoChoisi"
              :couleur="couleurPays"
              :libelle-bulle="bullePays"
              cliquable-a-zero
              @select="choisirPays"
              @centres="c => { centresCarte = c }"
            >
              <template #calque>
                <g class="pointer-events-none" aria-hidden="true">
                  <template v-for="p in podiumPays" :key="`m-${p.rang}`">
                    <g
                      v-if="isoDePlace(p) && centresCarte[isoDePlace(p)!]"
                      :transform="`translate(${centresCarte[isoDePlace(p)!]!.x} ${centresCarte[isoDePlace(p)!]!.y})`"
                    >
                      <circle r="4.2" :fill="MEDAILLES_CARTE[p.rang]" stroke="#14131C" stroke-width="0.8" />
                      <text text-anchor="middle" dy="1.5" font-size="4.2" font-weight="800" fill="#14131C">{{ p.rang }}</text>
                    </g>
                  </template>
                </g>
              </template>
            </CommonCarteAfriqueValeurs>
            <template #fallback>
              <div class="aspect-square animate-pulse rounded-lg bg-white/5" />
            </template>
          </ClientOnly>
        </section>

        <p
          v-if="erreur"
          class="flex items-center gap-2 rounded-lg border border-af-live/30 bg-af-live/5 px-4 py-3 text-[14px]/[1.4] text-af-live"
          role="alert"
        >
          <font-awesome-icon icon="fa-solid fa-circle-exclamation" />
          {{ erreur }}
        </p>

        <!-- Classement des pays -->
        <section
          v-if="vue === 'classement' && onglet === 'pays'"
          class="rounded-lg border border-af-bordure bg-af-surface"
          :class="chargementListe && 'opacity-60'"
        >
          <div v-if="podiumPays.length >= 2" class="px-4 pt-6">
            <JeuPodium :places="podiumPays" libelle-moi="votre pays" />
          </div>
          <p class="px-5 pt-5 pb-2 text-[13px]/[1.5] text-af-atone">
            {{ t('jeu.championship.score_pays') }}
          </p>
          <ol class="divide-y divide-af-bordure">
            <li v-for="ligne in pays" :key="ligne.pays_id" class="flex items-center gap-4 px-5 py-3">
              <span
                class="grid size-8 shrink-0 place-items-center rounded-full text-[14px] font-bold tabular-nums"
                :class="ligne.rang === 1 ? 'bg-af-or text-[#3a2200]' : ligne.rang === 2 ? 'bg-[#c9ced6] text-af-encre' : ligne.rang === 3 ? 'bg-[#d08a54] text-white' : 'text-af-atone'"
              >{{ ligne.rang ?? '–' }}</span>
              <img
                v-if="ligne.iso2"
                :src="drapeau(ligne.iso2)!"
                alt=""
                class="h-5 w-7 shrink-0 rounded-sm border border-af-bordure object-cover"
                loading="lazy"
              >
              <div class="min-w-0 flex-1">
                <p class="truncate text-[15px]/[1.4] font-bold" :class="ligne.score > 0 ? 'text-af-encre' : 'text-af-atone'">
                  {{ ligne.nom }}
                </p>
                <p class="text-[13px]/[1.4] text-af-atone">
                  <template v-if="ligne.joueurs > 0">{{ t('jeu.championship.joueurs', { nb: formaterNombre(ligne.joueurs) }, ligne.joueurs) }}</template>
                  <template v-else>{{ t('jeu.championship.aucun_joueur') }}</template>
                </p>
              </div>
              <span class="shrink-0 text-[16px]/[1.4] font-bold tabular-nums" :class="ligne.score > 0 ? 'text-af-encre' : 'text-af-atone'">
                {{ formaterNombre(ligne.score) }}
              </span>
            </li>
          </ol>
        </section>

        <!-- Classements de membres -->
        <template v-else-if="vue === 'classement'">
          <section v-if="podiumMembres.length >= 2" class="rounded-lg border border-af-bordure bg-af-surface px-4 pt-6" aria-label="Podium de la saison">
            <JeuPodium :places="podiumMembres" />
          </section>

          <!-- La position du membre quand elle n'est pas dans la page affichée -->
          <section
            v-if="membres?.moi && !moiVisible"
            class="rounded-lg border border-af-chocolat/40 bg-af-surface"
          >
            <h2 class="px-5 pt-4 pb-1 text-[14px]/[1.4] font-bold text-af-chocolat">{{ t('jeu.championship.votre_position') }}</h2>
            <JeuTableauClassement :lignes="membres.moi.voisins" :moi-id="moiId" />
          </section>

          <section class="rounded-lg border border-af-bordure bg-af-surface" :class="chargementListe && 'opacity-60'">
            <JeuTableauClassement :lignes="membres?.elements ?? []" :moi-id="moiId">
              <template #vide>
                {{ t('jeu.championship.personne') }}
              </template>
            </JeuTableauClassement>
          </section>

          <nav v-if="totalPages > 1" class="flex items-center justify-center gap-4" :aria-label="t('jeu.championship.pages')">
            <AfricansBouton variante="secondaire" :desactive="page <= 1" @click="page -= 1">{{ t('commun.actions.precedent') }}</AfricansBouton>
            <span class="text-[14px]/[1.4] text-af-corps">{{ t('commun.compteurs.page_sur', { page, total: totalPages }) }}</span>
            <AfricansBouton variante="secondaire" :desactive="page >= totalPages" @click="page += 1">{{ t('commun.actions.suivant') }}</AfricansBouton>
          </nav>
        </template>
      </template>
    </div>

    <!-- Rail du classement : mon pays et comment marquer. Sans lui, la
         colonne de droite restait vide sur grand écran. -->
    <template v-if="vue === 'classement'" #rail>
      <section v-if="monPays" class="flex flex-col gap-3 rounded-lg border border-af-bordure bg-af-surface p-4" aria-labelledby="titre-mon-pays">
        <h2 id="titre-mon-pays" class="text-[15px]/[1.4] font-bold text-af-encre">Mon pays</h2>
        <div class="flex items-center gap-3">
          <img v-if="monPays.iso2" :src="drapeau(monPays.iso2)!" alt="" class="h-9 w-14 rounded border border-af-bordure object-cover">
          <div class="min-w-0">
            <p class="truncate text-[15px] font-bold text-af-encre">{{ monPays.nom }}</p>
            <p class="text-[12.5px] text-af-atone">
              {{ monPays.rang ? `${ordinal(monPays.rang)} sur ${paysEnTete.length}` : 'Pas encore classé' }}
              · {{ monPays.joueurs }} joueur{{ monPays.joueurs > 1 ? 's' : '' }}
            </p>
          </div>
          <span class="ml-auto text-[18px] font-bold tabular-nums text-af-chocolat">{{ monPays.score }}</span>
        </div>
        <JeuBoutonJeu variante="contour" icone="fa-solid fa-earth-africa" @click="vue = 'carte'">Voir la carte</JeuBoutonJeu>
      </section>
      <JeuRailAffrontements
        actuel="/activites/championship"
        :astuces="['Chaque bonne réponse, partout dans les Activités, compte pour la saison.', 'Vos points vont à votre pays d\'origine (ou de résidence).', 'Le score d\'un pays est celui de ses meilleurs joueurs : un petit pays peut devancer un grand.']"
      />
    </template>

    <!-- Rail de la carte : la fiche du pays choisi (ou mon pays), et la légende. -->
    <template v-if="vue === 'carte'" #rail>
      <div ref="ficheRef" class="scroll-mt-24">
        <JeuFichePaysClassement
          v-if="paysChoisi"
          :pays-id="paysChoisi.pays_id"
          :lancement="lancementPays"
          :erreur="erreurPays"
          @jouer="jouerSurPays"
        />
        <section v-else-if="monPays" class="flex flex-col gap-3 rounded-lg border border-af-bordure bg-af-surface p-4">
          <h2 class="text-[15px]/[1.4] font-bold text-af-encre">Mon pays</h2>
          <div class="flex items-center gap-3">
            <img v-if="monPays.iso2" :src="drapeau(monPays.iso2)!" alt="" class="h-9 w-14 rounded border border-af-bordure object-cover">
            <div class="min-w-0">
              <p class="truncate text-[15px] font-bold text-af-encre">{{ monPays.nom }}</p>
              <p class="text-[12.5px] text-af-atone">{{ monPays.rang ? `${ordinal(monPays.rang)} sur ${paysEnTete.length}` : 'Pas encore classé' }}</p>
            </div>
            <span class="ml-auto text-[18px] font-bold tabular-nums text-af-chocolat">{{ monPays.score }}</span>
          </div>
          <JeuBoutonJeu variante="contour" icone="fa-solid fa-location-dot" @click="monPays.iso2 && choisirPays(monPays.iso2.toLowerCase())">
            Voir sa fiche
          </JeuBoutonJeu>
        </section>
      </div>
      <section class="flex flex-col gap-3 rounded-lg border border-af-bordure bg-af-surface p-4" aria-labelledby="titre-legende">
        <h2 id="titre-legende" class="flex items-center gap-2 text-[15px]/[1.4] font-bold text-af-encre">
          <font-awesome-icon icon="fa-solid fa-ranking-star" class="text-af-or" /> {{ t('jeu.championship.legende') }}
        </h2>
        <ul class="grid grid-cols-2 gap-2" role="list">
          <li v-for="palier in PALIERS_RANG" :key="palier.libelle" class="flex items-center gap-2 text-[13px] text-af-corps">
            <span class="size-4 shrink-0 rounded-full ring-2 ring-black/10" :style="{ backgroundColor: palier.couleur }" />
            {{ te(palier.cle) ? t(palier.cle) : palier.libelle }}
          </li>
          <li class="col-span-2 flex items-center gap-2 text-[13px] text-af-corps">
            <span class="size-4 shrink-0 rounded-full ring-2 ring-black/10" :style="{ backgroundColor: COULEUR_SANS_JOUEUR }" />
            {{ t('jeu.championship.aucun_joueur') }}
          </li>
        </ul>
      </section>
    </template>
  </NuxtLayout>
</template>

<style scoped>
/* Sur la carte de nuit, des frontières discrètes : le blanc plein découpait trop. */
.carte-championnat :deep(.map-path) {
  stroke: rgb(255 255 255 / 0.2);
}
</style>
