<script setup lang="ts">
/** Un membre du marché : photo ou initiales cerclées selon son niveau, nom, et le mot du niveau. */
import type { MembreMarche } from '~/composables/useMarche'

const props = defineProps<{ membre: MembreMarche, sous?: string | null }>()
const { media } = useMarche()
const initiales = computed(() => props.membre.nom.split(/\s+/).map(m => m[0]).join('').slice(0, 2).toUpperCase())
</script>

<template>
  <span class="membre"><i class="rd not-italic" :class="`n${membre.niveau}`"><img v-if="membre.photo" :src="media(membre.photo)" alt=""><template v-else>{{ initiales }}</template></i><span><b>{{ membre.nom }}</b><small v-if="sous" style="display: block">{{ sous }}</small><MarcheAzmNiveau :niveau="membre.niveau" :type="membre.type" /></span></span>
</template>
