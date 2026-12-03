<template>
  <!-- Carte « Qui l'emporte ? » du fil (feature 016, US1). Un tap vote ; les
       pourcentages ne se montrent qu'après le vote (FR-025). Un visiteur est
       envoyé à la connexion puis ramené sur cette carte par son ancre. -->
  <article
    :id="`carte-jeu-${carte.id}`"
    class="scroll-mt-24 overflow-hidden bg-af-surface"
    :class="arene ? 'rounded-lg border-2 border-af-encre/10 pt-4' : 'rounded-lg border border-af-bordure'"
  >
    <!-- Dans l'arène (page de la bataille), titre et question sont déjà dans l'en-tête. -->
    <header v-if="!arene" class="flex items-start gap-3 p-4 pb-3">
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

    <p v-if="!arene" class="px-4 pb-3 text-[16px]/[1.4] font-bold text-af-encre">{{ etat.bataille.question }}</p>

    <div class="relative grid grid-cols-2 px-4" :class="arene ? 'gap-3' : 'gap-1.5'">
      <button
        v-for="cote in cotes"
        :key="cote.cle"
        type="button"
        class="group relative overflow-hidden bg-af-bordure text-left focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-af-chocolat disabled:cursor-default"
        :class="[arene ? 'aspect-[4/5] rounded-lg' : 'aspect-[3/4] rounded-lg', etat.mon_vote === cote.photo.photo_id ? 'ring-3 ring-af-orange ring-offset-2 ring-offset-af-surface' : '']"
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
        <span class="absolute inset-x-0 bottom-0 bg-black/70 p-2.5">
          <span class="block font-bold text-white" :class="arene ? 'text-[16px]/[1.3]' : 'text-[13px]/[1.3]'">{{ cote.photo.libelle }}</span>
          <span v-if="cote.photo.serie > 0" class="mt-0.5 flex items-center gap-1 text-[11px]/[1.3] font-semibold text-af-orange">
            <font-awesome-icon icon="fa-solid fa-crown" />
            {{ cote.photo.serie }} victoire{{ cote.photo.serie > 1 ? 's' : '' }} d'affilée
          </span>
        </span>
        <span
          v-if="arene && !etat.mon_vote && !termine && !etat.resultat"
          class="absolute top-2.5 right-2.5 inline-flex items-center gap-1.5 rounded-full bg-white/90 px-3 py-1.5 text-[12.5px] font-extrabold text-af-encre shadow-md transition group-hover:bg-af-orange group-hover:text-white motion-reduce:transition-none"
          aria-hidden="true"
        ><font-awesome-icon icon="fa-solid fa-heart" /> Celle-ci</span>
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
        class="pointer-events-none absolute left-1/2 top-[45%] grid -translate-x-1/2 -translate-y-1/2 place-items-center rounded-full border-af-surface bg-af-chocolat font-bold text-white"
        :class="arene ? 'size-14 border-4 text-[17px] font-extrabold' : 'size-10 border-[3px] text-[13px]'"
      >VS</span>
    </div>

    <div v-if="etat.resultat" class="mx-4 mt-3 flex h-2 overflow-hidden rounded-full bg-af-bordure" aria-hidden="true">
      <span class="bg-af-orange" :style="{ width: `${etat.resultat.tenant.pourcentage}%` }" />
      <span class="bg-af-chocolat" :style="{ width: `${etat.resultat.challenger.pourcentage}%` }" />
    </div>

    <p class="px-4 py-3" :class="[erreur ? 'text-af-live' : arene ? 'text-af-encre' : 'text-af-atone', arene ? 'text-center text-[14.5px]/[1.4] font-bold' : 'text-[13px]/[1.4]']">
      <template v-if="erreur">{{ erreur }}</template>
      <template v-else-if="etat.mon_vote">Vote enregistré. Résultat final à la fin de la manche<template v-if="arene"> ({{ libelleRestant }})</template>.</template>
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

const props = defineProps<{
  carte: { id: string } & CarteBatailleAPI
  /** Scène de la page de la bataille : plus grande, sans titre ni question. */
  arene?: boolean
}>()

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
