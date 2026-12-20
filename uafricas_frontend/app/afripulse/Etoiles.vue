<template>
<span class="etoiles" :role="choix ? 'group' : 'img'" :aria-label="choix ? nom : note + ' sur 5'"><template v-for="n in 5" :key="n"><button v-if="choix" type="button" :class="{ pleine: n <= note }" :aria-label="n + ' sur 5'" :aria-pressed="n === note" @click="$emit('choisir', n)"><Icone nom="etoile"></Icone></button><Icone v-else nom="etoile" :class="{ pleine: n <= Math.round(note) }"></Icone></template></span>
</template>

<script>
import Icone from './Icone.vue';

export default {
  components: { Icone },
  props: { note: { type: Number, default: 0 }, choix: Boolean, nom: { type: String, default: 'Note' } },
  emits: ['choisir'],
};
</script>
