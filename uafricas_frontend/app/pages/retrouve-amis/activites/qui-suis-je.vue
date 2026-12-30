<script setup lang="ts">
/** Qui suis-je ? Un accomplissement, trois noms ; un indice de plus à chaque erreur. */
definePageMeta({ layout: 'afroconnect' })
const { x } = useAfroconnect()
const { jouer } = useSonsJeu()
const { status, deGenre, garder } = useBaobabAfc()
const tous = deGenre('personnalite')
const servables = computed(() => tous.value.filter(f => f.contenu.accomplissements?.length))
const slug = ref('')
const noms = ref<FicheBaobab[]>([])
const rates = ref<string[]>([])
const gagne = ref(false)
const moi = computed(() => servables.value.find(f => f.slug === slug.value))
const tirer = () => {
  const reste = servables.value.filter(f => f.slug !== slug.value)
  const p = melanger(reste.some(f => f.garde !== 'reconnu') ? reste.filter(f => f.garde !== 'reconnu') : reste)[0]
  if (!p) return
  slug.value = p.slug; rates.value = []; gagne.value = false
  const autres = melanger(servables.value.filter(f => f.slug !== p.slug)).sort((a, b) => +(b.theme === p.theme) - +(a.theme === p.theme))
  noms.value = melanger([p, ...autres.slice(0, 2)])
}
onMounted(() => { watch(() => servables.value.length, (n) => { if (n >= 3 && !slug.value) tirer() }, { immediate: true }) })
/** Le nom est retiré des indices : une phrase qui le contient donnerait la réponse. */
const indices = computed(() => {
  const f = moi.value
  if (!f) return []
  const mots = f.nom.split(/\s+/).filter(m => m.length > 3)
  const taire = (t: string) => mots.reduce((s, m) => s.replaceAll(m, '…'), t)
  return [...f.contenu.accomplissements!.map(a => [a.quand, taire(a.fait)].filter(Boolean).join(' : ')), f.sous_titre ? taire(f.sous_titre) : '', taire(f.resume)].filter(Boolean)
})
const vus = computed(() => (gagne.value ? indices.value : indices.value.slice(0, rates.value.length + 1)))
const repondre = (f: FicheBaobab) => {
  if (gagne.value || rates.value.includes(f.slug)) return
  if (f.slug !== slug.value) { rates.value.push(f.slug); jouer('faux'); return }
  gagne.value = true; jouer('juste')
  if (moi.value) garder(moi.value, 'reconnu')
}
const pantheon = computed(() => tous.value.filter(f => f.garde === 'reconnu'))
</script>

<template>
  <AfroconnectActivite cle="quisuis" decor="livres">
    <p v-if="['idle', 'pending'].includes(status) && !tous.length" class="nt" role="status">{{ x('commun.chargement') }}</p>
    <div v-else-if="servables.length < 3" class="vide"><h2>{{ x('quisuis.aucun') }}</h2><p>{{ x('quisuis.aucun_t') }}</p><NuxtLink class="b p" to="/retrouve-amis/baobab/proposer?genre=personnalite">{{ x('proposer.personnalite') }}</NuxtLink></div>
    <div v-else class="g g73"><div class="c"><h2>{{ x('quisuis.qui') }}</h2>
      <ol class="indices" aria-live="polite"><li v-for="(t, i) in vus" :key="i">{{ t }}</li></ol>
      <p v-if="rates.length && !gagne" class="verdict"><MarcheAzmIcone nom="x" />{{ x('quisuis.non') }}</p>
      <div v-if="!gagne" class="choix"><button v-for="f in noms" :key="f.slug" type="button" :disabled="rates.includes(f.slug)" @click="repondre(f)">{{ f.nom }}</button></div>
      <div v-else-if="moi" role="status"><p class="verdict bon"><MarcheAzmIcone nom="check" />{{ x(rates.length ? 'quisuis.oui' : 'quisuis.premier') }}</p><h3>{{ moi.nom }}</h3><p>{{ moi.resume }}</p><div class="rang s1"><button type="button" class="b p" @click="tirer">{{ x('commun.suivant') }}</button><NuxtLink class="b" :to="`/retrouve-amis/baobab/${moi.slug}`">{{ x('quisuis.lire') }}</NuxtLink></div></div></div>
      <aside class="c"><h2>{{ x('quisuis.pantheon') }}</h2><ul v-if="pantheon.length" class="lg"><li v-for="f in pantheon" :key="f.slug"><AfroconnectIcone :nom="iconeTheme('personnalite', f.theme)" :taille="34" /><NuxtLink class="l" :to="`/retrouve-amis/baobab/${f.slug}`">{{ f.nom }}</NuxtLink></li></ul><p v-else class="nt">{{ x('quisuis.vide') }}</p></aside></div>
  </AfroconnectActivite>
</template>
