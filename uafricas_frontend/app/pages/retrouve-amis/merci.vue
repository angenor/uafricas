<script setup lang="ts">
/** Un merci qui attend : le geste reçu, l'âge, ce que cela a changé ; puis un geste à offrir à son tour. */
definePageMeta({ layout: 'afroconnect' })
const { x, appel, rater, dire, compteRequis } = useAfroconnect()
const store = useUserStore()
const f = reactive({ g: 'repas' as typeof GESTES_MERCI[number], age: 14, c: 1 })
const phrase = computed(() => x('merci.phrase', { age: f.age, geste: x(`merci.g_${f.g}_v`), effet: x(`merci.c${f.c}`) }))
const maj = (t: string) => t.charAt(0).toUpperCase() + t.slice(1)
const brouillon = useState<BrouillonAvis | null>('afc_brouillon', () => null)
const continuer = () => {
  brouillon.value = { nature: 'merci', lien: 'bienfaiteurs', titre: x(`merci.g_${f.g}_n`), mots: phrase.value }
  navigateTo('/retrouve-amis/nouveau')
}
type Geste = keyof typeof PROMESSES_MERCI
const GESTES = Object.keys(PROMESSES_MERCI) as Geste[]
const promis = ref<string[]>([])
onMounted(() => { watch(() => store.isAuthenticated, async (v) => { if (v) promis.value = await appel<string[]>('GET', '/promesses').catch(() => []) }, { immediate: true }) })
const promettre = async (g: Geste) => {
  if (!compteRequis()) return
  const oui = !promis.value.includes(g)
  try { await appel(oui ? 'PUT' : 'DELETE', `/promesses/${g}`); promis.value = oui ? [...promis.value, g] : promis.value.filter(p => p !== g); if (oui) dire(x('merci.continue')) }
  catch (e) { rater(e) }
}
useHead({ title: () => `${x('merci.titre')} | Afroconnect` })
useApercuSocial(() => ({ titre: x('merci.titre'), description: x('merci.chapo'), type: 'website' }))
</script>

<template>
  <div>
    <section class="hero brun recit"><div class="w">
      <div><h1>{{ x('merci.titre') }}</h1><p class="chapo">{{ x('merci.chapo') }}</p>
        <div class="rang s1"><a href="#geste" class="b or">{{ x('merci.ecrire') }}</a><AfroconnectLireAutres lien="bienfaiteurs" /></div></div>
      <img src="/afroconnect/merci.svg" :alt="x('merci.image')">
    </div></section>
    <section id="geste" class="w s"><div class="tt"><h2>{{ x('merci.racontez') }}</h2><p>{{ x('merci.racontez_t') }}</p></div>
      <div class="g g73"><div class="c form pas3">
        <fieldset><legend><i>1</i>{{ x('merci.q1') }}</legend><div class="gestes"><button v-for="g in GESTES_MERCI" :key="g" type="button" :aria-pressed="f.g === g" @click="f.g = g"><AfroconnectIcone :nom="g" :taille="48" /><b>{{ x(`merci.g_${g}`) }}</b></button></div></fieldset>
        <fieldset><legend><i>2</i>{{ x('merci.q2') }}</legend><div class="age"><input v-model.number="f.age" type="range" min="5" max="70" :aria-label="x('merci.age')"><output>{{ x('merci.ans', { n: f.age }) }}</output></div></fieldset>
        <fieldset><legend><i>3</i>{{ x('merci.q3') }}</legend><div class="puces"><button v-for="i in 5" :key="i" type="button" :aria-pressed="f.c === i" @click="f.c = i">{{ maj(x(`merci.c${i}`)) }}</button></div></fieldset>
      </div>
      <aside class="ecrit lettre"><div><small>{{ x('merci.votre') }}</small><p aria-live="polite">{{ phrase }}</p><button type="button" class="b p plein" @click="continuer">{{ x('merci.ajouter') }}</button><p class="nt">{{ x('merci.modifier') }}</p></div></aside></div>
    </section>
    <section id="mur" class="s bande-mur"><div class="w"><div class="tt"><h2>{{ x('merci.mur') }}</h2><p>{{ x('merci.mur_t') }}</p></div><AfroconnectMur lien="bienfaiteurs" /></div></section>
    <section class="w s"><div class="c or"><h2>{{ x('merci.sinon') }}</h2><p>{{ x('merci.sinon_t') }}</p>
      <div class="gestes s1"><button v-for="g in GESTES" :key="g" type="button" :aria-pressed="promis.includes(g)" @click="promettre(g)"><AfroconnectIcone :nom="PROMESSES_MERCI[g]" :taille="48" /><b>{{ x(`merci.r_${g}`) }}</b><small>{{ x(promis.includes(g) ? 'merci.promis' : `merci.r_${g}_t`) }}</small></button></div></div></section>
  </div>
</template>
