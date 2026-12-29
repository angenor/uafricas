<script setup lang="ts">
/** Le repère « Vous regardez » : un pays, le sien d'un geste, ou les 54. */
defineProps<{ mot?: string }>()
const pays = defineModel<string>({ required: true })
const { x, nom, le } = useMarche()
const mien = useMonPays()
</script>

<template>
  <div class="bande claire">
    <MarcheAzmDrapeau v-if="pays" :pays="pays" grand /><span v-else class="rond"><MarcheAzmIcone nom="world" /></span>
    <div><small>{{ mot ?? x('commun.vous_regardez') }}</small><br><b class="gros" style="font-size: 1.25rem">{{ pays ? nom(pays) : x('commun.les_54') }}</b></div>
    <button v-if="pays" type="button" class="b petit" @click="pays = ''"><MarcheAzmIcone nom="world" />{{ x('commun.voir_54') }}</button>
    <button v-else-if="mien" type="button" class="b petit" @click="pays = mien"><MarcheAzmDrapeau :pays="mien" />{{ x('commun.voir_pays', { pays: le(mien) }) }}</button>
    <div style="flex: 0 1 260px"><MarcheAzmChoixPays v-model="pays" :libelle="x('commun.changer_pays')" :vide="x('commun.les_54')" /></div>
  </div>
</template>
