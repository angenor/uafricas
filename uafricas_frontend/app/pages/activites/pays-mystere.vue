<script setup lang="ts">
/**
 * Pays mystère (feature 021, US2) : deviner un pays caché en six essais.
 *
 * Après chaque essai faux, le serveur dit la distance, la direction, si l'on
 * se rapproche (« plus chaud ») et débloque un indice. Le pays attendu
 * n'arrive qu'avec la correction, quand la manche se clôt : trouvé, sixième
 * essai, ou temps écoulé.
 *
 * Score dégressif (décision du porteur) : 4 points au 1er ou 2e essai, 2 au
 * 3e ou 4e, 1 au 5e ou 6e. Seulement à la découverte, comme partout.
 */
import { PAYS_AFRICAINS_ISO2 } from '~/constants/afripulsePaysAutorises'
import { NOMS_PAYS_FR } from '~/utils/carteAfrique'
import { messageErreurJeu, type CorrectionAPI, type IssueReponse, type PartieAPI, type PresentationAPI } from '~/composables/useJeu'
import {
  ESSAIS_MAX_MYSTERE,
  MINIMUM_SERIE_MYSTERE,
  couleurChaleur,
  scoreSelonEssais,
  type EssaiFauxAPI,
  type ZoneMystereAPI,
} from '~/composables/usePaysMystere'
import type { ZonePose } from '~/composables/usePoseLePays'
import type { HumeurGriot } from '~/components/jeu/ludique/Griot.vue'

definePageMeta({ layout: false })

useHead({ title: 'Pays mystère | Activités | AfricanS' })

const userStore = useUserStore()
const { redirigerVersConnexion } = useAuth()
const { chargerZones, lancer, essayer } = usePaysMystere()
const { obtenirPartie, suivante, repondre } = useJeu()
const { sonActif, basculerSon, jouer } = useSonsJeu()

const connecte = computed(() => !!userStore.accessToken)

// ── Choix ─────────────────────────────────────────────────────────────────
const zones = ref<ZoneMystereAPI[]>([])
const zone = ref<ZonePose>('ouest')
const chargement = ref(true)
const erreur = ref('')
const zoneChoisie = computed(() => zones.value.find(z => z.code === zone.value) ?? null)
const paysDeZone = computed(() => zoneChoisie.value?.pays ?? [])

const charger = async () => {
  chargement.value = true
  try {
    zones.value = await chargerZones()
  }
  catch (e) {
    erreur.value = messageErreurJeu(e, 'Les zones n\'ont pas pu être chargées.')
  }
  finally {
    chargement.value = false
  }
}

// ── Jeu ───────────────────────────────────────────────────────────────────
type Ecran = 'choix' | 'jeu' | 'fin'
const ecran = ref<Ecran>('choix')
const partie = ref<PartieAPI | null>(null)
const presentation = ref<PresentationAPI | null>(null)
const correction = ref<CorrectionAPI | null>(null)
const essais = ref<EssaiFauxAPI[]>([])
const envoi = ref(false)
const choixListe = ref<string | null>(null)
const humeur = ref<HumeurGriot>('accueil')
const phraseGriot = ref<string | null>(null)

/** Bilan de chaque manche, pour le récapitulatif. */
interface Manche { pays: string, nom: string, trouve: boolean, essais: number }
const manches = ref<Manche[]>([])

const indices = computed(() => essais.value.map(e => e.indice).filter((i): i is string => !!i))
const essaisRestants = computed(() => ESSAIS_MAX_MYSTERE - essais.value.length)
const verrouillee = computed(() => envoi.value || correction.value != null)
const derniere = computed(() => presentation.value != null && presentation.value.rang >= presentation.value.sur)

const avancer = async () => {
  if (!partie.value) return
  envoi.value = true
  erreur.value = ''
  try {
    const res = await suivante(partie.value.id)
    if (!res || res.terminee) {
      partie.value = await obtenirPartie(partie.value.id)
      presentation.value = null
      ecran.value = 'fin'
      await charger()
      return
    }
    presentation.value = res
    correction.value = null
    essais.value = []
    choixListe.value = null
    humeur.value = 'accueil'
    phraseGriot.value = res.rang === 1
      ? 'J\'ai un pays en tête. Désignez-en un, je vous dirai si vous chauffez.'
      : 'Un nouveau pays mystère. À vous !'
  }
  catch (e) {
    erreur.value = messageErreurJeu(e, 'La manche suivante n\'a pas pu être chargée.')
  }
  finally {
    envoi.value = false
  }
}

