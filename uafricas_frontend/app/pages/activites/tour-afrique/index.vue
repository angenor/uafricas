<script setup lang="ts">
/**
 * Le Tour d'Afrique en voyage (feature 025, US1 ; règles de la feature 020).
 *
 * La page est la carte du voyage, en plein écran (gabarit `africans-jeu`) :
 * le pion du griot se déplace de pays en pays ; arrivé, le joueur lance
 * l'étape, qui se joue dans la page de partie commune.
 *
 * `?arrivee=ml` : pays d'où l'on revient (le pion y est posé, R3).
 * `?ouverts=gm,ml` : pays que l'étape précédente vient d'ouvrir — ils pulsent
 * sur la carte et le griot les annonce.
 *
 * Tailwind v4 pur : aucune classe daisyUI (Principe VI).
 */
import { messageErreurJeu } from '~/composables/useJeu'
import type { DecorArriveeAPI, PaysPlateauAPI, PlateauAPI } from '~/composables/useTourAfrique'
import { NOMS_PAYS_FR } from '~/utils/carteAfrique'

definePageMeta({ layout: false })

useHead({ title: 'Le Tour d\'Afrique | Activités | AfricanS' })

const route = useRoute()
const userStore = useUserStore()
const { redirigerVersConnexion } = useAuth()
const { chargerPlateau, lancerEtape, decor: chargerDecor } = useTourAfrique()
const { sonActif, basculerSon } = useSonsJeu()

const plateau = ref<PlateauAPI | null>(null)
const chargement = ref(true)
const erreur = ref('')
const selection = ref<PaysPlateauAPI | null>(null)
/** Phrase ponctuelle du griot (pays voilé, bientôt…), prioritaire sur l'annonce. */
const phraseMoment = ref<string | null>(null)
const listeOuverte = ref(false)
const carte = ref<{ toucher: (iso: string) => void } | null>(null)
const pionInitial = computed(() => {
  const iso = String(route.query.arrivee ?? '').toLowerCase()
  return /^[a-z]{2}$/.test(iso) ? iso : null
})
/** Pays où l'on peut aller ou revenir, pour la liste alternative (FR-009). */
const jouables = computed(() =>
  (plateau.value?.pays ?? [])
    .filter(p => p.etat === 'ouvert' || p.etat === 'reussi')
    .sort((a, b) => a.nom.localeCompare(b.nom, 'fr')),
)
const lancement = ref(false)
const erreurLancement = ref('')

const connecte = computed(() => !!userStore.accessToken)

// Un visiteur n'a pas de plateau : rien ne s'est ouvert pour lui.
const nouveauxPays = computed(() => {
  if (!connecte.value) return []
  return String(route.query.ouverts ?? '')
    .split(',')
    .map(s => s.trim().toLowerCase())
    .filter(s => /^[a-z]{2}$/.test(s))
})

const nomPays = (iso: string) =>
  plateau.value?.pays.find(p => p.iso.toLowerCase() === iso)?.nom ?? NOMS_PAYS_FR[iso] ?? iso.toUpperCase()

const phraseGriot = computed(() => {
  if (phraseMoment.value) return phraseMoment.value
  if (selection.value) return `Vous voici : ${selection.value.nom} !`
  if (nouveauxPays.value.length) {
    const noms = nouveauxPays.value.map(nomPays)
    return `Nouveau${noms.length > 1 ? 'x' : ''} pays ouvert${noms.length > 1 ? 's' : ''} : ${noms.join(', ')}. La route continue !`
  }
  if (!connecte.value) return 'Chaque pays réussi ouvre ses voisins. Connectez-vous pour prendre la route.'
  if (plateau.value && plateau.value.compteurs.reussis === 0)
    return `Votre voyage commence ici : ${nomPays(plateau.value.depart.toLowerCase())}. Chaque pays réussi ouvre ses voisins.`
  return 'Chaque pays réussi ouvre ses voisins. Jusqu\'où irez-vous ?'
})

const charger = async () => {
  chargement.value = true
  erreur.value = ''
  try {
    plateau.value = connecte.value ? await chargerPlateau() : null
  }
  catch (e) {
    erreur.value = messageErreurJeu(e, 'Le plateau n\'a pas pu être chargé.')
  }
  finally {
    chargement.value = false
  }
}

/**
 * L'arrivée en grand (feature 025, US2) : photo, salut, habitants. Si le décor
 * ne charge pas, la fiche du bas d'écran reste : le pays se joue quand même.
 */
const arrivee = ref<DecorArriveeAPI | null>(null)

