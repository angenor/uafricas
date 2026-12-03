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
import { messageErreurJeu, type CorrectionAPI, type PartieAPI, type PresentationAPI } from '~/composables/useJeu'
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

onMounted(charger)
</script>

<template>
  <NuxtLayout name="africans">
    <template #fil-ariane>
      <AfricansFilAriane :segments="[{ libelle: 'Activités', vers: '/activites' }, { libelle: 'Pays mystère' }]" />
    </template>

    <div class="mx-auto flex w-full max-w-4xl flex-col gap-5 pb-24">
      <p
        v-if="erreur"
        class="flex items-center gap-2 rounded-[10px] border border-af-live/30 bg-af-live/5 px-4 py-3 text-[14px]/[1.4] text-af-live"
        role="alert"
      >
        <font-awesome-icon icon="fa-solid fa-circle-exclamation" />
        {{ erreur }}
      </p>

      <!-- ═══ Choix de la zone ═══ -->
      <template v-if="ecran === 'choix'">
        <header class="rounded-[14px] border border-af-bordure bg-af-surface p-5">
          <JeuLudiqueGriot
            humeur="accueil"
            phrase="J'ai un pays en tête. À chaque essai, je vous dis à quelle distance il se trouve, dans quelle direction, et je vous souffle un indice."
          />
        </header>

        <div v-if="chargement" class="h-48 animate-pulse rounded-[14px] bg-af-bordure" />

        <template v-else>
          <section class="flex flex-col gap-3">
            <h1 class="text-[22px]/[1.2] font-bold text-af-encre">Pays mystère</h1>
            <ul class="flex flex-col gap-1 text-[14px]/[1.5] text-af-corps">
              <li>5 pays à deviner, 6 essais et 2 minutes chacun.</li>
              <li>Trouvé au 1er ou 2e essai : 4 points ; au 3e ou 4e : 2 ; au 5e ou 6e : 1.</li>
            </ul>
            <h2 class="text-[15px]/[1.4] font-bold text-af-encre">Choisissez une zone</h2>
            <div class="grid grid-cols-2 gap-2 sm:grid-cols-3">
              <button
                v-for="z in zones"
                :key="z.code"
                type="button"
                class="rounded-[10px] border px-3 py-3 text-left text-[14px]/[1.3] transition-colors focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-af-chocolat disabled:cursor-not-allowed disabled:opacity-50"
                :class="zone === z.code
                  ? 'border-af-chocolat bg-af-chocolat/10 font-bold text-af-encre'
                  : 'border-af-bordure bg-af-surface text-af-corps hover:border-af-chocolat/50'"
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

          <div class="flex justify-end">
            <AfricansBouton
              v-if="connecte"
              icone="fa-solid fa-magnifying-glass-location"
              :desactive="envoi || (zoneChoisie?.disponibles ?? 0) < MINIMUM_SERIE_MYSTERE"
              :tourne="envoi"
              @click="demarrer"
            >
              Commencer
            </AfricansBouton>
            <AfricansBouton v-else variante="secondaire" @click="redirigerVersConnexion">
              Se connecter pour jouer
            </AfricansBouton>
          </div>
        </template>
      </template>

      <!-- ═══ Jeu ═══ -->
      <template v-else-if="ecran === 'jeu' && presentation">
        <div class="flex flex-col gap-3 rounded-[14px] border border-af-bordure bg-af-surface p-3 sm:p-4">
          <div class="flex flex-wrap items-center justify-between gap-x-4 gap-y-1 text-[14px]/[1.3] text-af-corps">
            <span class="font-bold text-af-encre">Pays mystère {{ presentation.rang }} sur {{ presentation.sur }}</span>
            <span class="flex items-center gap-4">
              <span class="tabular-nums" aria-label="Essais restants">
                <font-awesome-icon icon="fa-solid fa-crosshairs" class="text-af-atone" />
                {{ correction ? 0 : essaisRestants }} essai{{ essaisRestants > 1 ? 's' : '' }}
              </span>
              <span class="tabular-nums" aria-label="Pays trouvés">
                <font-awesome-icon icon="fa-solid fa-check" class="text-af-vert" /> {{ trouves }}
              </span>
              <button
                type="button"
                class="text-af-atone hover:text-af-encre focus-visible:outline-2 focus-visible:outline-af-chocolat"
                :aria-label="sonActif ? 'Couper le son' : 'Rétablir le son'"
                :aria-pressed="!sonActif"
                @click="basculerSon"
              >
                <font-awesome-icon :icon="sonActif ? 'fa-solid fa-volume-high' : 'fa-solid fa-volume-xmark'" />
              </button>
            </span>
          </div>
          <JeuMinuteur
            :key="presentation.rang"
            :expire-a="presentation.expire_a ?? presentation.maintenant"
            :maintenant="presentation.maintenant"
            :duree-s="120"
            :arrete="correction != null"
            @expire="expirer"
          />
        </div>

        <div class="flex flex-col gap-4">
          <div class="min-w-0 flex-1 rounded-[14px] border border-af-bordure bg-af-surface p-2">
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
            <p class="flex flex-wrap gap-3 px-2 pb-1 text-[12px] text-af-corps" aria-hidden="true">
              <span><span class="mr-1 inline-block size-3 rounded-sm bg-[#b91c1c] align-middle" />moins de 500 km</span>
              <span><span class="mr-1 inline-block size-3 rounded-sm bg-[#ea580c] align-middle" />500 à 1 000</span>
              <span><span class="mr-1 inline-block size-3 rounded-sm bg-[#f59e0b] align-middle" />1 000 à 2 000</span>
              <span><span class="mr-1 inline-block size-3 rounded-sm bg-[#60a5fa] align-middle" />2 000 à 3 500</span>
              <span><span class="mr-1 inline-block size-3 rounded-sm bg-[#2563eb] align-middle" />au-delà</span>
            </p>
          </div>

          <aside class="flex flex-col gap-4">
            <JeuLudiqueGriot :humeur="humeur" :phrase="phraseGriot" :taille="72" />

            <section v-if="indices.length" class="rounded-[10px] border border-af-bordure bg-af-surface p-3">
              <h2 class="mb-1.5 flex items-center gap-2 text-[14px] font-bold text-af-encre">
                <font-awesome-icon icon="fa-solid fa-lightbulb" class="text-af-chocolat" /> Indices
              </h2>
              <ol class="flex list-decimal flex-col gap-1 pl-5 text-[14px]/[1.45] text-af-corps">
                <li v-for="(i, k) in indices" :key="k">{{ i }}</li>
              </ol>
            </section>

            <section v-if="essais.length" class="rounded-[10px] border border-af-bordure bg-af-surface p-3">
              <h2 class="mb-1.5 text-[14px] font-bold text-af-encre">Vos essais</h2>
              <ul class="flex flex-col gap-1.5 text-[14px]/[1.35]">
                <li v-for="e in essais" :key="e.numero" class="flex items-center justify-between gap-2">
                  <span class="flex items-center gap-2">
                    <span class="inline-block size-3 shrink-0 rounded-sm" :style="{ background: couleurChaleur(e.distance_km) }" />
                    {{ e.nom }}
                  </span>
                  <span class="text-right tabular-nums text-af-corps">
                    {{ e.distance_km.toLocaleString('fr-FR') }} km, {{ e.direction }}
                    <font-awesome-icon
                      v-if="e.plus_chaud != null"
                      :icon="e.plus_chaud ? 'fa-solid fa-temperature-high' : 'fa-solid fa-temperature-low'"
                      :class="e.plus_chaud ? 'text-[#ea580c]' : 'text-[#2563eb]'"
                      :aria-label="e.plus_chaud ? 'plus chaud' : 'plus froid'"
                    />
                  </span>
                </li>
              </ul>
            </section>

            <template v-if="!correction">
              <label class="flex flex-col gap-1.5 text-[14px]/[1.4] font-bold text-af-encre">
                Ou choisissez dans la liste
                <select
                  v-model="choixListe"
                  :disabled="verrouillee"
                  class="w-full rounded-lg border border-af-bordure bg-af-surface px-3 py-2.5 text-[15px] font-normal text-af-encre focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-af-chocolat disabled:text-af-atone"
                >
                  <option :value="null" disabled>Sélectionnez un pays</option>
                  <option v-for="p in paysListe" :key="p.iso" :value="p.iso">{{ p.nom }}</option>
                </select>
              </label>
              <AfricansBouton
                icone="fa-solid fa-check"
                variante="secondaire"
                :desactive="verrouillee || !choixListe"
                @click="proposer(choixListe)"
              >
                Proposer
              </AfricansBouton>
            </template>

            <template v-else>
              <p class="rounded-[10px] border border-af-bordure bg-af-surface p-3 text-[14px]/[1.45] text-af-corps">
                <strong class="text-af-encre">{{ correction.bon_pays?.nom }}</strong>
                <template v-if="correction.score_gagne > 0"> · +{{ correction.score_gagne }} au score de jeu</template>
                <template v-else-if="correction.issue === 'bonne'"> · déjà trouvé une fois : sans score</template>
                <br v-if="correction.explication">{{ correction.explication }}
              </p>
              <AfricansBouton
                :icone="derniere ? 'fa-solid fa-trophy' : 'fa-solid fa-chevron-right'"
                :desactive="envoi"
                @click="avancer"
              >
                {{ derniere ? 'Voir le bilan' : 'Pays suivant' }}
              </AfricansBouton>
            </template>

            <button type="button" class="text-left text-[13px] text-af-atone underline hover:text-af-encre" @click="changerDeZone">
              Abandonner la série
            </button>
          </aside>
        </div>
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
