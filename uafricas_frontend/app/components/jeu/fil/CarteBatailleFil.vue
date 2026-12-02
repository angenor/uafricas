<template>
  <!-- Carte « Qui l'emporte ? » du fil (feature 016, US1). Un tap vote ; les
       pourcentages ne se montrent qu'après le vote (FR-025). Un visiteur est
       envoyé à la connexion puis ramené sur cette carte par son ancre. -->
  <article :id="`carte-jeu-${carte.id}`" class="scroll-mt-24 overflow-hidden rounded-[10px] border border-af-bordure bg-af-surface">
    <header class="flex items-start gap-3 p-4 pb-3">
      <span class="grid size-11 shrink-0 place-items-center rounded-full bg-af-chocolat/10 text-af-chocolat">
        <font-awesome-icon icon="fa-solid fa-fire" />
      </span>
      <div class="min-w-0 flex-1">
        <p class="text-[12px]/[1.4] font-bold uppercase tracking-wide text-af-chocolat">
          Qui l'emporte ? · {{ etat.bataille.titre }}
        </p>
        <p class="text-[12px]/[1.4] text-af-atone">
          Manche {{ etat.manche.numero }} · {{ libelleRestant }} · {{ voixLibelle }}
        </p>
      </div>
      <NuxtLink
        :to="`/activites/batailles/${etat.bataille.id}`"
        class="shrink-0 text-[12px]/[1.4] font-semibold text-af-chocolat hover:underline"
      >
        Classement
      </NuxtLink>
    </header>

    <p class="px-4 pb-3 text-[16px]/[1.4] font-bold text-af-encre">{{ etat.bataille.question }}</p>

    <div class="relative grid grid-cols-2 gap-1.5 px-4">
      <button
        v-for="cote in cotes"
        :key="cote.cle"
        type="button"
        class="group relative aspect-[3/4] overflow-hidden rounded-lg bg-af-bordure text-left focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-af-chocolat disabled:cursor-default"
        :class="etat.mon_vote === cote.photo.photo_id ? 'ring-3 ring-af-orange ring-offset-2 ring-offset-af-surface' : ''"
        :disabled="envoi || !!etat.mon_vote || termine"
        :aria-label="`Voter pour ${cote.photo.libelle}`"
        @click="voterPour(cote.photo.photo_id)"
      >
        <img
          :src="urlMedia(cote.photo.vignette_url) ?? ''"
          :alt="cote.photo.libelle"
          loading="lazy"
          class="size-full object-cover transition duration-300"
          :class="!etat.mon_vote && !termine ? 'group-hover:scale-[1.03]' : ''"
        >
        <span class="absolute inset-x-0 bottom-0 bg-gradient-to-t from-black/75 to-transparent p-2.5 pt-8">
          <span class="block text-[13px]/[1.3] font-bold text-white">{{ cote.photo.libelle }}</span>
          <span v-if="cote.photo.serie > 0" class="mt-0.5 flex items-center gap-1 text-[11px]/[1.3] font-semibold text-af-orange">
            <font-awesome-icon icon="fa-solid fa-crown" />
            {{ cote.photo.serie }} victoire{{ cote.photo.serie > 1 ? 's' : '' }} d'affilée
          </span>
        </span>
        <span
          v-if="etat.resultat"
          class="absolute inset-0 flex flex-col items-center justify-center gap-0.5 bg-black/45 text-white"
        >
          <span class="text-[32px]/[1] font-bold tabular-nums">{{ cote.resultat?.pourcentage }} %</span>
          <span v-if="cote.resultat?.pays" class="px-2 text-center text-[11px]/[1.3]">
            surtout {{ cote.resultat.pays }}
          </span>
        </span>
      </button>
      <span
        class="pointer-events-none absolute left-1/2 top-[45%] grid size-10 -translate-x-1/2 -translate-y-1/2 place-items-center rounded-full border-[3px] border-af-surface bg-gradient-to-br from-af-orange to-af-chocolat text-[13px] font-bold text-white"
      >VS</span>
    </div>

    <div v-if="etat.resultat" class="mx-4 mt-3 flex h-2 overflow-hidden rounded-full bg-af-bordure" aria-hidden="true">
      <span class="bg-af-orange" :style="{ width: `${etat.resultat.tenant.pourcentage}%` }" />
      <span class="bg-af-chocolat" :style="{ width: `${etat.resultat.challenger.pourcentage}%` }" />
    </div>

    <p class="px-4 py-3 text-[13px]/[1.4]" :class="erreur ? 'text-af-live' : 'text-af-atone'">
      <template v-if="erreur">{{ erreur }}</template>
      <template v-else-if="etat.mon_vote">Vote enregistré. Résultat final à la fin de la manche.</template>
      <template v-else-if="termine">Cette manche est terminée.</template>
      <template v-else-if="!connecte">Connectez-vous pour voter.</template>
      <template v-else>Tapez la photo de votre choix.</template>
    </p>
  </article>
</template>

<script setup lang="ts">
import type { CarteBatailleAPI } from '~/composables/useJeuFil'
import { lireErreurJeuFil, tempsRestant } from '~/composables/useJeuFil'
import { urlMedia } from '~/utils/media'

const props = defineProps<{ carte: { id: string } & CarteBatailleAPI }>()

const userStore = useUserStore()
const route = useRoute()
const { voter } = useJeuFil()

const etat = ref<CarteBatailleAPI>({ ...props.carte })
const envoi = ref(false)
const erreur = ref('')
const termine = ref(false)
const maintenant = ref(Date.now())

const connecte = computed(() => !!userStore.accessToken)

const cotes = computed(() => [
  { cle: 'tenant', photo: etat.value.manche.tenant, resultat: etat.value.resultat?.tenant },
  { cle: 'challenger', photo: etat.value.manche.challenger, resultat: etat.value.resultat?.challenger },
])

const libelleRestant = computed(() => {
  const reste = tempsRestant(etat.value.manche.echeance_at, maintenant.value)
  return reste === 'terminée' ? 'manche terminée' : `encore ${reste}`
})

const voixLibelle = computed(() => {
  const n = etat.value.manche.voix_total
  return `${n.toLocaleString('fr-FR')} vote${n > 1 ? 's' : ''}`
})

let minuterie: ReturnType<typeof setInterval> | undefined
onMounted(() => {
  minuterie = setInterval(() => { maintenant.value = Date.now() }, 30_000)
})
onBeforeUnmount(() => clearInterval(minuterie))

const voterPour = async (photoId: string) => {
  if (!connecte.value) {
    // Retour sur la même carte après connexion, sans vote automatique (R11).
    await navigateTo({ path: '/login', query: { redirect: `${route.path}#carte-jeu-${props.carte.id}` } })
    return
  }
  envoi.value = true
  erreur.value = ''
  try {
    const maj = await voter(etat.value.bataille.id, etat.value.manche.id, photoId)
    if (maj) etat.value = maj
  }
  catch (e) {
    const err = lireErreurJeuFil(e)
    if (err.statut === 409) {
      termine.value = true
      erreur.value = 'Cette manche vient de se terminer.'
    }
    else {
      erreur.value = err.message
    }
  }
  finally {
    envoi.value = false
  }
}
</script>