const demarrer = async () => {
  if (!connecte.value) {
    redirigerVersConnexion()
    return
  }
  envoi.value = true
  erreur.value = ''
  try {
    partie.value = await lancer(zone.value)
    manches.value = []
    ecran.value = 'jeu'
    envoi.value = false
    await avancer()
  }
  catch (e) {
    envoi.value = false
    erreur.value = messageErreurJeu(e, 'La série n\'a pas pu être lancée.')
  }
}

const cloreManche = (c: CorrectionAPI) => {
  correction.value = c
  const trouve = c.issue === 'bonne'
  const n = essais.value.length + (c.issue === 'sans_reponse' ? 0 : 1)
  manches.value.push({ pays: c.bon_pays?.iso ?? '', nom: c.bon_pays?.nom ?? '', trouve, essais: n })
  if (trouve) {
    humeur.value = n <= 2 ? 'serie' : 'bravo'
    jouer(n <= 2 ? 'serie' : 'juste')
    phraseGriot.value = `Trouvé en ${n} essai${n > 1 ? 's' : ''} : ${c.bon_pays?.nom}.`
  }
  else {
    humeur.value = 'oups'
    jouer('faux')
    phraseGriot.value = c.issue === 'sans_reponse'
      ? `Le temps a filé. C'était ${c.bon_pays?.nom}.`
      : `C'était ${c.bon_pays?.nom}. La prochaine sera la bonne !`
  }
}

const proposer = async (iso: string | null) => {
  if (!iso || !partie.value || !presentation.value || verrouillee.value) return
  if (essais.value.some(e => e.pays === iso)) {
    phraseGriot.value = 'Vous l\'avez déjà proposé : essayez un autre pays.'
    return
  }
  envoi.value = true
  erreur.value = ''
  try {
    const r = await essayer(partie.value.id, presentation.value.rang, iso)
    if (!r) return
    if (r.termine && r.correction) {
      cloreManche(r.correction)
    }
    else if (r.essai) {
      const e = r.essai
      essais.value.push(e)
      const sens = e.plus_chaud == null ? '' : e.plus_chaud ? 'Plus chaud ! ' : 'Plus froid… '
      humeur.value = e.plus_chaud === false ? 'oups' : 'accueil'
      jouer(e.plus_chaud === false ? 'faux' : 'juste')
      phraseGriot.value = `${sens}Il est à ${e.distance_km.toLocaleString('fr-FR')} km, ${e.direction}.`
    }
    choixListe.value = null
  }
  catch (e) {
    erreur.value = messageErreurJeu(e, 'Votre essai n\'a pas pu être enregistré.')
  }
  finally {
    envoi.value = false
  }
}

/** Temps écoulé : la manche se clôt, le pays est révélé. */
const expirer = async () => {
  if (!partie.value || !presentation.value || correction.value) return
  envoi.value = true
  try {
    const c = await repondre(partie.value.id, presentation.value.rang, null)
    if (c) cloreManche(c)
  }
  catch (e) {
    erreur.value = messageErreurJeu(e)
  }
  finally {
    envoi.value = false
  }
}

const changerDeZone = () => {
  ecran.value = 'choix'
  partie.value = null
}

// ── Carte ─────────────────────────────────────────────────────────────────
const dansLaZone = (iso: string) => paysDeZone.value.includes(iso)
const nomPays = (iso: string) => NOMS_PAYS_FR[iso] ?? iso.toUpperCase()

const couleurJeu = (_v: number, iso: string) => {
  const c = correction.value
  if (c?.bon_pays?.iso === iso) return '#228B22'
  const essai = essais.value.find(e => e.pays === iso)
  if (essai) return couleurChaleur(essai.distance_km)
  return dansLaZone(iso) ? '#f6e3d3' : '#e5e7eb'
}

