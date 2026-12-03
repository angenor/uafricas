<script setup lang="ts">
/**
 * Une Journée d'un pays (feature 019, US1) : le jour J, toute bonne réponse sur
 * ce pays rapporte un score multiplié. La page propose de jouer sur le pays
 * dans chaque module qui a assez d'épreuves, et montre le concours éclair.
 */
import type { JourneeDetailAPI } from '~/composables/useJeuEvenements'
import { dateJournee, messageErreurEvenement } from '~/composables/useJeuEvenements'
import { drapeau } from '~/composables/useDirect'
import { messageErreurJeu } from '~/composables/useJeu'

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

    <div class="flex flex-col gap-5 pb-24">
      <div v-if="chargement" class="h-72 animate-pulse rounded-[10px] bg-af-bordure" />
      <p v-else-if="!detail" class="rounded-[10px] border border-af-bordure bg-af-surface px-5 py-8 text-center text-[15px]/[1.5] text-af-corps">
        {{ erreur || 'Cette journée est introuvable.' }}
      </p>
      <template v-else>
        <header class="relative overflow-hidden rounded-[10px] bg-gradient-to-br from-af-orange to-af-chocolat p-6 text-white sm:p-8">
          <span class="pointer-events-none absolute -right-4 -top-6 text-[140px]/[1] opacity-25" aria-hidden="true">{{ drapeau(detail.journee.code_iso2) }}</span>
          <p class="text-[12px]/[1.4] font-bold uppercase tracking-wide text-white/85">Journée d'un pays · {{ dateJournee(detail.journee.jour) }}</p>
          <h1 class="mt-1 text-[26px]/[1.2] font-bold">{{ detail.journee.titre }}</h1>
          <p class="mt-2 max-w-xl text-[16px]/[1.5] text-white/90">{{ detail.journee.accroche }}</p>
          <p class="mt-4 inline-flex items-center gap-2 rounded-full bg-white/20 px-3 py-1.5 text-[14px]/[1.3] font-semibold">
            <font-awesome-icon icon="fa-solid fa-bolt" />
            <template v-if="detail.phase === 'aujourdhui'">C'est aujourd'hui : score ×{{ detail.journee.multiplicateur }} sur le {{ detail.journee.pays }}</template>
            <template v-else-if="detail.phase === 'a_venir'">Score ×{{ detail.journee.multiplicateur }} le jour J</template>
            <template v-else>Journée terminée</template>
          </p>
        </header>

        <p v-if="erreur" class="text-[14px]/[1.4] text-af-live" role="alert">{{ erreur }}</p>

        <section class="flex flex-col gap-3">
          <h2 class="text-[18px]/[1.4] font-bold text-af-encre">Jouer sur le {{ detail.journee.pays }}</h2>
          <p class="text-[14px]/[1.5] text-af-corps">
            <template v-if="detail.phase === 'aujourdhui'">Chaque bonne réponse sur ce pays compte ×{{ detail.journee.multiplicateur }} jusqu'à minuit (heure d'Abidjan), où que vous la jouiez.</template>
            <template v-else-if="detail.phase === 'a_venir'">Entraînez-vous dès maintenant : le multiplicateur s'active le jour J.</template>
            <template v-else>Les épreuves restent jouables, au score habituel.</template>
            <span v-if="detail.joueurs">{{ ` ${detail.joueurs} joueur${detail.joueurs > 1 ? 's' : ''} ce jour-là.` }}</span>
          </p>
          <div v-if="detail.modules.length" class="grid gap-3 sm:grid-cols-2">
            <div v-for="m in detail.modules" :key="m.code" class="flex items-center gap-4 rounded-[10px] border border-af-bordure bg-af-surface p-4">
              <span class="grid size-11 shrink-0 place-items-center rounded-full bg-af-chocolat/10 text-af-chocolat">
                <font-awesome-icon :icon="`fa-solid fa-${m.icone || 'gamepad'}`" />
              </span>
              <span class="min-w-0 flex-1">
                <span class="block text-[16px]/[1.3] font-bold text-af-encre">{{ m.libelle }}</span>
                <span class="block text-[13px]/[1.4] text-af-atone">{{ m.epreuves }} épreuves sur ce pays</span>
              </span>
              <AfricansBouton :disabled="lancement !== null" @click="jouer(m.code)">
                {{ lancement === m.code ? '…' : 'Jouer' }}
              </AfricansBouton>
            </div>
          </div>
          <p v-else class="rounded-[10px] border border-af-bordure bg-af-surface px-4 py-6 text-center text-[14px]/[1.5] text-af-corps">
            Pas encore assez d'épreuves sur ce pays pour une partie entière.
          </p>
          <p v-if="detail.j_ai_joue" class="text-[13px]/[1.4] font-semibold text-af-vert">
            <font-awesome-icon icon="fa-solid fa-check" /> Cette journée compte pour votre distinction « Explorateur du continent ».
          </p>
        </section>

        <NuxtLink
          v-if="detail.concours"
          :to="`/activites/concours/${detail.concours.id}`"
          class="flex items-center gap-4 rounded-[10px] border border-af-bordure bg-af-surface p-5 transition hover:border-af-chocolat"
        >
          <span class="grid size-11 shrink-0 place-items-center rounded-full bg-af-vert/10 text-af-vert">
            <font-awesome-icon icon="fa-solid fa-camera" />
          </span>
          <span class="min-w-0 flex-1">
            <span class="block text-[12px]/[1.4] font-bold uppercase tracking-wide text-af-vert">Concours photo éclair</span>
            <span class="block text-[16px]/[1.3] font-bold text-af-encre">{{ detail.concours.titre }}</span>
          </span>
          <font-awesome-icon icon="fa-solid fa-chevron-right" class="text-af-atone" />
        </NuxtLink>
      </template>
    </div>
  </NuxtLayout>
</template>
