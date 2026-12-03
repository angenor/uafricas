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

    <!-- Rail : la fiche du pays choisi. La carte garde toute la colonne. -->
    <template #rail>
      <!-- Fiche du pays choisi -->
      <aside
        class="flex flex-col gap-3 rounded-[14px] border border-af-bordure bg-af-surface p-5"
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
            <JeuBoutonJeu
              :icone="selection.etat === 'reussi' ? 'fa-solid fa-rotate-right' : 'fa-solid fa-play'"
              :desactive="lancement"
              @click="jouer"
            >
              {{ lancement ? 'Lancement…' : selection.etat === 'reussi' ? 'Rejouer l\'étape' : 'Jouer l\'étape' }}
            </JeuBoutonJeu>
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
    </template>

    <div class="flex flex-col gap-6 pb-24">
      <JeuEnTeteJeu
        sur-titre="Jeu de carte · aventure"
        titre="Le Tour d'Afrique"
        :accroche="phraseGriot"
        :images="['/medias-jeu/sites/mg-allee-baobabs.jpg', '/medias-jeu/sites/tz-kilimandjaro.jpg']"
        :regles="['Un pays, une étape', 'Jusqu\'à 3 étoiles', 'Ses voisins s\'ouvrent']"
        :stats="plateau ? [
          { valeur: `${plateau.compteurs.reussis}/${plateau.compteurs.total || 55}`, libelle: 'pays visités' },
          { valeur: plateau.compteurs.etoiles, libelle: plateau.compteurs.etoiles > 1 ? 'étoiles' : 'étoile' },
        ] : []"
      >
        <template #action>
          <JeuBoutonJeu v-if="!connecte" icone="fa-solid fa-route" @click="redirigerVersConnexion()">Se connecter pour jouer</JeuBoutonJeu>
          <button
            type="button"
            class="grid size-11 place-items-center rounded-full bg-white/15 text-white ring-1 ring-white/30 transition hover:bg-white/25"
            :aria-label="sonActif ? 'Couper le son' : 'Activer le son'"
            :aria-pressed="!sonActif"
            @click="basculerSon"
          >
            <font-awesome-icon :icon="sonActif ? 'fa-solid fa-volume-high' : 'fa-solid fa-volume-xmark'" />
          </button>
        </template>
        <template #scene>
          <img :src="`/images/jeu/griot/${nouveauxPays.length ? 'bravo' : 'accueil'}.svg`" alt="" class="mx-auto w-40 drop-shadow-[0_10px_0_rgb(0_0_0/0.25)] sm:w-48" aria-hidden="true">
        </template>
      </JeuEnTeteJeu>

      <div v-if="chargement" class="h-96 animate-pulse rounded-[14px] bg-af-bordure" />

      <p
        v-else-if="erreur"
        class="flex items-center gap-2 rounded-[10px] border border-af-live/30 bg-af-live/5 px-4 py-3 text-[14px]/[1.4] text-af-live"
        role="alert"
      >
        <font-awesome-icon icon="fa-solid fa-circle-exclamation" />
        {{ erreur }}
      </p>

      <!-- La carte se voit en entier sans défiler. -->
      <JeuPlateauTour
        v-else
        class="[&_svg.africa-map]:mx-auto [&_svg.africa-map]:max-h-[calc(100svh-9rem)]!"
        :plateau="plateau"
        :selection="selection?.iso.toLowerCase() ?? null"
        :nouveaux-pays="nouveauxPays"
        @choisir="choisir"
      />
    </div>
  </NuxtLayout>
</template>