const classeJeu = (iso: string) => {
  if (correction.value?.bon_pays?.iso === iso) return 'pays-juste'
  const dernier = essais.value.at(-1)
  if (dernier?.pays === iso && !correction.value) return 'pays-faux'
  return dansLaZone(iso) ? undefined : 'pays-hors-zone'
}

const bulleJeu = (_v: number, iso: string) => {
  const essai = essais.value.find(e => e.pays === iso)
  if (essai) return `${essai.distance_km.toLocaleString('fr-FR')} km, ${essai.direction}`
  return verrouillee.value ? '' : 'Toucher pour proposer'
}

const paysListe = computed(() =>
  PAYS_AFRICAINS_ISO2
    .filter(iso => dansLaZone(iso) && !essais.value.some(e => e.pays === iso))
    .map(iso => ({ iso, nom: nomPays(iso) }))
    .sort((a, b) => a.nom.localeCompare(b.nom, 'fr')),
)

const trouves = computed(() => manches.value.filter(m => m.trouve).length)
const quitterOuvert = ref(false)
/** Une case de progression par pays mystère déjà joué. */
const issuesHud = computed<Record<number, IssueReponse>>(() =>
  Object.fromEntries(manches.value.map((m, i) => [i + 1, m.trouve ? 'bonne' : 'mauvaise'])),
)
const PALIERS_POINTS = [
  { essais: '1er ou 2e essai', points: 4, classe: 'bg-af-or text-[#3a2200]' },
  { essais: '3e ou 4e essai', points: 2, classe: 'bg-[#c9ced6] text-af-encre' },
  { essais: '5e ou 6e essai', points: 1, classe: 'bg-[#d08a54] text-white' },
]
const CHALEURS = [
  { couleur: '#b91c1c', libelle: 'Moins de 500 km : brûlant' },
  { couleur: '#ea580c', libelle: '500 à 1 000 km : chaud' },
  { couleur: '#f59e0b', libelle: '1 000 à 2 000 km : tiède' },
  { couleur: '#60a5fa', libelle: '2 000 à 3 500 km : froid' },
  { couleur: '#2563eb', libelle: 'Au-delà : glacial' },
]

onMounted(charger)
</script>

