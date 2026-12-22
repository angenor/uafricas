<template>
  <!-- Les douze animaux sous le statut d'un ami : même barre que les cartes du
       fil, fournie avec la cible « africanite ». -->
  <div class="flex flex-wrap items-center gap-x-2">
    <FilReactionsCarte />
  </div>
</template>

<script setup lang="ts">
import { CLE_REACTIONS_FIL, RESUME_VIDE, type ResumeReactions } from '~/utils/reactionsFil'

const props = defineProps<{ id: string, resume: ResumeReactions | undefined }>()
const resume = ref<ResumeReactions>(props.resume ?? RESUME_VIDE)
watch(() => props.resume, (r) => { resume.value = r ?? RESUME_VIDE })
provide(CLE_REACTIONS_FIL, { cible: { type: 'africanite', id: props.id }, sobre: null, resume })
</script>
