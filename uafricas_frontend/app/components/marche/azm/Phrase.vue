<script setup lang="ts">
/**
 * « Que voulez-vous faire ? » : un besoin écrit (ou dicté) en une phrase, compris
 * sur l'appareil. Court et sans verbe, c'est une recherche de pays ou de produit.
 */
import type { Besoin } from '~/marche/comprendre'

defineProps<{ simple?: boolean }>()
const emit = defineEmits<{ compris: [besoin: Besoin] }>()
const { x, dire } = useMarche()
const { locale } = useI18n({ useScope: 'global' })
const { texte, besoin, suggestions, compris, envoyer: mener, charger } = usePhraseMarche()
const id = useId()
watch(besoin, b => emit('compris', b))
const envoyer = async () => { const rate = await mener(); if (rate) dire(rate, true) }

/* ---- la voix : seulement si le navigateur sait écouter, et sur demande ---- */
type Ecoute = { lang: string, interimResults: boolean, onresult: (e: { results: ArrayLike<ArrayLike<{ transcript: string }>> }) => void, onerror: (e: { error: string }) => void, onend: () => void, start: () => void }
const moteur = ref<(new () => Ecoute) | null>(null)
const ecoute = ref(false)
onMounted(() => {
  const w = window as unknown as { SpeechRecognition?: new () => Ecoute, webkitSpeechRecognition?: new () => Ecoute }
  moteur.value = markRaw(w.SpeechRecognition ?? w.webkitSpeechRecognition ?? class {} as never)
  if (!w.SpeechRecognition && !w.webkitSpeechRecognition) moteur.value = null
})
const parler = () => {
  if (!moteur.value || ecoute.value) return
  const r = new moteur.value()
  r.lang = locale.value === 'en' ? 'en-US' : 'fr-FR'
  r.interimResults = true
  ecoute.value = true
  r.onresult = (e) => { texte.value = Array.from(e.results).map(y => y[0]!.transcript).join(' ') }
  r.onerror = (e) => { dire(x(e.error === 'not-allowed' ? 'phrase.micro_refuse' : 'phrase.micro_rien'), true) }
  r.onend = () => { ecoute.value = false }
  r.start()
}
</script>

<template>
  <form @submit.prevent="envoyer">
    <label :for="id" :class="simple ? 'sr-only' : 'h-phrase'">{{ x('phrase.question') }}</label>
    <div class="phr">
      <MarcheAzmIcone nom="writing" />
      <input :id="id" v-model="texte" maxlength="200" autocomplete="off" enterkeyhint="go" :placeholder="ecoute ? x('phrase.ecoute') : x('phrase.exemple')" @focus="charger">
      <button v-if="moteur" type="button" class="mic" :class="{ on: ecoute }" :aria-label="x('phrase.micro')" @click="parler"><MarcheAzmIcone nom="microphone" /></button>
      <button class="ok" :aria-label="x('phrase.chercher')"><MarcheAzmIcone nom="arrow-right" /></button>
    </div>
    <ul v-if="suggestions.length" class="sug"><li v-for="s in suggestions" :key="s.vers"><NuxtLink :to="s.vers"><MarcheAzmDrapeau v-if="s.pays" :pays="s.pays" /><MarcheAzmIcone v-else :filiere="s.filiere" />{{ s.n }}</NuxtLink></li></ul>
    <p v-if="compris.length" class="rang compris" role="status"><small>{{ x('phrase.compris') }}</small><span v-for="c in compris" :key="c" class="jeton n1">{{ c }}</span></p>
  </form>
</template>
