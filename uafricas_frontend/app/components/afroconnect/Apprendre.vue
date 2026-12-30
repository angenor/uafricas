<script setup lang="ts">
/** Apprendre en jouant : chaque geste s'entraîne trois fois, puis on remet les gestes dans l'ordre. */
const props = defineProps<{ fiche: FicheBaobab }>()
const ouverte = defineModel<boolean>({ required: true })
const { x } = useAfroconnect()
const { jouer } = useSonsJeu()
const { localeIntl } = useFormatLocale()
const etapes = computed(() => props.fiche.contenu.etapes ?? [])
const i = ref(0)
const fois = ref(0)
const phase = ref<'gestes' | 'ordre' | 'fin'>('gestes')
const tas = ref<number[]>([])
const poses = ref<number[]>([])
const rate = ref(false)
const suite = () => {
  fois.value = 0
  if (i.value < etapes.value.length - 1) { i.value++; return }
  if (etapes.value.length < 2) { phase.value = 'fin'; return }
  phase.value = 'ordre'; poses.value = []; tas.value = melanger(etapes.value.map((_, k) => k))
}
const poser = (k: number) => {
  rate.value = k !== poses.value.length
  if (rate.value) { jouer('faux'); return }
  poses.value.push(k)
  jouer('juste')
  if (poses.value.length === etapes.value.length) phase.value = 'fin'
}
const video = computed(() => `https://www.youtube.com/results?search_query=${encodeURIComponent(`${props.fiche.nom} ${localeIntl.value.startsWith('fr') ? 'apprendre' : 'learn'}`)}`)
</script>

<template>
  <AfroconnectFenetre v-model="ouverte" :titre="fiche.nom">
    <div v-if="phase === 'gestes'"><p class="nt">{{ x('apprendre.etape', { i: i + 1, n: etapes.length }) }}</p>
      <button type="button" class="geste" @click="fois = Math.min(3, fois + 1)"><AfroconnectIcone :nom="iconeTheme('pratique', fiche.theme)" :taille="110" /><b>{{ etapes[i] }}</b><span class="points" aria-hidden="true"><i v-for="k in 3" :key="k" :class="{ ok: k <= fois }" /></span></button>
      <p role="status">{{ x(fois > 2 ? 'apprendre.acquis' : 'apprendre.touchez') }}</p>
      <div class="rang s1"><button type="button" class="b p" @click="suite">{{ x(i < etapes.length - 1 ? 'apprendre.suivante' : 'apprendre.defi') }}</button><button v-if="i" type="button" class="b" @click="i--; fois = 0">{{ x('commun.precedent') }}</button></div></div>
    <div v-else-if="phase === 'ordre'"><h3>{{ x('apprendre.a_vous') }}</h3><p>{{ x('apprendre.ordre') }}</p>
      <ol v-if="poses.length" class="indices s1"><li v-for="k in poses" :key="k">{{ etapes[k] }}</li></ol>
      <div class="choix s1"><button v-for="k in tas.filter(k => !poses.includes(k))" :key="k" type="button" @click="poser(k)">{{ etapes[k] }}</button></div><p role="status" class="s1">{{ rate ? x('apprendre.pas_encore') : '' }}</p></div>
    <div v-else><p class="verdict bon" role="status"><MarcheAzmIcone nom="check" />{{ x('apprendre.bravo') }}</p><h3 class="s1">{{ x('apprendre.loin') }}</h3>
      <ul class="lg"><li><MarcheAzmIcone nom="users-group" /><NuxtLink class="l" to="/retrouve-amis/liens">{{ x('apprendre.quelquun') }}</NuxtLink></li><li><MarcheAzmIcone nom="external-link" /><a class="l" :href="video" target="_blank" rel="noopener noreferrer">{{ x('apprendre.video') }}</a></li><li><MarcheAzmIcone nom="book-2" /><NuxtLink class="l" :to="`/retrouve-amis/baobab/${fiche.slug}`" @click="ouverte = false">{{ x('apprendre.fiche') }}</NuxtLink></li></ul></div>
  </AfroconnectFenetre>
</template>
