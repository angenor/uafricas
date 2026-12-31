<script setup lang="ts">
import { CLE_REACTIONS_FIL, RESUME_VIDE, type CibleReaction, type ResumeReactions, type Sobre } from '~/utils/reactionsFil'

/** Les animaux du fil d'actualité, sous une carte : mêmes dessins, même ronde, mêmes règles. */
const props = defineProps<{ cible: CibleReaction, sobre?: Sobre | null, resume?: ResumeReactions }>()
const resume = ref<ResumeReactions>(props.resume ?? { ...RESUME_VIDE })
watch(() => props.resume, (r) => { if (r) resume.value = r })
provide(CLE_REACTIONS_FIL, { cible: props.cible, sobre: props.sobre ?? null, resume })
</script>

<template><div class="reac"><FilReactionsCarte /></div></template>
