<script setup lang="ts">
import { morceauxMessage } from '~/utils/morceauxMessage'

// Le texte d'un message, avec ses adresses cliquables (voir morceauxMessage).
const props = defineProps<{ texte: string }>()
const morceaux = computed(() => morceauxMessage(props.texte ?? ''))
</script>

<template>
  <span dir="auto"><template v-for="(m, i) in morceaux" :key="i"><NuxtLink
    v-if="m.genre === 'interne'"
    :to="m.vers"
    class="underline underline-offset-2 break-all"
  >{{ m.texte }}</NuxtLink><a
    v-else-if="m.genre === 'externe'"
    :href="m.vers"
    target="_blank"
    rel="noopener noreferrer nofollow ugc"
    class="underline underline-offset-2 break-all"
  >{{ m.texte }}</a><template v-else>{{ m.texte }}</template></template></span>
</template>
