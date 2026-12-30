<script setup lang="ts">
/** Tu te souviens ? Un prénom, un souvenir, et la carte part. Rien n'est gardé ici. */
definePageMeta({ layout: 'afroconnect' })
const { x, dire } = useAfroconnect()
const q = useRoute().query
const prenom = ref('')
const choix = ref(1)
const libre = ref(typeof q.de === 'string' ? q.de.slice(0, 60) : '')
if (libre.value) choix.value = 0
const DECORS = ['conte', 'ecole', 'foot', 'plat', 'bus']
const souvenir = computed(() => (choix.value ? x(`souviens.s${choix.value}`) : libre.value.trim() || '…'))
const phrase = computed(() => (prenom.value.trim() ? x('souviens.phrase_a', { nom: prenom.value.trim(), quoi: souvenir.value }) : x('souviens.phrase', { quoi: souvenir.value })))
const partage = ref(false)
const pret = computed(() => !!choix.value || !!libre.value.trim())
const copier = async () => { try { await navigator.clipboard.writeText(phrase.value); dire(x('souviens.copie')) } catch { dire(x('commun.erreur'), true) } }
</script>

<template>
  <AfroconnectActivite cle="souviens" decor="lettre">
    <div class="g g73"><div class="c form">
      <label class="ch">{{ x('souviens.prenom') }}<input v-model="prenom" maxlength="30" :placeholder="x('souviens.ex_prenom')"></label>
      <fieldset><legend>{{ x('souviens.votre') }}</legend><div class="puces"><button v-for="i in 4" :key="i" type="button" :aria-pressed="choix === i" @click="choix = i">{{ x(`souviens.s${i}`) }}</button><button type="button" :aria-pressed="!choix" @click="choix = 0">{{ x('souviens.autre') }}</button></div></fieldset>
      <label v-if="!choix" class="ch">{{ x('souviens.le_mien') }}<input v-model="libre" maxlength="60" :placeholder="x('souviens.ex')"></label>
      <div class="rang"><button type="button" class="b p" :disabled="!pret" @click="partage = true"><MarcheAzmIcone nom="share" />{{ x('souviens.partager') }}</button><button type="button" class="b" :disabled="!pret" @click="copier">{{ x('souviens.copier') }}</button></div></div>
      <aside class="ecrit"><AfroconnectScene :nom="DECORS[choix]" /><div><p aria-live="polite">{{ phrase }}</p></div></aside></div>
    <AfricansModalePartage :is-open="partage" :titre="x('souviens.partager')" sans-mur url="/retrouve-amis/activites/souviens" :texte-partage="phrase" @close="partage = false">{{ phrase }}</AfricansModalePartage>
  </AfroconnectActivite>
</template>
