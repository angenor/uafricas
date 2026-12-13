<script setup lang="ts">
/**
 * Une Journée d'un pays (feature 019, US1) : le jour J, toute bonne réponse sur
 * ce pays rapporte un score multiplié. La page propose de jouer sur le pays
 * dans chaque module qui a assez d'épreuves, et montre le concours éclair.
 */
import type { JourneeDetailAPI } from '~/composables/useJeuEvenements'
import { dateJournee, messageErreurEvenement } from '~/composables/useJeuEvenements'
import { messageErreurJeu } from '~/composables/useJeu'
import { photoSitePays } from '~/utils/photosPays'

definePageMeta({ layout: false })

const route = useRoute()
const userStore = useUserStore()
const { obtenirJournee } = useJeuEvenements()
const { creerPartie } = useJeu()
const { redirigerVersConnexion } = useAuth()

const detail = ref<JourneeDetailAPI | null>(null)
const chargement = ref(true)
const erreur = ref('')
const lancement = ref<string | null>(null)

useHead(() => ({ title: detail.value ? `${detail.value.journee.titre} | Journée d'un pays | AfricanS` : 'Journée d\'un pays | AfricanS' }))

// Aperçu sur les réseaux : chargé au rendu serveur, seul HTML que lisent leurs
// robots (le contenu de la page, lui, se charge dans le navigateur).
const { data: apercu } = await useAsyncData(`apercu-journee-${route.params.id}`, () => obtenirJournee(route.params.id as string))
useApercuSocial(() => apercu.value && {
  titre: `${apercu.value.journee.titre} : Journée d’un pays`,
  description: apercu.value.journee.accroche,
  image: photoSitePays(apercu.value.journee.code_iso2),
})

onMounted(async () => {
  try {
    detail.value = await obtenirJournee(route.params.id as string)
  }
  catch (e) {
    erreur.value = messageErreurEvenement(e)
  }
  finally {
    chargement.value = false
  }
})

const jouer = async (module: string) => {
  if (!userStore.isAuthenticated) return redirigerVersConnexion()
  if (!detail.value) return
  lancement.value = module
  erreur.value = ''
  try {
    const partie = await creerPartie(module, { paysId: detail.value.journee.pays_id })
    if (partie) await navigateTo(`/activites/partie/${partie.id}`)
  }
  catch (e) {
    erreur.value = messageErreurJeu(e, 'La partie n\'a pas pu être lancée.')
  }
  finally {
    lancement.value = null
  }
}
</script>

