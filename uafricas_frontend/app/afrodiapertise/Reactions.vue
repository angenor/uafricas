<template>
<div class="reactions" role="group" aria-label="Votre avis">
  <button type="button" :aria-pressed="mien === 'aime'" @click="$emit('reagir', 'aime')"><Icone nom="pouce"></Icone>J’aime<span v-if="nombre">{{ nombre }}</span></button>
  <button type="button" class="contre" :aria-pressed="mien === 'non'" aria-label="Je n’aime pas" title="Je n’aime pas" @click="$emit('reagir', 'non')"><Icone nom="pouce"></Icone></button>
  <button type="button" @click="$emit('partager')"><Icone nom="partager"></Icone>Partager</button>
</div>
</template>

<script>
import Icone from './Icone.vue';

export default {
  components: { Icone },
  props: { fiche: { type: Object, required: true }, mien: { type: String, default: '' }, nombre: { type: Number, default: 0 } },
  emits: ['reagir', 'partager'],
};
</script>
