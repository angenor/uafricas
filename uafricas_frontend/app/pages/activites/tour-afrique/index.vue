<script setup lang="ts">
/**
 * Le Tour d'Afrique (feature 020, US2 et US3) : le plateau du membre et la
 * fiche du pays choisi. L'étape se joue dans la page de partie commune.
 *
 * `?ouverts=gm,ml` : pays que l'étape précédente vient d'ouvrir — ils pulsent
 * sur la carte et le griot les annonce.
 *
 * Tailwind v4 pur : aucune classe daisyUI (Principe VI).
 */
import { messageErreurJeu } from '~/composables/useJeu'
import type { PaysPlateauAPI, PlateauAPI } from '~/composables/useTourAfrique'
import { NOMS_PAYS_FR } from '~/utils/carteAfrique'

definePageMeta({ layout: false })

useHead({ title: 'Le Tour d\'Afrique | Activités | AfricanS' })

const route = useRoute()
const userStore = useUserStore()
const { redirigerVersConnexion } = useAuth()
const { chargerPlateau, lancerEtape } = useTourAfrique()
const { sonActif, basculerSon } = useSonsJeu()

const plateau = ref<PlateauAPI | null>(null)
const chargement = ref(true)
const erreur = ref('')
const selection = ref<PaysPlateauAPI | null>(null)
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