<template>
  <NuxtLayout name="africans">
    <template #fil-ariane>
      <AfricansFilAriane :segments="[{ libelle: 'Activités', vers: '/activites' }, { libelle: 'Journée d\'un pays' }, { libelle: detail?.journee.pays ?? 'Journée' }]" />
    </template>

    <!-- Rail : la règle de la journée, le concours éclair, la distinction. -->
    <template v-if="detail" #rail>
      <section class="flex flex-col gap-3 rounded-lg border border-af-bordure bg-af-surface p-4" aria-labelledby="titre-regle-journee">
        <h2 id="titre-regle-journee" class="flex items-center gap-2 text-[15px]/[1.4] font-bold text-af-encre">
          <font-awesome-icon icon="fa-solid fa-bolt" class="text-af-or" />
          La règle du jour
        </h2>
        <p class="text-[13px]/[1.5] text-af-corps">
          <template v-if="detail.phase === 'aujourdhui'">Chaque bonne réponse sur le {{ detail.journee.pays }} compte ×{{ detail.journee.multiplicateur }} jusqu'à minuit (heure d'Abidjan), où que vous la jouiez.</template>
          <template v-else-if="detail.phase === 'a_venir'">Entraînez-vous dès maintenant : le multiplicateur s'active le jour J.</template>
          <template v-else>La journée est finie : les épreuves restent jouables, au score habituel.</template>
        </p>
      </section>
      <NuxtLink
        v-if="detail.concours"
        :to="`/activites/concours/${detail.concours.id}`"
        class="flex items-center gap-3 rounded-lg border border-af-bordure bg-af-surface p-4 transition hover:border-af-chocolat"
      >
        <span class="grid size-10 shrink-0 place-items-center rounded-lg bg-af-vert text-white"><font-awesome-icon icon="fa-solid fa-camera" /></span>
        <span class="min-w-0 flex-1">
          <span class="block text-[11px] font-bold tracking-wide text-af-vert uppercase">Concours photo éclair</span>
          <span class="block text-[14px] font-bold text-af-encre">{{ detail.concours.titre }}</span>
        </span>
        <font-awesome-icon icon="fa-solid fa-chevron-right" class="text-af-atone" />
      </NuxtLink>
      <section class="flex items-center gap-3 rounded-lg border border-af-bordure bg-af-surface p-4">
        <span class="grid size-10 shrink-0 place-items-center rounded-full text-[16px]" :class="detail.j_ai_joue ? 'bg-af-vert text-white' : 'bg-af-bordure/60 text-af-atone'"><font-awesome-icon icon="fa-solid fa-compass" /></span>
        <p class="text-[13px]/[1.45] text-af-corps">
          <strong class="text-af-encre">Explorateur du continent</strong> ·
          {{ detail.j_ai_joue ? 'cette journée compte pour votre distinction.' : 'jouez aujourd\'hui pour qu\'elle compte.' }}
        </p>
      </section>
    </template>

    <div class="flex flex-col gap-8 pb-24">
      <div v-if="chargement" class="h-72 animate-pulse rounded-lg bg-af-bordure" />
      <JeuEtatVide v-else-if="!detail" :titre="erreur || 'Cette journée est introuvable.'">
        <JeuBoutonJeu variante="contour" icone="fa-solid fa-gamepad" vers="/activites">Voir les activités</JeuBoutonJeu>
      </JeuEtatVide>
      <template v-else>
        <JeuEnTeteJeu
          :sur-titre="`Journée d'un pays · ${dateJournee(detail.journee.jour)}`"
          :titre="detail.journee.titre"
          :accroche="detail.journee.accroche"
          :images="photoSitePays(detail.journee.code_iso2) ? [photoSitePays(detail.journee.code_iso2)!] : []"
          :regles="['Jouez sur ce pays', `Score ×${detail.journee.multiplicateur}`, 'Jusqu\'à minuit']"
          :stats="[
            { valeur: detail.joueurs, libelle: detail.joueurs > 1 ? 'joueurs ce jour-là' : 'joueur ce jour-là' },
            { valeur: detail.phase === 'aujourdhui' ? 'Aujourd\'hui' : detail.phase === 'a_venir' ? 'À venir' : 'Terminée', libelle: 'journée' },
          ]"
        >
          <template #action>
            <JeuBoutonJeu v-if="detail.modules.length" icone="fa-solid fa-play" :desactive="lancement !== null" @click="jouer(detail.modules[0]!.code)">
              {{ lancement ? 'Préparation…' : detail.phase === 'aujourdhui' ? `Jouer ×${detail.journee.multiplicateur}` : 'S\'entraîner' }}
            </JeuBoutonJeu>
            <CommonBoutonPartager sombre :texte="`${detail.journee.titre} : jouez sur AfricanS`" />
          </template>
          <template #scene>
            <div class="relative mx-auto w-full max-w-xs">
              <img
                v-if="detail.journee.code_iso2"
                :src="`/medias-jeu/drapeaux/${detail.journee.code_iso2.toLowerCase()}.svg`"
                :alt="`Drapeau : ${detail.journee.pays}`"
                class="w-full rotate-[-4deg] rounded-lg border-4 border-white"
              >
              <span
                class="absolute -right-3 -bottom-4 grid size-20 rotate-12 place-items-center rounded-full bg-af-or text-[26px] font-bold text-[#3a2200] ring-2 ring-white"
                aria-hidden="true"
              >×{{ detail.journee.multiplicateur }}</span>
            </div>
          </template>
        </JeuEnTeteJeu>

        <p v-if="erreur" class="text-[14px]/[1.4] text-af-live" role="alert">{{ erreur }}</p>

        <section class="flex flex-col gap-4" aria-labelledby="titre-jouer-pays">
          <h2 id="titre-jouer-pays" class="text-[20px]/[1.3] font-bold text-af-encre">Jouer sur le {{ detail.journee.pays }}</h2>
          <div v-if="detail.modules.length" class="grid gap-4 sm:grid-cols-2">
            <button
              v-for="m in detail.modules"
              :key="m.code"
              type="button"
              class="group relative flex flex-col overflow-hidden rounded-lg border-2 border-af-encre/10 bg-af-surface text-left transition active:translate-y-1 disabled:opacity-60 motion-reduce:transition-none"
              :disabled="lancement !== null"
              @click="jouer(m.code)"
            >
              <span class="h-16 bg-af-chocolat" aria-hidden="true" />
              <span class="absolute top-7 left-5 grid size-14 place-items-center rounded-lg border-4 border-af-surface bg-af-surface text-[22px] text-af-chocolat shadow-md motion-safe:transition motion-safe:group-hover:-rotate-6" aria-hidden="true">
                <font-awesome-icon :icon="`fa-solid fa-${m.icone || 'gamepad'}`" />
              </span>
              <span v-if="detail.phase === 'aujourdhui'" class="absolute top-3 right-3 rounded-full bg-af-or px-2.5 py-0.5 text-[12px] font-bold text-[#3a2200]">×{{ detail.journee.multiplicateur }}</span>
              <span class="flex flex-1 flex-col gap-1 px-5 pt-9 pb-5">
                <span class="text-[18px]/[1.2] font-bold text-af-encre">{{ m.libelle }}</span>
                <span class="text-[13.5px] text-af-corps">{{ m.epreuves }} épreuves sur ce pays</span>
                <span class="mt-2 inline-flex items-center gap-1.5 text-[13px] font-bold text-af-chocolat transition group-hover:translate-x-0.5">
                  {{ lancement === m.code ? 'Préparation…' : 'Jouer' }} <font-awesome-icon icon="fa-solid fa-arrow-right" />
                </span>
              </span>
            </button>
          </div>
          <JeuEtatVide v-else titre="Pas encore assez d'épreuves sur ce pays." texte="Il faut de quoi composer une partie entière. Essayez le Tour d'Afrique en attendant.">
            <JeuBoutonJeu icone="fa-solid fa-route" vers="/activites/tour-afrique">Le Tour d'Afrique</JeuBoutonJeu>
          </JeuEtatVide>
        </section>
      </template>
    </div>
  </NuxtLayout>
</template>
