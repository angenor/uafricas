<script setup lang="ts">
/**
 * « Pose le pays » (feature 020, US1) : situer des pays d'Afrique sur la carte,
 * par leur nom, leur capitale ou leur drapeau, en séries de 10.
 *
 * Trois écrans dans une seule page : le choix (zone × indice), le jeu, le
 * récapitulatif. La série est une partie ordinaire du moteur :
 *
 *   lancer → suivante → clic sur la carte = réponse → correction → 900 ms → suivante → … → bilan
 *
 * Ce que le serveur tient, et que cette page ne fait que refléter : la bonne
 * réponse n'arrive qu'avec la correction, le temps court depuis la
 * présentation, et une épreuve laissée sans réponse est comptée ainsi.
 *
 * Accessibilité (014, FR-010) : chaque question se joue aussi par la liste,
 * sans désavantage de temps.
 */
import { PAYS_AFRICAINS_ISO2 } from '~/constants/afripulsePaysAutorises'
import { NOMS_PAYS_FR } from '~/utils/carteAfrique'
import { urlMedia } from '~/utils/media'
import {
  messageErreurJeu,
  type CorrectionAPI,
  type IssueReponse,
  type PartieAPI,
  type PresentationAPI,
} from '~/composables/useJeu'
import {
  LIBELLES_INDICE,
  MINIMUM_SERIE_POSE,
  formaterTemps,
  type CombinaisonsPoseAPI,
  type IndicePose,
  type ZonePose,
} from '~/composables/usePoseLePays'
import type { HumeurGriot } from '~/components/jeu/ludique/Griot.vue'

definePageMeta({ layout: false })

useHead({ title: 'Pose le pays | Activités | AfricanS' })

const userStore = useUserStore()
const { redirigerVersConnexion } = useAuth()
const { chargerCombinaisons, lancer } = usePoseLePays()
const { obtenirPartie, suivante, repondre } = useJeu()
const { sonActif, basculerSon, jouer } = useSonsJeu()

const connecte = computed(() => !!userStore.accessToken)

// ── Choix ─────────────────────────────────────────────────────────────────
const catalogue = ref<CombinaisonsPoseAPI | null>(null)
const zone = ref<ZonePose>('ouest')
const indice = ref<IndicePose>('nom')
const chargement = ref(true)
const erreur = ref('')

const combinaison = (z: ZonePose, i: IndicePose) =>
  catalogue.value?.combinaisons.find(c => c.zone === z && c.indice === i) ?? null
const choisie = computed(() => combinaison(zone.value, indice.value))
const jouable = computed(() => (choisie.value?.disponibles ?? 0) >= MINIMUM_SERIE_POSE)
const paysDeZone = computed(() => catalogue.value?.zones.find(z => z.code === zone.value)?.pays ?? [])
const libelleZone = computed(() => catalogue.value?.zones.find(z => z.code === zone.value)?.libelle ?? '')

