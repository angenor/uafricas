<script>
import Icone from './Icone.vue'
import Illus from './Illus.vue'
import { simplifier, commun } from '../outils.js'

export default {
  mixins: [commun],
  components: { Icone, Illus },
  props: { modelValue: String, titre: String, tous: String, options: Array, cherche: Boolean },
  emits: ['update:modelValue'],
  data: () => ({ q: '' }),
  computed: {
    liste() {
      const q = simplifier(this.q)
      return this.options.filter((o) => !q || simplifier(o.nom).includes(q))
    },
  },
}
</script>

<template>
  <div class="choix-puces">
    <div class="cp-tete">
      <b>{{ titre }}</b>
      <label v-if="cherche" class="cp-cherche">
        <Icone nom="chercher"></Icone>
        <input v-model="q" type="search" :placeholder="'Chercher'" :aria-label="'Chercher : ' + titre" />
      </label>
    </div>
    <div class="cp-puces" role="group" :aria-label="titre">
      <button type="button" :aria-pressed="!modelValue" @click="$emit('update:modelValue', '')">{{ tous }}</button>
      <button v-for="o in liste" :key="o.v" type="button" :aria-pressed="modelValue === o.v" @click="$emit('update:modelValue', modelValue === o.v ? '' : o.v)">
        <Illus v-if="o.illus" :nom="o.illus"></Illus>
        {{ o.nom }}
      </button>
    </div>
  </div>
</template>
