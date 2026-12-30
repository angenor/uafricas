<script setup lang="ts">
/** « Écouter » : la voix de l'appareil lit la fiche. Rien n'est envoyé. */
const props = defineProps<{ textes: Array<string | null | undefined> }>()
const { x } = useAfroconnect()
const { localeIntl } = useFormatLocale()
const possible = ref(false)
const lit = ref(false)
onMounted(() => { possible.value = 'speechSynthesis' in window })
const basculer = () => {
  if (lit.value) { speechSynthesis.cancel(); lit.value = false; return }
  const u = new SpeechSynthesisUtterance(props.textes.filter(Boolean).join('. ').replace(/([.?!…])\. /g, '$1 '))
  u.lang = localeIntl.value
  u.rate = 0.95
  u.onend = u.onerror = () => { lit.value = false }
  speechSynthesis.cancel()
  speechSynthesis.speak(u)
  lit.value = true
}
onBeforeUnmount(() => { if (lit.value) speechSynthesis.cancel() })
</script>

<template>
  <button v-if="possible" type="button" class="b petit" :aria-pressed="lit" @click="basculer"><MarcheAzmIcone :nom="lit ? 'volume-off' : 'volume'" />{{ x(lit ? 'voix.arreter' : 'voix.ecouter') }}</button>
</template>