const choisir = (pays: PaysPlateauAPI) => {
  erreurLancement.value = ''
  selection.value = pays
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

const LIBELLES_ETAT: Record<PaysPlateauAPI['etat'], string> = {
  reussi: 'Étape réussie',
  ouvert: 'À jouer',
  bientot: 'Bientôt',
  voile: 'Voilé',
}

onMounted(charger)
watch(connecte, charger)
</script>

<template>
  <NuxtLayout name="africans">
    <template #fil-ariane>
      <AfricansFilAriane :segments="[{ libelle: 'Activités', vers: '/activites' }, { libelle: 'Le Tour d\'Afrique' }]" />
    </template>

    <div class="flex flex-col gap-5 pb-24">
      <header class="flex flex-col gap-4 rounded-[14px] border border-af-bordure bg-af-surface p-5 sm:p-6">
        <div class="flex flex-wrap items-start justify-between gap-3">
          <div>
            <p class="flex items-center gap-2 text-[12px]/[1.4] font-bold uppercase tracking-wide text-af-chocolat">
              <font-awesome-icon icon="fa-solid fa-route" />
              Activités
            </p>
            <h1 class="mt-1 text-[26px]/[1.2] font-bold text-af-encre">Le Tour d'Afrique</h1>
          </div>
          <button
            type="button"
            class="grid size-10 place-items-center rounded-full border border-af-bordure text-af-corps transition hover:border-af-chocolat hover:text-af-chocolat"
            :aria-label="sonActif ? 'Couper le son' : 'Activer le son'"
            :aria-pressed="!sonActif"
            @click="basculerSon"
          >
            <font-awesome-icon :icon="sonActif ? 'fa-solid fa-volume-high' : 'fa-solid fa-volume-xmark'" />
          </button>
        </div>

        <JeuLudiqueGriot :humeur="nouveauxPays.length ? 'bravo' : 'accueil'" :phrase="phraseGriot" :taille="80" />

        <p v-if="plateau" class="flex flex-wrap items-center gap-x-4 gap-y-1 text-[15px]/[1.4] text-af-corps">
          <span>
            <strong class="text-[20px] text-af-encre tabular-nums">{{ plateau.compteurs.reussis }}</strong>
            pays visité{{ plateau.compteurs.reussis > 1 ? 's' : '' }} sur {{ plateau.compteurs.total || 55 }}
          </span>
          <span aria-hidden="true" class="text-af-bordure">·</span>
          <span class="inline-flex items-center gap-1.5">
            <font-awesome-icon icon="fa-solid fa-star" class="text-amber-400" />
            <strong class="text-[20px] text-af-encre tabular-nums">{{ plateau.compteurs.etoiles }}</strong>
            étoile{{ plateau.compteurs.etoiles > 1 ? 's' : '' }}
          </span>
        </p>
        <div v-else-if="!connecte" class="flex flex-wrap items-center gap-3">
          <AfricansBouton icone="fa-solid fa-route" @click="redirigerVersConnexion()">Se connecter pour jouer</AfricansBouton>
        </div>
      </header>

      <div v-if="chargement" class="h-96 animate-pulse rounded-[14px] bg-af-bordure" />

      <p
        v-else-if="erreur"
        class="flex items-center gap-2 rounded-[10px] border border-af-live/30 bg-af-live/5 px-4 py-3 text-[14px]/[1.4] text-af-live"
        role="alert"
      >
        <font-awesome-icon icon="fa-solid fa-circle-exclamation" />
        {{ erreur }}
      </p>

      <div v-else class="grid gap-5 xl:grid-cols-[minmax(0,1fr)_280px] xl:items-start">
        <JeuPlateauTour
          :plateau="plateau"
          :selection="selection?.iso.toLowerCase() ?? null"
          :nouveaux-pays="nouveauxPays"
          @choisir="choisir"
        />

        <!-- Fiche du pays choisi -->
        <aside
          class="flex flex-col gap-3 rounded-[14px] border border-af-bordure bg-af-surface p-5 xl:sticky xl:top-[calc(var(--spacing-af-barre)+1rem)]"
          aria-live="polite"
        >
          <template v-if="selection">
            <div class="flex items-center gap-3">
              <img
                :src="`https://flagcdn.com/${selection.iso.toLowerCase()}.svg`"
                :alt="`Drapeau : ${selection.nom}`"
                class="h-8 w-12 shrink-0 rounded-sm border border-af-bordure object-cover"
                loading="lazy"
              >
              <div class="min-w-0">
                <h2 class="text-[19px]/[1.25] font-bold text-af-encre">{{ selection.nom }}</h2>
                <AfricansEtiquette :ton="selection.etat === 'reussi' ? 'vert' : 'gris'">
                  {{ LIBELLES_ETAT[selection.etat] }}
                </AfricansEtiquette>
              </div>
            </div>

            <template v-if="selection.etat === 'ouvert' || selection.etat === 'reussi'">
              <JeuLudiqueEtoiles :key="selection.iso" :etoiles="selection.etoiles" />
              <p class="text-[14px]/[1.5] text-af-corps">
                {{ selection.epreuves_disponibles }} épreuve{{ selection.epreuves_disponibles > 1 ? 's' : '' }} disponible{{ selection.epreuves_disponibles > 1 ? 's' : '' }} sur ce pays.
                <template v-if="selection.etat === 'reussi'">Rejouez pour améliorer votre note : la meilleure est gardée.</template>
                <template v-else>Réussissez l'étape pour ouvrir ses voisins.</template>
              </p>
              <AfricansBouton
                :icone="selection.etat === 'reussi' ? 'fa-solid fa-rotate-right' : 'fa-solid fa-play'"
                :desactive="lancement"
                @click="jouer"
              >
                {{ lancement ? 'Lancement…' : selection.etat === 'reussi' ? 'Rejouer l\'étape' : 'Jouer l\'étape' }}
              </AfricansBouton>
            </template>
            <p v-else-if="selection.etat === 'bientot'" class="text-[14px]/[1.5] text-af-corps">
              Ce pays est sur votre route, mais il n'a pas encore assez d'épreuves. Il sera bientôt jouable.
            </p>
            <p v-else class="text-[14px]/[1.5] text-af-corps">
              Pays voilé : réussissez un pays voisin pour l'ouvrir.
            </p>

            <p v-if="erreurLancement" class="text-[13px]/[1.4] text-af-live" role="alert">{{ erreurLancement }}</p>
          </template>

          <template v-else>
            <h2 class="flex items-center gap-2 text-[16px]/[1.4] font-bold text-af-encre">
              <font-awesome-icon icon="fa-solid fa-map" class="text-af-chocolat" />
              Choisissez une étape
            </h2>
            <p class="text-[14px]/[1.5] text-af-corps">
              <template v-if="connecte">
                Touchez un pays en couleur sur la carte, ou choisissez-le dans la liste. Chaque étape est une courte
                série d'épreuves sur ce pays : jusqu'à trois étoiles à gagner.
              </template>
              <template v-else>
                Traversez le continent pays par pays : chaque étape réussie ouvre ses voisins et rapporte jusqu'à
                trois étoiles.
              </template>
            </p>
          </template>
        </aside>
      </div>
    </div>
  </NuxtLayout>
</template>