/** Le pion est arrivé : l'arrivée du pays s'ouvre. */
const arriver = async (pays: PaysPlateauAPI) => {
  erreurLancement.value = ''
  phraseMoment.value = null
  selection.value = pays
  arrivee.value = await chargerDecor(pays.iso).catch(() => null)
}

const inaccessible = (pays: PaysPlateauAPI) => {
  selection.value = null
  phraseMoment.value = pays.etat === 'bientot'
    ? `Bientôt sur la route : ${pays.nom}. Il lui manque encore des épreuves.`
    : `Pays voilé : ${pays.nom}. Visitez d'abord un pays voisin.`
}

/** Un drapeau absent de la médiathèque (Sahara occidental) ne laisse pas d'image cassée. */
const masquerImage = (e: Event) => { (e.target as HTMLImageElement).style.visibility = 'hidden' }

const depuisListe = (iso: string) => {
  listeOuverte.value = false
  selection.value = null
  carte.value?.toucher(iso)
}

const jouer = async () => {
  const pays = selection.value
  if (!pays || lancement.value) return
  if (!connecte.value) {
    redirigerVersConnexion()
    return
  }
  erreurLancement.value = ''
  lancement.value = true
  try {
    const partie = await lancerEtape(pays.pays_id)
    if (partie) await navigateTo(`/activites/partie/${partie.id}`)
  }
  catch (e) {
    erreurLancement.value = messageErreurJeu(e, 'L\'étape n\'a pas pu être lancée.')
    await charger()
  }
  finally {
    lancement.value = false
  }
}


onMounted(charger)
watch(connecte, charger)
</script>

