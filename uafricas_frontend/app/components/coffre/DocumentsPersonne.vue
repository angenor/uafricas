<script setup lang="ts">
/**
 * Dans l'arbre généalogique : les documents du coffre familial rattachés à une
 * personne, limités aux coffres dont le visiteur est membre. Rien ne s'affiche
 * s'il n'y en a aucun (ou pour un visiteur sans compte).
 */
import { useCoffre, tailleLisible, type DocumentCoffre } from '~/composables/useCoffre'
import { useUserStore } from '~/stores/user'

const props = defineProps<{ personneId: string }>()

const userStore = useUserStore()
const { documentsDePersonne } = useCoffre()
const docs = ref<DocumentCoffre[]>([])
const ouvert = ref<DocumentCoffre | null>(null)

const charger = async () => {
  docs.value = []
  if (!userStore.accessToken) return
  docs.value = await documentsDePersonne(props.personneId).catch(() => [])
}
watch(() => props.personneId, charger, { immediate: true })
</script>

<template>
  <section v-if="docs.length" class="mb-4 rounded-lg border border-af-bordure bg-af-surface p-3">
    <h4 class="mb-2 flex items-center gap-2 text-[13px] font-semibold text-af-encre">
      <font-awesome-icon icon="fa-solid fa-vault" class="size-3.5 text-af-chocolat" />
      Documents du coffre familial
    </h4>
    <ul class="flex flex-col gap-1">
      <li v-for="d in docs" :key="d.id">
        <button type="button" class="flex w-full items-center gap-2 rounded px-2 py-1.5 text-left hover:bg-af-fond" @click="ouvert = d">
          <font-awesome-icon :icon="d.type_mime === 'application/pdf' ? 'fa-solid fa-file-pdf' : 'fa-solid fa-image'" class="size-3.5 shrink-0 text-af-chocolat" />
          <span class="min-w-0 flex-1 truncate text-[13px] text-af-encre">{{ d.titre }}</span>
          <span class="shrink-0 text-[12px] text-af-atone tabular-nums">{{ d.annee ?? tailleLisible(d.taille) }}</span>
        </button>
      </li>
    </ul>
    <CoffreVisionneuse :document="ouvert" @fermer="ouvert = null" />
  </section>
</template>
