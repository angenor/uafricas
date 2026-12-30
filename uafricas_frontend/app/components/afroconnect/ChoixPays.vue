<script setup lang="ts">
/** Le pays, dans une liste : le clavier et le lecteur d'écran s'en servent sans carte. */
defineProps<{ libelle: string, vide?: string, aide?: string }>()
const code = defineModel<string>({ required: true })
const { x } = useAfroconnect()
const pays = usePaysAfc()
</script>

<template>
  <label class="ch">{{ libelle }}<small v-if="aide">{{ aide }}</small>
    <select v-model="code"><option value="">{{ vide ?? x('commun.choisir') }}</option><option v-for="p in pays" :key="p.code" :value="p.code">{{ p.nom }}</option></select>
  </label>
</template>