<template>
  <NuxtLayout name="africans-jeu">
    <div class="relative flex min-h-svh flex-col overflow-hidden bg-[#12241a] text-white">
      <!-- Barre du voyage : sortir, passeport, étoiles, liste, son. -->
      <header class="relative z-10 flex items-center gap-2 px-3 py-3 sm:px-5">
        <NuxtLink to="/activites" class="grid size-10 place-items-center rounded-full bg-white/10 text-white/80 hover:bg-white/20" aria-label="Quitter le voyage">
          <font-awesome-icon icon="fa-solid fa-xmark" />
        </NuxtLink>
        <h1 class="mr-auto ml-1 min-w-0 truncate text-[16px] font-extrabold sm:text-[20px]">Le Tour d'Afrique</h1>
        <template v-if="plateau">
          <span class="inline-flex items-center gap-1.5 rounded-full bg-black/35 px-3 py-1.5 text-[13px] font-extrabold" :aria-label="`${plateau.compteurs.reussis} pays tamponnés sur ${plateau.compteurs.total || 55}`">
            <font-awesome-icon icon="fa-solid fa-passport" class="text-af-or" />
            {{ plateau.compteurs.reussis }}/{{ plateau.compteurs.total || 55 }}
          </span>
          <span class="inline-flex items-center gap-1.5 rounded-full bg-black/35 px-3 py-1.5 text-[13px] font-extrabold" :aria-label="`${plateau.compteurs.etoiles} étoiles`">
            <font-awesome-icon icon="fa-solid fa-star" class="text-af-or" />
            {{ plateau.compteurs.etoiles }}
          </span>
          <button
            type="button"
            class="grid size-10 place-items-center rounded-full bg-white/10 hover:bg-white/20"
            aria-label="Liste des pays"
            @click="listeOuverte = true"
          >
            <font-awesome-icon icon="fa-solid fa-list" />
          </button>
        </template>
        <button
          type="button"
          class="grid size-10 place-items-center rounded-full bg-white/10 hover:bg-white/20"
          :aria-label="sonActif ? 'Couper le son' : 'Activer le son'"
          :aria-pressed="!sonActif"
          @click="basculerSon"
        >
          <font-awesome-icon :icon="sonActif ? 'fa-solid fa-volume-high' : 'fa-solid fa-volume-xmark'" />
        </button>
      </header>

      <!-- La carte prend tout l'écran restant. -->
      <main class="relative flex flex-1 items-center justify-center px-2 pb-36 [&_svg.africa-map]:max-h-[calc(100svh-13rem)]!">
        <div v-if="chargement" class="size-72 animate-pulse rounded-full bg-white/5" aria-label="Chargement de la carte" />
        <p v-else-if="erreur" class="rounded-lg bg-af-live/20 px-4 py-3 text-[14px]" role="alert">{{ erreur }}</p>
        <JeuVoyageCarteVoyage
          v-else
          ref="carte"
          class="w-full max-w-3xl"
          :plateau="plateau"
          :pion-initial="pionInitial"
          :nouveaux-pays="nouveauxPays"
          @arrive="arriver"
          @inaccessible="inaccessible"
          @connexion="redirigerVersConnexion()"
        />
      </main>

      <!-- Bas d'écran : le griot parle ; arrivé dans un pays, la fiche s'ouvre. -->
      <footer class="absolute inset-x-0 bottom-0 z-10 px-3 pb-4 sm:px-5">
        <div class="mx-auto flex max-w-3xl items-end gap-3">
          <img
            :src="`/images/jeu/griot/${nouveauxPays.length || selection?.etat === 'reussi' ? 'bravo' : 'accueil'}.svg`"
            alt=""
            class="w-16 shrink-0 drop- sm:w-20"
            aria-hidden="true"
          >
          <div class="min-w-0 flex-1 rounded-lg bg-white p-3.5 text-af-encre shadow-md sm:p-4" aria-live="polite">
            <p class="text-[15px]/[1.35] font-extrabold sm:text-[16px]">{{ phraseGriot }}</p>

            <div v-if="selection" class="mt-3 flex flex-wrap items-center gap-3">
              <img
                :src="`/medias-jeu/drapeaux/${selection.iso.toLowerCase()}.svg`"
                :alt="`Drapeau : ${selection.nom}`"
                class="h-8 w-12 rounded-sm border border-af-bordure object-cover"
                @error="masquerImage"
              >
              <span class="flex min-w-0 flex-col">
                <span class="text-[13px] font-semibold text-af-corps">
                  {{ selection.epreuves_disponibles }} épreuves · jusqu'à 3 étoiles
                </span>
                <span v-if="selection.etat === 'reussi'" class="text-[13px] font-bold text-af-chocolat">
                  <font-awesome-icon icon="fa-solid fa-star" class="text-af-or" />
                  {{ selection.etoiles }}/3 · rejouez pour faire mieux
                </span>
              </span>
              <JeuBoutonJeu
                class="ml-auto"
                :icone="selection.etat === 'reussi' ? 'fa-solid fa-rotate-right' : 'fa-solid fa-play'"
                :desactive="lancement"
                @click="jouer"
              >
                {{ lancement ? 'Départ…' : selection.etat === 'reussi' ? 'Rejouer' : 'Jouer l\'étape' }}
              </JeuBoutonJeu>
            </div>
            <p v-if="erreurLancement" class="mt-2 text-[13px] text-af-live" role="alert">{{ erreurLancement }}</p>
            <JeuBoutonJeu v-if="!connecte" class="mt-3" icone="fa-solid fa-route" @click="redirigerVersConnexion()">
              Se connecter pour voyager
            </JeuBoutonJeu>
          </div>
        </div>
      </footer>
    </div>

    <JeuVoyageArriveeVoyage
      v-if="arrivee && selection"
      :decor="arrivee"
      :pays="selection"
      :lancement="lancement"
      :erreur="erreurLancement"
      @partir="jouer"
      @retour="arrivee = null"
    />

    <!-- Liste alternative à la carte : clavier, lecteur d'écran, micro-États. -->
    <AfricansModale v-model="listeOuverte" titre="Où aller ?" icone="fa-solid fa-route">
      <ul class="flex max-h-[60svh] flex-col gap-1.5 overflow-y-auto" role="list">
        <li v-for="p in jouables" :key="p.iso">
          <button
            type="button"
            class="flex w-full items-center gap-3 rounded-lg border-2 border-af-bordure px-3 py-2 text-left transition hover:border-af-orange focus-visible:outline-2 focus-visible:outline-af-chocolat"
            @click="depuisListe(p.iso.toLowerCase())"
          >
            <img :src="`/medias-jeu/drapeaux/${p.iso.toLowerCase()}.svg`" alt="" class="h-6 w-9 rounded-sm object-cover" @error="masquerImage">
            <span class="flex-1 text-[15px] font-bold text-af-encre">{{ p.nom }}</span>
            <span v-if="p.etat === 'reussi'" class="text-[13px] text-af-chocolat" :aria-label="`${p.etoiles} étoiles`">{{ '★'.repeat(p.etoiles) }}</span>
            <span v-else class="rounded-full bg-af-orange/20 px-2 py-0.5 text-[12px] font-bold text-af-chocolat">À visiter</span>
          </button>
        </li>
      </ul>
    </AfricansModale>
  </NuxtLayout>
</template>