<template>
  <!-- La partie se joue en plein écran, comme Pose le pays. -->
  <NuxtLayout :name="ecran === 'jeu' ? 'africans-jeu' : 'africans'">
    <template #fil-ariane>
      <AfricansFilAriane :segments="[{ libelle: 'Activités', vers: '/activites' }, { libelle: 'Pays mystère' }]" />
    </template>

    <template v-if="ecran === 'choix'" #rail>
      <section class="flex flex-col gap-3 rounded-lg border border-af-bordure bg-af-surface p-4" aria-labelledby="titre-points-mystere">
        <h2 id="titre-points-mystere" class="flex items-center gap-2 text-[15px]/[1.4] font-bold text-af-encre">
          <font-awesome-icon icon="fa-solid fa-star" class="text-af-or" /> Les points
        </h2>
        <ul class="flex flex-col gap-2" role="list">
          <li v-for="p in PALIERS_POINTS" :key="p.essais" class="flex items-center gap-3 text-[13px] text-af-corps">
            <span class="grid size-9 shrink-0 place-items-center rounded-full text-[14px] font-extrabold" :class="p.classe">{{ p.points }}</span>
            Trouvé au {{ p.essais }}
          </li>
        </ul>
      </section>
      <section class="flex flex-col gap-3 rounded-lg border border-af-bordure bg-af-surface p-4" aria-labelledby="titre-chaud-froid">
        <h2 id="titre-chaud-froid" class="text-[15px]/[1.4] font-bold text-af-encre">Chaud ou froid</h2>
        <ul class="flex flex-col gap-1.5" role="list">
          <li v-for="c in CHALEURS" :key="c.libelle" class="flex items-center gap-2 text-[13px] text-af-corps">
            <span class="size-4 shrink-0 rounded-full" :style="{ background: c.couleur }" /> {{ c.libelle }}
          </li>
        </ul>
      </section>
    </template>

    <div class="mx-auto flex w-full flex-col gap-5" :class="ecran === 'jeu' ? 'flex-1' : 'max-w-4xl pb-24'">
      <p
        v-if="erreur"
        class="flex items-center gap-2 rounded-lg border border-af-live/30 bg-af-live/5 px-4 py-3 text-[14px]/[1.4] text-af-live"
        role="alert"
      >
        <font-awesome-icon icon="fa-solid fa-circle-exclamation" />
        {{ erreur }}
      </p>

      <!-- ═══ Choix de la zone ═══ -->
      <template v-if="ecran === 'choix'">
        <JeuEnTeteJeu
          sur-titre="Jeu de carte"
          titre="Pays mystère"
          accroche="J'ai un pays en tête. Chaque essai vous dit si vous chauffez, à quelle distance et dans quelle direction."
          :images="['/medias-jeu/sites/mr-chinguetti.jpg', '/medias-jeu/sites/na-sossusvlei.jpg']"
          :regles="['5 pays', '6 essais chacun', '2 minutes']"
        >
          <template #scene>
            <img src="/images/jeu/griot/accueil.svg" alt="" class="mx-auto w-40 drop- sm:w-48" aria-hidden="true">
          </template>
        </JeuEnTeteJeu>

        <div v-if="chargement" class="h-48 animate-pulse rounded-lg bg-af-bordure" />

        <template v-else>
          <section class="flex flex-col gap-3">
            <h2 class="text-[18px]/[1.3] font-extrabold text-af-encre">La zone du mystère</h2>
            <div class="grid grid-cols-2 gap-2 sm:grid-cols-3">
              <button
                v-for="z in zones"
                :key="z.code"
                type="button"
                class="rounded-lg border-2 px-3.5 py-3 text-left text-[14.5px]/[1.3] font-bold transition focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-af-chocolat active:translate-y-0.5 disabled:cursor-not-allowed disabled:opacity-50"
                :class="zone === z.code
                  ? 'border-af-orange bg-af-orange/15 text-af-encre'
                  : 'border-af-bordure bg-af-surface text-af-corps hover:border-af-orange/60'"
                :aria-pressed="zone === z.code"
                :disabled="z.disponibles < MINIMUM_SERIE_MYSTERE"
                @click="zone = z.code"
              >
                {{ z.libelle }}
                <span class="block text-[12px] font-normal text-af-atone">
                  {{ z.disponibles < MINIMUM_SERIE_MYSTERE ? 'Bientôt disponible' : `${z.pays.length} pays` }}
                </span>
              </button>
            </div>
          </section>

          <div class="flex flex-wrap items-center justify-between gap-3 rounded-lg bg-af-surface p-4 shadow-sm">
            <p class="text-[14px] font-semibold text-af-corps">{{ zoneChoisie?.libelle }} · 5 pays à deviner</p>
            <JeuBoutonJeu
              v-if="connecte"
              icone="fa-solid fa-magnifying-glass-location"
              :desactive="envoi || (zoneChoisie?.disponibles ?? 0) < MINIMUM_SERIE_MYSTERE"
              @click="demarrer"
            >
              {{ envoi ? 'Préparation…' : 'Commencer' }}
            </JeuBoutonJeu>
            <AfricansBouton v-else variante="secondaire" @click="redirigerVersConnexion">
              Se connecter pour jouer
            </AfricansBouton>
          </div>
        </template>
      </template>

      <!-- ═══ Jeu (plein écran) ═══ -->
      <template v-else-if="ecran === 'jeu' && presentation">
        <JeuHudPartie
          :rang="presentation.rang"
          :sur="presentation.sur"
          :issues="issuesHud"
          :serie="0"
          :score="0"
          :avec-score="false"
          :son-actif="sonActif"
          @quitter="quitterOuvert = true"
          @basculer-son="basculerSon"
        />

        <div class="mx-auto flex w-full max-w-3xl flex-1 flex-col gap-3 px-4 pt-3 pb-40">
          <!-- Le griot parle dans une seule bulle : consigne, puis chaud/froid. -->
          <div class="flex items-center gap-3">
            <JeuLudiqueGriot :humeur="humeur" :phrase="null" :taille="56" />
            <p class="min-w-0 flex-1 rounded-lg bg-af-surface px-4 py-2.5 text-[16px]/[1.35] font-extrabold text-af-encre shadow-sm sm:text-[18px]/[1.35]" aria-live="polite">
              {{ phraseGriot || 'Quel pays ai-je en tête ? Touchez-en un.' }}
            </p>
          </div>

          <JeuMinuteur
            :key="presentation.rang"
            :expire-a="presentation.expire_a ?? presentation.maintenant"
            :maintenant="presentation.maintenant"
            :duree-s="120"
            :arrete="correction != null"
            @expire="expirer"
          />

          <div class="rounded-lg bg-af-surface p-2 shadow-sm [&_svg.africa-map]:max-h-[max(280px,calc(100svh-22rem))]!">
            <CommonCarteAfriqueValeurs
              :comptes="{}"
              :selected-iso="null"
              :cadrer-sur="zone === 'afrique' ? undefined : paysDeZone"
              :couleur="couleurJeu"
              :est-cliquable="(iso: string) => !verrouillee && dansLaZone(iso) && !essais.some(e => e.pays === iso)"
              :classe-pays="classeJeu"
              :libelle-bulle="bulleJeu"
              bulle-vide=""
              @select="proposer"
            />
          </div>

          <!-- Les essais en pastilles de chaleur, les indices en dessous. -->
          <ul v-if="essais.length" class="flex flex-wrap gap-2" aria-label="Vos essais">
            <li
              v-for="e in essais"
              :key="e.numero"
              class="inline-flex items-center gap-2 rounded-full bg-af-surface py-1 pr-3 pl-1 text-[13px] font-bold text-af-encre shadow-sm"
            >
              <span class="size-6 shrink-0 rounded-full" :style="{ background: couleurChaleur(e.distance_km) }" aria-hidden="true" />
              {{ e.nom }}
              <span class="font-semibold text-af-atone tabular-nums">{{ e.distance_km.toLocaleString('fr-FR') }} km {{ e.direction }}</span>
              <font-awesome-icon
                v-if="e.plus_chaud != null"
                :icon="e.plus_chaud ? 'fa-solid fa-temperature-high' : 'fa-solid fa-temperature-low'"
                :class="e.plus_chaud ? 'text-[#ea580c]' : 'text-[#2563eb]'"
                :aria-label="e.plus_chaud ? 'plus chaud' : 'plus froid'"
              />
            </li>
          </ul>
          <ol v-if="indices.length" class="flex flex-col gap-1.5" aria-label="Indices">
            <li v-for="(i, k) in indices" :key="k" class="flex items-start gap-2 rounded-lg bg-af-or/15 px-3 py-2 text-[14px]/[1.4] text-af-encre">
              <font-awesome-icon icon="fa-solid fa-lightbulb" class="mt-0.5 text-af-chocolat" /> {{ i }}
            </li>
          </ol>
        </div>

        <!-- Barre du bas : essais restants, puis la liste ou la suite. -->
        <div class="fixed inset-x-0 bottom-0 z-20 border-t border-af-bordure bg-af-surface">
          <div class="mx-auto flex w-full max-w-3xl flex-wrap items-center gap-3 px-4 py-3">
            <span class="inline-flex items-center gap-1.5 text-[14px] font-bold tabular-nums text-af-corps" aria-label="Essais restants">
              <font-awesome-icon icon="fa-solid fa-crosshairs" class="text-af-chocolat" />
              {{ correction ? 0 : essaisRestants }} essai{{ essaisRestants > 1 ? 's' : '' }}
            </span>
            <span class="inline-flex items-center gap-1.5 text-[14px] font-bold tabular-nums text-af-vert" aria-label="Pays trouvés">
              <font-awesome-icon icon="fa-solid fa-check" /> {{ trouves }}
            </span>
            <template v-if="!correction">
              <label class="ml-auto min-w-[10rem] flex-1 sm:max-w-64">
                <span class="sr-only">Proposer un pays dans la liste</span>
                <select
                  v-model="choixListe"
                  :disabled="verrouillee"
                  class="w-full rounded-full border-2 border-af-bordure bg-af-surface px-3 py-2 text-[14px] text-af-encre focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-af-chocolat disabled:text-af-atone"
                >
                  <option :value="null" disabled>⌨ Liste des pays</option>
                  <option v-for="p in paysListe" :key="p.iso" :value="p.iso">{{ p.nom }}</option>
                </select>
              </label>
              <JeuBoutonJeu icone="fa-solid fa-check" :desactive="verrouillee || !choixListe" @click="proposer(choixListe)">Proposer</JeuBoutonJeu>
            </template>
            <template v-else>
              <p class="min-w-0 flex-1 text-[14px]/[1.4] text-af-corps">
                <strong class="text-af-encre">{{ correction.bon_pays?.nom }}</strong>
                <template v-if="correction.score_gagne > 0"> · +{{ correction.score_gagne }}</template>
                <template v-else-if="correction.issue === 'bonne'"> · déjà trouvé : sans score</template>
              </p>
              <JeuBoutonJeu :icone="derniere ? 'fa-solid fa-trophy' : 'fa-solid fa-chevron-right'" :desactive="envoi" @click="avancer">
                {{ derniere ? 'Voir le bilan' : 'Pays suivant' }}
              </JeuBoutonJeu>
            </template>
          </div>
        </div>

        <AfricansModale v-model="quitterOuvert" titre="Abandonner la série ?" icone="fa-solid fa-flag">
          <p class="text-[15px]/[1.5] text-af-corps">Les pays déjà trouvés gardent leur score.</p>
          <template #actions>
            <button type="button" class="text-base font-bold text-af-chocolat hover:opacity-70" @click="quitterOuvert = false">Continuer</button>
            <JeuBoutonJeu variante="contour" icone="fa-solid fa-flag" @click="quitterOuvert = false; changerDeZone()">Abandonner</JeuBoutonJeu>
          </template>
        </AfricansModale>
        <JeuAstuceGriot cle="pays-mystere" texte="Touchez un pays : je vous dirai si vous chauffez, et dans quelle direction chercher." />
      </template>

      <!-- ═══ Bilan ═══ -->
      <template v-else-if="ecran === 'fin' && partie">
        <JeuLudiqueEcranFin
          :titre="trouves === manches.length && manches.length > 0 ? 'Tous trouvés !' : 'Série terminée'"
          :score="partie.score_gagne"
          :phrase="`${trouves} pays mystère${trouves > 1 ? 's' : ''} trouvé${trouves > 1 ? 's' : ''} sur ${partie.nombre_epreuves}.`"
        >
          <ul class="flex w-full max-w-md flex-col gap-1.5 text-left text-[14px]/[1.4]">
            <li v-for="(m, k) in manches" :key="k" class="flex items-center justify-between gap-3">
              <span class="flex items-center gap-2">
                <font-awesome-icon
                  :icon="m.trouve ? 'fa-solid fa-check' : 'fa-solid fa-xmark'"
                  :class="m.trouve ? 'text-af-vert' : 'text-af-live'"
                />
                {{ m.nom }}
              </span>
              <span class="text-af-corps">
                <template v-if="m.trouve">{{ m.essais }} essai{{ m.essais > 1 ? 's' : '' }} · {{ scoreSelonEssais(m.essais) }} pts au plus</template>
                <template v-else>non trouvé</template>
              </span>
            </li>
          </ul>
          <p v-if="partie.score_gagne === 0" class="text-[13px]/[1.4] text-af-atone">
            Un pays mystère ne rapporte du score que la première fois qu'on le trouve.
          </p>
          <template #actions>
            <AfricansBouton icone="fa-solid fa-rotate-right" :desactive="envoi" @click="demarrer">Rejouer</AfricansBouton>
            <AfricansBouton variante="secondaire" icone="fa-solid fa-earth-africa" @click="changerDeZone">
              Changer de zone
            </AfricansBouton>
          </template>
        </JeuLudiqueEcranFin>
      </template>
    </div>
  </NuxtLayout>
</template>