const charger = async () => {
  chargement.value = true
  erreur.value = ''
  try {
    catalogue.value = await chargerCombinaisons()
  }
  catch (e) {
    erreur.value = messageErreurJeu(e, 'Les zones de jeu n\'ont pas pu être chargées.')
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
const envoi = ref(false)
/** Pays choisi dans la liste accessible, en attente de « Valider ». */
const choixListe = ref<string | null>(null)

/** Ce qui a été joué, question par question : sert le récapitulatif. */
interface Coup { attendu: string, joue: string | null, juste: boolean }
const coups = ref<Coup[]>([])
const serieEnCours = ref(0)
const meilleureSerie = ref(0)

// Chrono d'affichage : le temps qui compte pour le record est celui du serveur.
const debutMs = ref(0)
const maintenantMs = ref(0)
let horloge: ReturnType<typeof setInterval> | null = null
let enchainement: ReturnType<typeof setTimeout> | null = null
const chronoMs = computed(() => (debutMs.value ? maintenantMs.value - debutMs.value : 0))

const arreterMinuteries = () => {
  if (horloge) clearInterval(horloge)
  if (enchainement) clearTimeout(enchainement)
  horloge = null
  enchainement = null
}
onBeforeUnmount(arreterMinuteries)

const humeur = ref<HumeurGriot>('accueil')
/** Les autres jeux de carte, dans le rail de l'écran de choix. */
const AUTRES_JEUX_CARTE = [
  { vers: '/activites/tour-afrique', icone: 'fa-solid fa-route', titre: 'Le Tour d\'Afrique', texte: 'Pays par pays, gagnez vos étoiles', fond: 'bg-af-vert' },
  { vers: '/activites/pays-mystere', icone: 'fa-solid fa-magnifying-glass-location', titre: 'Pays mystère', texte: 'Chaud ou froid, en six essais', fond: 'bg-af-orange' },
  { vers: '/activites/puzzle', icone: 'fa-solid fa-puzzle-piece', titre: 'Puzzle de la carte', texte: 'Reconstituez une région', fond: 'bg-af-indigo' },
]
const phraseGriot = ref<string | null>(null)

const bonnes = computed(() => coups.value.filter(c => c.juste).length)
const quitterOuvert = ref(false)
/** Les cases de progression de la barre de jeu, une par pays déjà joué. */
const issuesHud = computed<Record<number, IssueReponse>>(() =>
  Object.fromEntries(coups.value.map((c, i) => [i + 1, c.juste ? 'bonne' : c.joue ? 'mauvaise' : 'sans_reponse'])),
)
/** La consigne en une ligne : « Où est la Gambie ? » plutôt que l'énoncé long. */
const consigneCourte = computed(() => {
  const e = presentation.value?.epreuve
  if (!e) return ''
  if (estSilhouette.value) return 'Quel est ce pays ?'
  if (indice.value === 'drapeau') return 'Où est le pays de ce drapeau ?'
  // « Où se trouve ce pays : Gambie ? Désignez-le sur la carte. » → « Trouvez : Gambie » (sans article : il varie selon le pays)
  const nom = indice.value === 'nom' ? /:\s*(.+?)\s*\?/.exec(e.enonce)?.[1] : undefined
  if (nom) return `Trouvez : ${nom}`
  const capitale = indice.value === 'capitale' ? /capitale est (.+?)\.?$/.exec(e.enonce)?.[1] : undefined
  return capitale ? `Capitale : ${capitale}` : e.enonce
})

const avancer = async () => {
  if (!partie.value) return
  envoi.value = true
  try {
    const res = await suivante(partie.value.id)
    if (!res || res.terminee) {
      await terminer()
      return
    }
    correction.value = null
    choixListe.value = null
    presentation.value = res
  }
  catch (e) {
    erreur.value = messageErreurJeu(e, 'La question suivante n\'a pas pu être chargée.')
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
  if (!jouable.value) return
  erreur.value = ''
  envoi.value = true
  try {
    partie.value = await lancer(zone.value, indice.value)
    coups.value = []
    serieEnCours.value = 0
    meilleureSerie.value = 0
    humeur.value = 'accueil'
    phraseGriot.value = `${libelleZone.value}, ${LIBELLES_INDICE[indice.value].libelle.toLowerCase()} : à vous de jouer !`
    ecran.value = 'jeu'
    debutMs.value = Date.now()
    maintenantMs.value = debutMs.value
    arreterMinuteries()
    horloge = setInterval(() => { maintenantMs.value = Date.now() }, 100)
    envoi.value = false
    await avancer()
  }
  catch (e) {
    envoi.value = false
    erreur.value = messageErreurJeu(e, 'La série n\'a pas pu être lancée.')
  }
}

/**
 * Silhouette (feature 021) : une épreuve à CHOIX. On répond par une clé, et la
 * correction donne le pays, que la carte allume.
 */
const estSilhouette = computed(() => presentation.value?.epreuve?.type_reponse === 'choix')
/** Clé choisie à la Silhouette, pour colorer les propositions. */
const cleChoisie = ref<number | null>(null)

/** Envoie une clé (Silhouette) ou un pays (carte) ; `null` : le temps s'est écoulé. */
const envoyer = async (reponse: string | number | null) => {
  if (!partie.value || !presentation.value || correction.value || envoi.value) return
  envoi.value = true
  cleChoisie.value = typeof reponse === 'number' ? reponse : null
  try {
    const c = await repondre(
      partie.value.id,
      presentation.value.rang,
      typeof reponse === 'string' ? { pays: reponse } : reponse,
    )
    if (!c) return
    correction.value = c
    const juste = c.issue === 'bonne'
    coups.value.push({ attendu: c.bon_pays?.iso ?? '', joue: c.jouee?.pays ?? null, juste })
    if (juste) {
      serieEnCours.value += 1
      meilleureSerie.value = Math.max(meilleureSerie.value, serieEnCours.value)
      const enSerie = serieEnCours.value >= 3
      humeur.value = enSerie ? 'serie' : 'bravo'
      jouer(enSerie && serieEnCours.value % 3 === 0 ? 'serie' : 'juste')
      phraseGriot.value = enSerie ? `${serieEnCours.value} d'affilée !` : (c.explication ?? 'Bien vu !')
    }
    else {
      serieEnCours.value = 0
      humeur.value = 'oups'
      jouer('faux')
      phraseGriot.value = c.bon_pays
        ? `C'était ici : ${c.bon_pays.nom}. ${c.explication ?? ''}`.trim()
        : 'Le temps est écoulé.'
    }
    // L'erreur ne coupe jamais la lecture de la correction (FR-017) : on laisse
    // un peu plus de temps pour la lire.
    enchainement = setTimeout(avancer, juste ? 900 : 1800)
  }
  catch (e) {
    erreur.value = messageErreurJeu(e, 'Votre réponse n\'a pas pu être enregistrée.')
  }
  finally {
    envoi.value = false
  }
}

const terminer = async () => {
  arreterMinuteries()
  if (partie.value) partie.value = await obtenirPartie(partie.value.id)
  presentation.value = null
  correction.value = null
  ecran.value = 'fin'
  await charger()
}

const changerDeZone = () => {
  arreterMinuteries()
  ecran.value = 'choix'
  partie.value = null
}

// ── Carte ─────────────────────────────────────────────────────────────────
const dansLaZone = (iso: string) => paysDeZone.value.includes(iso)
const verrouillee = computed(() => envoi.value || correction.value != null)

const couleurJeu = (_v: number, iso: string) => {
  const c = correction.value
  if (c?.bon_pays) {
    if (iso === c.bon_pays.iso) return '#228B22'
    if (iso === c.jouee?.pays) return '#dc2626'
  }
  // Pays déjà trouvés pendant la série : ils restent allumés, plus clairs.
  const coup = coups.value.find(k => k.attendu === iso)
  if (coup) return coup.juste ? '#86c986' : '#f3a3a3'
  return dansLaZone(iso) ? '#f6e3d3' : '#e5e7eb'
}

const classeJeu = (iso: string) => {
  const c = correction.value
  if (c?.bon_pays?.iso === iso) return 'pays-juste'
  if (c && iso === c.jouee?.pays && iso !== c.bon_pays?.iso) return 'pays-faux'
  return dansLaZone(iso) ? undefined : 'pays-hors-zone'
}

const couleurFin = (_v: number, iso: string) => {
  const coup = coups.value.find(k => k.attendu === iso)
  if (coup) return coup.juste ? '#228B22' : '#dc2626'
  return dansLaZone(iso) ? '#f6e3d3' : '#e5e7eb'
}

const bulleFin = (_v: number, iso: string) => {
  const coup = coups.value.find(k => k.attendu === iso)
  if (!coup) return ''
  return coup.juste ? 'Trouvé' : `Manqué${coup.joue ? ` (vous aviez désigné ${nomPays(coup.joue)})` : ''}`
}

const nomPays = (iso: string) => NOMS_PAYS_FR[iso] ?? iso.toUpperCase()

const paysListe = computed(() =>
  PAYS_AFRICAINS_ISO2
    .filter(iso => dansLaZone(iso))
    .map(iso => ({ iso, nom: nomPays(iso) }))
    .sort((a, b) => a.nom.localeCompare(b.nom, 'fr')),
)

const drapeau = computed(() => urlMedia(presentation.value?.epreuve?.media_url))

const classeProposition = (cle: number) => {
  const c = correction.value
  if (!c) return 'border-af-bordure bg-af-surface text-af-encre hover:border-af-chocolat'
  if (cle === c.bonne_cle) return 'border-af-vert bg-af-vert/10 font-bold text-af-encre'
  if (cle === cleChoisie.value) return 'border-af-live bg-af-live/5 text-af-encre'
  return 'border-af-bordure text-af-atone'
}

const titreFin = computed(() => {
  const p = partie.value
  if (!p) return 'Série terminée'
  if (p.pose?.nouveau_record) return 'Nouveau record !'
  return p.bonnes === p.nombre_epreuves ? 'Sans faute !' : 'Série terminée'
})

onMounted(charger)
</script>

<template>
  <!-- La partie se joue en plein écran (gabarit `africans-jeu`, comme les
       quiz) : la carte, la consigne et le chrono tiennent sans défiler. -->
  <NuxtLayout :name="ecran === 'jeu' ? 'africans-jeu' : 'africans'">
    <template #fil-ariane>
      <AfricansFilAriane :segments="[{ libelle: 'Activités', vers: '/activites' }, { libelle: 'Pose le pays' }]" />
    </template>

    <!-- Rail, à l'écran de choix seulement : pendant la partie, la carte
         prend toute la place. -->
    <template v-if="ecran === 'choix'" #rail>
      <section v-if="catalogue" class="flex flex-col gap-3 rounded-[14px] border border-af-bordure bg-af-surface p-4" aria-labelledby="titre-records">
        <h2 id="titre-records" class="flex items-center gap-2 text-[15px]/[1.4] font-bold text-af-encre">
          <font-awesome-icon icon="fa-solid fa-trophy" class="text-af-or" />
          Vos records · {{ libelleZone }}
        </h2>
        <ul class="flex flex-col gap-2" role="list">
          <li v-for="(info, code) in LIBELLES_INDICE" :key="code" class="flex items-center gap-2.5 text-[13px]">
            <font-awesome-icon :icon="info.icone" class="w-4 text-af-chocolat" />
            <span class="flex-1 text-af-corps">{{ info.libelle }}</span>
            <span v-if="combinaison(zone, code)?.record" class="font-bold tabular-nums text-af-encre">
              {{ combinaison(zone, code)?.record?.bonnes }}/{{ combinaison(zone, code)?.record?.total }} · {{ formaterTemps(combinaison(zone, code)?.record?.temps_ms ?? 0) }}
            </span>
            <span v-else class="text-af-atone-2">—</span>
          </li>
        </ul>
      </section>
      <section class="flex flex-col gap-3 rounded-[14px] border border-af-bordure bg-af-surface p-4" aria-labelledby="titre-autres-cartes">
        <h2 id="titre-autres-cartes" class="text-[15px]/[1.4] font-bold text-af-encre">Autres jeux de carte</h2>
        <NuxtLink v-for="j in AUTRES_JEUX_CARTE" :key="j.vers" :to="j.vers" class="group flex items-center gap-3 rounded-xl p-1.5 transition hover:bg-af-fond">
          <span class="grid size-10 shrink-0 place-items-center rounded-xl text-white shadow-[0_3px_0_rgb(0_0_0/0.15)]" :class="j.fond" aria-hidden="true"><font-awesome-icon :icon="j.icone" /></span>
          <span class="flex min-w-0 flex-col">
            <span class="text-[14px] font-extrabold text-af-encre group-hover:text-af-chocolat">{{ j.titre }}</span>
            <span class="truncate text-[12px] text-af-atone">{{ j.texte }}</span>
          </span>
        </NuxtLink>
      </section>
    </template>

    <div class="mx-auto flex w-full flex-col gap-5" :class="ecran === 'jeu' ? 'flex-1' : 'max-w-4xl pb-24'">
      <p
        v-if="erreur"
        class="flex items-center gap-2 rounded-[10px] border border-af-live/30 bg-af-live/5 px-4 py-3 text-[14px]/[1.4] text-af-live"
        role="alert"
      >
        <font-awesome-icon icon="fa-solid fa-circle-exclamation" />
        {{ erreur }}
      </p>

      <!-- ═══ Choix de la zone et de l'indice ═══ -->
      <template v-if="ecran === 'choix'">
        <JeuEnTeteJeu
          sur-titre="Jeu de carte"
          titre="Pose le pays"
          accroche="Je dis un pays, vous le posez sur la carte. Dix questions, le plus vite possible !"
          :images="['/medias-jeu/sites/mg-allee-baobabs.jpg', '/medias-jeu/sites/na-sossusvlei.jpg']"
          :regles="['Une zone', 'Un indice', 'Dix pays à poser']"
        >
          <template #scene>
            <img src="/images/jeu/griot/accueil.svg" alt="" class="mx-auto w-40 drop-shadow-[0_10px_0_rgb(0_0_0/0.25)] sm:w-48" aria-hidden="true">
          </template>
        </JeuEnTeteJeu>

        <div v-if="chargement" class="h-64 animate-pulse rounded-[14px] bg-af-bordure" />

        <template v-else-if="catalogue">
          <section class="flex flex-col gap-3">
            <h2 class="flex items-center gap-2 text-[18px]/[1.3] font-extrabold text-af-encre"><span class="grid size-7 place-items-center rounded-full bg-af-orange text-[13px] text-af-encre">1</span> La zone</h2>
            <div class="grid grid-cols-2 gap-3 sm:grid-cols-3">
              <button
                v-for="z in catalogue.zones"
                :key="z.code"
                type="button"
                class="rounded-[14px] border-2 px-3.5 py-3 text-left text-[14.5px]/[1.3] font-bold transition focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-af-chocolat active:translate-y-0.5"
                :class="zone === z.code
                  ? 'border-af-orange bg-af-orange/15 text-af-encre shadow-[0_4px_0_#e0662a]'
                  : 'border-af-bordure bg-af-surface text-af-corps shadow-[0_4px_0_var(--color-af-bordure)] hover:border-af-orange/60'"
                :aria-pressed="zone === z.code"
                @click="zone = z.code"
              >
                {{ z.libelle }}
                <span class="block text-[12px] font-normal text-af-atone">{{ z.pays.length }} pays</span>
              </button>
            </div>
          </section>

          <section class="flex flex-col gap-3">
            <h2 class="flex items-center gap-2 text-[18px]/[1.3] font-extrabold text-af-encre"><span class="grid size-7 place-items-center rounded-full bg-af-orange text-[13px] text-af-encre">2</span> L'indice</h2>
            <div class="grid gap-3 sm:grid-cols-2">
              <button
                v-for="(info, code) in LIBELLES_INDICE"
                :key="code"
                type="button"
                class="flex flex-col gap-1 rounded-[14px] border-2 px-4 py-3 text-left transition focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-af-chocolat active:translate-y-0.5 disabled:cursor-not-allowed disabled:opacity-50"
                :class="indice === code
                  ? 'border-af-orange bg-af-orange/15 shadow-[0_4px_0_#e0662a]'
                  : 'border-af-bordure bg-af-surface shadow-[0_4px_0_var(--color-af-bordure)] hover:border-af-orange/60'"
                :aria-pressed="indice === code"
                :disabled="(combinaison(zone, code)?.disponibles ?? 0) < MINIMUM_SERIE_POSE"
                @click="indice = code"
              >
                <span class="flex items-center gap-2 text-[15px] font-bold text-af-encre">
                  <font-awesome-icon :icon="info.icone" class="text-af-chocolat" />
                  {{ info.libelle }}
                </span>
                <span class="text-[13px]/[1.4] text-af-corps">{{ info.aide }}</span>
                <span class="text-[12px]/[1.4] text-af-atone">
                  <template v-if="(combinaison(zone, code)?.disponibles ?? 0) < MINIMUM_SERIE_POSE">Bientôt disponible</template>
                  <template v-else>
                    {{ combinaison(zone, code)?.taille }} questions
                    <template v-if="combinaison(zone, code)?.record">
                      · record {{ combinaison(zone, code)?.record?.bonnes }}/{{ combinaison(zone, code)?.record?.total }}
                      en {{ formaterTemps(combinaison(zone, code)?.record?.temps_ms ?? 0) }}
                    </template>
                  </template>
                </span>
              </button>
            </div>
          </section>

          <div class="flex flex-wrap items-center justify-between gap-3 rounded-[16px] bg-af-surface p-4 shadow-sm">
            <p class="text-[14px]/[1.4] font-semibold text-af-corps">
              {{ libelleZone }} · {{ LIBELLES_INDICE[indice].libelle.toLowerCase() }}
            </p>
            <JeuBoutonJeu
              v-if="connecte"
              icone="fa-solid fa-location-dot"
              :desactive="!jouable || envoi"
              @click="demarrer"
            >
              {{ envoi ? 'Préparation…' : 'Jouer' }}
            </JeuBoutonJeu>
            <AfricansBouton v-else variante="secondaire" @click="redirigerVersConnexion">
              Se connecter pour jouer
            </AfricansBouton>
          </div>
        </template>
      </template>

      <!-- ═══ Jeu (plein écran) ═══ -->
      <template v-else-if="ecran === 'jeu'">
        <JeuHudPartie
          :rang="presentation?.rang ?? coups.length + 1"
          :sur="presentation?.sur ?? partie?.nombre_epreuves ?? 10"
          :issues="issuesHud"
          :serie="serieEnCours"
          :score="0"
          :avec-score="false"
          :son-actif="sonActif"
          @quitter="quitterOuvert = true"
          @basculer-son="basculerSon"
        />

        <div class="mx-auto flex w-full max-w-3xl flex-1 flex-col gap-3 px-4 pt-3 pb-28">
          <!-- La consigne tient dans la bulle du griot, qui réagit aussi à la
               correction : une seule zone de texte à lire. -->
          <div class="flex items-center gap-3">
            <JeuLudiqueGriot :humeur="humeur" :phrase="null" :taille="56" />
            <div class="flex min-w-0 flex-1 items-center gap-3 rounded-[16px] bg-af-surface px-4 py-2.5 shadow-sm">
              <img
                v-if="drapeau && !estSilhouette"
                :src="drapeau"
                alt="Le drapeau à situer"
                class="h-10 w-auto rounded border border-af-bordure"
              >
              <p class="text-[17px]/[1.3] font-extrabold text-af-encre sm:text-[19px]/[1.3]" aria-live="polite">
                {{ correction && phraseGriot ? phraseGriot : consigneCourte }}
              </p>
            </div>
          </div>

          <JeuMinuteur
            v-if="presentation?.epreuve"
            :key="presentation.rang"
            :expire-a="presentation.expire_a ?? presentation.maintenant"
            :maintenant="presentation.maintenant"
            :duree-s="partie?.temps_epreuve_s ?? 30"
            :arrete="correction != null"
            @expire="envoyer(null)"
          />

          <!-- Silhouette : l'ombre du pays et quatre propositions. -->
          <div
            v-if="estSilhouette && presentation?.epreuve"
            class="flex flex-col items-center gap-4 rounded-[16px] bg-af-surface p-4 shadow-sm sm:flex-row"
          >
            <img
              v-if="drapeau"
              :key="presentation.epreuve.id"
              :src="drapeau"
              alt="La silhouette du pays à reconnaître"
              width="160"
              height="160"
              class="size-40 shrink-0 select-none motion-safe:animate-[griot-entree_0.35s_ease-out]"
              draggable="false"
            >
            <div class="grid w-full grid-cols-2 gap-2">
              <button
                v-for="p in presentation.epreuve.propositions"
                :key="p.cle"
                type="button"
                class="rounded-[12px] border-2 px-3 py-3 text-left text-[15px] font-bold transition-colors focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-af-chocolat disabled:cursor-default"
                :class="classeProposition(p.cle)"
                :disabled="verrouillee"
                @click="envoyer(p.cle)"
              >
                {{ p.texte }}
              </button>
            </div>
          </div>

          <div class="rounded-[16px] bg-af-surface p-2 shadow-sm [&_svg.africa-map]:max-h-[max(300px,calc(100svh-17rem))]!">
            <CommonCarteAfriqueValeurs
              :comptes="{}"
              :selected-iso="null"
              :cadrer-sur="zone === 'afrique' ? undefined : paysDeZone"
              :couleur="couleurJeu"
              :est-cliquable="(iso: string) => !estSilhouette && !verrouillee && dansLaZone(iso)"
              :classe-pays="classeJeu"
              :libelle-bulle="() => (verrouillee || estSilhouette ? '' : 'Toucher pour poser')"
              bulle-vide=""
              @select="envoyer"
            />
          </div>
        </div>

        <!-- Barre du bas : le chrono de la série et, pour qui ne vise pas la
             carte (clavier, lecteur d'écran, micro-États), la liste. -->
        <div class="fixed inset-x-0 bottom-0 z-20 border-t border-af-bordure bg-af-surface/95 backdrop-blur">
          <div class="mx-auto flex w-full max-w-3xl flex-wrap items-center gap-3 px-4 py-3">
            <span class="inline-flex items-center gap-1.5 text-[14px] font-bold tabular-nums text-af-corps" aria-label="Temps de la série">
              <font-awesome-icon icon="fa-solid fa-stopwatch" class="text-af-atone" /> {{ formaterTemps(chronoMs) }}
            </span>
            <span class="inline-flex items-center gap-1.5 text-[14px] font-bold tabular-nums text-af-vert" aria-label="Pays trouvés">
              <font-awesome-icon icon="fa-solid fa-check" /> {{ bonnes }}
            </span>
            <template v-if="!estSilhouette">
              <label class="ml-auto min-w-0 flex-1 sm:max-w-64">
                <span class="sr-only">Choisir le pays dans la liste</span>
                <select
                  v-model="choixListe"
                  :disabled="verrouillee"
                  class="w-full rounded-full border-2 border-af-bordure bg-af-surface px-3 py-2 text-[14px] text-af-encre focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-af-chocolat disabled:text-af-atone"
                >
                  <option :value="null" disabled>⌨ Liste des pays</option>
                  <option v-for="p in paysListe" :key="p.iso" :value="p.iso">{{ p.nom }}</option>
                </select>
              </label>
              <JeuBoutonJeu icone="fa-solid fa-check" :desactive="verrouillee || !choixListe" @click="envoyer(choixListe)">
                Valider
              </JeuBoutonJeu>
            </template>
          </div>
        </div>

        <JeuAstuceGriot cle="pose-le-pays" texte="Touchez le pays sur la carte : il est posé aussitôt." />

        <AfricansModale v-model="quitterOuvert" titre="Abandonner la série ?" icone="fa-solid fa-flag">
          <p class="text-[15px]/[1.5] text-af-corps">Les pays déjà posés ne comptent pas pour votre record.</p>
          <template #actions>
            <button type="button" class="text-base font-bold text-af-chocolat hover:opacity-70" @click="quitterOuvert = false">Continuer</button>
            <JeuBoutonJeu variante="contour" icone="fa-solid fa-flag" @click="quitterOuvert = false; changerDeZone()">Abandonner</JeuBoutonJeu>
          </template>
        </AfricansModale>
      </template>

      <!-- ═══ Récapitulatif ═══ -->
      <template v-else-if="ecran === 'fin' && partie">
        <JeuLudiqueEcranFin
          :titre="titreFin"
          :score="partie.score_gagne"
          :phrase="partie.pose?.nouveau_record ? 'Votre meilleur résultat sur cette zone !' : 'Chaque pays trouvé reste dans la mémoire.'"
        >
          <dl class="grid grid-cols-3 gap-4 text-center">
            <div>
              <dt class="text-[12px] text-af-atone">Trouvés</dt>
              <dd class="text-[20px] font-bold tabular-nums text-af-encre">{{ partie.bonnes }}/{{ partie.nombre_epreuves }}</dd>
            </div>
            <div>
              <dt class="text-[12px] text-af-atone">Temps de réponse</dt>
              <!-- Le temps du serveur, pauses exclues : c'est celui que le record compare. -->
              <dd class="text-[20px] font-bold tabular-nums text-af-encre">{{ formaterTemps(partie.temps_total_ms) }}</dd>
            </div>
            <div>
              <dt class="text-[12px] text-af-atone">Plus longue série</dt>
              <dd class="text-[20px] font-bold tabular-nums text-af-encre">{{ meilleureSerie }}</dd>
            </div>
          </dl>
          <p v-if="partie.pose?.record && !partie.pose.nouveau_record" class="text-[13px] text-af-atone">
            Record : {{ partie.pose.record.bonnes }}/{{ partie.pose.record.total }}
            en {{ formaterTemps(partie.pose.record.temps_ms) }}
          </p>
          <p v-if="partie.score_gagne === 0" class="text-[13px]/[1.4] text-af-atone">
            Une épreuve ne rapporte du score que la première fois qu'on la joue.
          </p>

          <template #actions>
            <AfricansBouton icone="fa-solid fa-rotate-right" :desactive="envoi" @click="demarrer">Rejouer</AfricansBouton>
            <AfricansBouton variante="secondaire" icone="fa-solid fa-earth-africa" @click="changerDeZone">
              Changer de zone
            </AfricansBouton>
          </template>
        </JeuLudiqueEcranFin>

        <div class="rounded-[14px] border border-af-bordure bg-af-surface p-2">
          <CommonCarteAfriqueValeurs
            :comptes="{}"
            :selected-iso="null"
            :cadrer-sur="zone === 'afrique' ? undefined : paysDeZone"
            :couleur="couleurFin"
            :est-cliquable="() => false"
            :libelle-bulle="bulleFin"
            bulle-vide=""
          />
          <p class="flex flex-wrap gap-4 px-2 pb-1 text-[13px] text-af-corps">
            <span><span class="mr-1 inline-block size-3 rounded-sm bg-[#228B22] align-middle" />Trouvé</span>
            <span><span class="mr-1 inline-block size-3 rounded-sm bg-[#dc2626] align-middle" />Manqué</span>
          </p>
        </div>
      </template>
    </div>
  </NuxtLayout>
</template>
