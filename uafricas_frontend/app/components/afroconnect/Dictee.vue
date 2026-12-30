<script setup lang="ts">
/**
 * « Parler » : la dictée du navigateur écrit dans le champ. Aucun son ne passe
 * par AfricanS et rien n'est gardé ; le bouton n'existe pas si le navigateur ne
 * sait pas dicter.
 */
const texte = defineModel<string>({ required: true })
const props = withDefaults(defineProps<{ max?: number, joint?: string }>(), { max: 400, joint: ' ' })
const { x, dire } = useAfroconnect()
const { localeIntl } = useFormatLocale()
interface Reco { lang: string, interimResults: boolean, continuous: boolean, start: () => void, stop: () => void, onresult: ((e: { results: ArrayLike<ArrayLike<{ transcript: string }>> }) => void) | null, onerror: (() => void) | null, onend: (() => void) | null }
const possible = ref(false)
const ecoute = ref(false)
let reco: Reco | null = null
const Moteur = () => (window as unknown as Record<string, new () => Reco>).SpeechRecognition ?? (window as unknown as Record<string, new () => Reco>).webkitSpeechRecognition
onMounted(() => { possible.value = !!Moteur() })
const basculer = () => {
  if (reco) return reco.stop()
  const M = Moteur()
  if (!M) return
  const avant = texte.value.trimEnd()
  reco = new M()
  reco.lang = localeIntl.value
  reco.interimResults = true
  reco.continuous = true
  reco.onresult = (e) => { texte.value = [avant, Array.from(e.results, r => r[0]?.transcript ?? '').join(' ').trim()].filter(Boolean).join(props.joint).slice(0, props.max) }
  reco.onerror = () => dire(x('voix.micro_absent'), true)
  reco.onend = () => { reco = null; ecoute.value = false }
  try { reco.start(); ecoute.value = true }
  catch { reco = null }
}
onBeforeUnmount(() => reco?.stop())
</script>

<template>
  <button v-if="possible" type="button" class="b petit dictee" :aria-pressed="ecoute" @click="basculer"><MarcheAzmIcone nom="microphone" />{{ x(ecoute ? 'voix.arreter' : 'voix.parler') }}</button>
</template>
