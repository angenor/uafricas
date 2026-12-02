<template>
  <!-- Carte « Vrai ou fake ? » (feature 016, US4) : une affirmation tirée des
       vérifications publiées. La correction n'arrive qu'après la réponse. -->
  <article :id="`carte-jeu-${carte.id}`" class="scroll-mt-24 overflow-hidden rounded-[10px] border border-af-bordure bg-af-surface">
    <header class="flex items-center gap-3 p-4 pb-2">
      <span class="grid size-11 shrink-0 place-items-center rounded-full bg-af-vert/10 text-af-vert">
        <font-awesome-icon icon="fa-solid fa-scale-balanced" />
      </span>
      <div>
        <p class="text-[12px]/[1.4] font-bold uppercase tracking-wide text-af-vert">Vrai ou fake ?</p>
        <p class="text-[12px]/[1.4] text-af-atone">Une idée reçue vérifiée par FactCheck</p>
      </div>
    </header>

    <p class="px-4 py-3 text-[18px]/[1.4] font-bold text-af-encre">« {{ carte.enonce }} »</p>

    <div class="grid grid-cols-2 gap-2 px-4">
      <button
        v-for="(libelle, i) in carte.propositions"
        :key="libelle"
        type="button"
        class="rounded-[10px] border-2 px-3 py-3 text-[15px]/[1.3] font-bold transition focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-af-chocolat disabled:cursor-default"
        :class="classeBouton(i + 1)"
        :disabled="envoi || !!correction"
        @click="repondre(i + 1)"
      >
        <font-awesome-icon
          v-if="correction && correction.bonne_reponse === i + 1"
          icon="fa-solid fa-check"
          class="mr-1.5"
        />
        {{ libelle === 'Faux' ? 'Fake' : libelle }}
      </button>
    </div>

    <div v-if="correction" class="m-4 mb-0 rounded-[10px] px-3 py-3" :class="correction.issue === 'bonne' ? 'bg-af-vert/[0.08]' : 'bg-af-live/[0.06]'">
      <p class="text-[14px]/[1.4] font-bold" :class="correction.issue === 'bonne' ? 'text-af-vert' : 'text-af-live'">
        {{ correction.issue === 'bonne' ? 'Bien vu !' : 'Raté.' }}
        <span class="font-normal text-af-corps">
          {{ correction.part_communaute }} % de la communauté a bien répondu.
        </span>
      </p>
      <p v-if="correction.explication" class="mt-1.5 text-[14px]/[1.5] text-af-corps">{{ correction.explication }}</p>
      <p class="mt-2 flex flex-wrap items-center gap-x-4 gap-y-1 text-[12px]/[1.4]">
        <span v-if="correction.score_gagne > 0" class="font-semibold text-af-chocolat">
          +{{ correction.score_gagne }} au score de jeu
        </span>
        <NuxtLink v-if="correction.lien_source" :to="correction.lien_source" class="font-semibold text-af-chocolat hover:underline">
          Lire la vérification
        </NuxtLink>
        <NuxtLink to="/activites/factcheck" class="font-semibold text-af-chocolat hover:underline">
          Jouer une partie
        </NuxtLink>
      </p>
    </div>

    <p class="px-4 py-3 text-[13px]/[1.4]" :class="erreur ? 'text-af-live' : 'text-af-atone'">
      <template v-if="erreur">{{ erreur }}</template>
      <template v-else-if="!correction && !connecte">Connectez-vous pour répondre.</template>
    </p>
  </article>
</template>

<script setup lang="ts">
import type { CorrectionVraiOuFakeAPI } from '~/composables/useJeuFil'
import { lireErreurJeuFil } from '~/composables/useJeuFil'

const props = defineProps<{
  carte: { id: string, epreuve_id: string, enonce: string, propositions: string[] }
}>()

const userStore = useUserStore()
const route = useRoute()
const { repondreVraiOuFake } = useJeuFil()

const correction = ref<CorrectionVraiOuFakeAPI | null>(null)
const choix = ref<number | null>(null)
const envoi = ref(false)
const erreur = ref('')
const connecte = computed(() => !!userStore.accessToken)

const classeBouton = (rang: number) => {
  if (!correction.value) return 'border-af-bordure bg-af-surface text-af-encre hover:border-af-chocolat'
  if (correction.value.bonne_reponse === rang) return 'border-af-vert bg-af-vert/10 text-af-vert'
  if (choix.value === rang) return 'border-af-live bg-af-live/[0.06] text-af-live'
  return 'border-af-bordure text-af-atone'
}

const repondre = async (rang: number) => {
  if (!connecte.value) {
    await navigateTo({ path: '/login', query: { redirect: `${route.path}#carte-jeu-${props.carte.id}` } })
    return
  }
  envoi.value = true
  erreur.value = ''
  choix.value = rang
  try {
    correction.value = await repondreVraiOuFake(props.carte.epreuve_id, rang)
  }
  catch (e) {
    erreur.value = lireErreurJeuFil(e).message
    choix.value = null
  }
  finally {
    envoi.value = false
  }
}
</script>
