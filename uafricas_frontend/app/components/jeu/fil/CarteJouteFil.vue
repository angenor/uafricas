<template>
  <!-- La manche ouverte d'une Bataille des alliances, dans le fil (feature 017,
       US7). On vote pour la meilleure réplique, ou on va répondre au défi. -->
  <article :id="`carte-jeu-${carte.id}`" class="scroll-mt-24 overflow-hidden rounded-[10px] border border-af-bordure bg-af-surface">
    <header class="flex items-start gap-3 p-4 pb-3">
      <span class="grid size-11 shrink-0 place-items-center rounded-full bg-af-chocolat/10 text-af-chocolat">
        <font-awesome-icon icon="fa-solid fa-feather" />
      </span>
      <div class="min-w-0 flex-1">
        <p class="text-[12px]/[1.4] font-bold uppercase tracking-wide">
          <span class="text-af-chocolat">{{ carte.joute.peuples[0] }}</span>
          <span class="text-af-atone"> contre </span>
          <span class="text-af-vert">{{ carte.joute.peuples[1] }}</span>
        </p>
        <p class="text-[12px]/[1.4] text-af-atone">
          Bataille des alliances · manche {{ carte.manche.numero }} · {{ carte.score.a }} – {{ carte.score.b }} · encore {{ tempsRestant(carte.manche.echeance_at) }}
        </p>
      </div>
    </header>

    <p class="mx-4 rounded-lg bg-af-fond px-3 py-2 text-[15px]/[1.5] font-semibold text-af-encre">{{ carte.manche.defi }}</p>

    <div v-if="repliques.length" class="flex flex-col gap-2 p-4 pb-2">
      <JeuRepliqueJoute
        v-for="r in repliques"
        :key="r.id"
        :replique="r"
        :peuple="carte.joute.peuples[r.camp === 'a' ? 0 : 1]"
        :votable="!monVote && r.auteur_id !== userStore.user?.id"
        :choisie="monVote === r.id"
        :signalable="false"
        :envoi="envoi"
        @voter="voterPour"
      />
    </div>
    <p v-else class="px-4 pt-3 text-[13px]/[1.4] text-af-atone">Aucune réplique publiée pour l'instant : soyez le premier !</p>

    <p class="flex flex-wrap items-center justify-between gap-2 px-4 py-3 text-[13px]/[1.4]">
      <span :class="erreur ? 'text-af-live' : 'text-af-atone'">{{ erreur || (monVote ? 'Vote enregistré.' : 'Votez pour la meilleure réplique.') }}</span>
      <NuxtLink :to="`/activites/joutes/${carte.joute.id}`" class="font-semibold text-af-chocolat hover:underline">
        Répondre au défi
      </NuxtLink>
    </p>
  </article>
</template>

<script setup lang="ts">
import type { Camp, RepliquePubliqueAPI } from '~/composables/useAlliances'
import { messageErreurAlliance } from '~/composables/useAlliances'
import { tempsRestant } from '~/composables/useJeuFil'

const props = defineProps<{
  carte: {
    id: string
    joute: { id: string, titre: string, peuples: [string, string] }
    manche: { numero: number, defi: string, echeance_at: string }
    repliques: RepliquePubliqueAPI[]
    mon_camp: Camp | null
    mon_vote: string | null
    score: { a: number, b: number }
  }
}>()

const userStore = useUserStore()
const route = useRoute()
const { voter } = useAlliances()

const repliques = ref<RepliquePubliqueAPI[]>([...props.carte.repliques])
const monVote = ref<string | null>(props.carte.mon_vote)
const envoi = ref(false)
const erreur = ref('')

const voterPour = async (id: string) => {
  if (!userStore.accessToken) {
    await navigateTo({ path: '/login', query: { redirect: `${route.path}#carte-jeu-${props.carte.id}` } })
    return
  }
  envoi.value = true
  erreur.value = ''
  try {
    const maj = await voter(props.carte.joute.id, props.carte.manche.numero, id)
    const manche = maj?.manches.find(m => m.numero === props.carte.manche.numero)
    if (manche) {
      monVote.value = manche.mon_vote
      repliques.value = manche.repliques.slice(0, 4)
    }
  }
  catch (e) {
    erreur.value = messageErreurAlliance(e)
  }
  finally {
    envoi.value = false
  }
}
</script>
