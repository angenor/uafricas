<script setup lang="ts">
/** Un coup de foudre, et plus jamais revu : trois touches écrivent le moment, sans jamais décrire la personne. */
definePageMeta({ layout: 'afroconnect' })
const { x } = useAfroconnect()
const f = reactive({ o: 'gare' as keyof typeof OCCASIONS_RENCONTRE, e: 1, p: 1 })
const occasions = Object.keys(OCCASIONS_RENCONTRE) as Array<keyof typeof OCCASIONS_RENCONTRE>
const phrase = computed(() => x('rencontres.phrase', { ou: x(`rencontres.o_${f.o}_d`), e: x(`rencontres.e${f.e}`), p: x(`rencontres.p${f.p}`) }))
const maj = (t: string) => t.charAt(0).toUpperCase() + t.slice(1)
const brouillon = useState<BrouillonAvis | null>('afc_brouillon', () => null)
const continuer = () => {
  brouillon.value = { nature: 'rencontre', lien: 'rencontres', decor: OCCASIONS_RENCONTRE[f.o], mots: phrase.value }
  navigateTo('/retrouve-amis/nouveau')
}
useHead({ title: () => `${x('rencontres.titre')} | Afroconnect` })
useApercuSocial(() => ({ titre: x('rencontres.titre'), description: x('rencontres.chapo'), type: 'website' }))
</script>

<template>
  <div>
    <section class="hero nuit recit scene"><div class="w">
      <div><h1>{{ x('rencontres.titre') }}</h1><p class="chapo">{{ x('rencontres.chapo') }}</p>
        <div class="rang s1"><a href="#moment" class="b or">{{ x('rencontres.raconter') }}</a><AfroconnectLireAutres lien="rencontres" /></div></div>
      <img src="/afroconnect/rencontre.svg" :alt="x('rencontres.image')">
    </div></section>
    <section id="moment" class="w s"><div class="tt"><h2>{{ x('rencontres.trois') }}</h2><p>{{ x('rencontres.trois_t') }}</p></div>
      <div class="g g73"><div class="c form pas3">
        <fieldset><legend><i>1</i>{{ x('rencontres.q1') }}</legend><div class="scenes"><button v-for="o in occasions" :key="o" type="button" :aria-pressed="f.o === o" @click="f.o = o"><AfroconnectScene :nom="OCCASIONS_RENCONTRE[o]" /><span><b>{{ x(`rencontres.o_${o}`) }}</b></span></button></div></fieldset>
        <fieldset v-for="q in (['e', 'p'] as const)" :key="q"><legend><i>{{ q === 'e' ? 2 : 3 }}</i>{{ x(q === 'e' ? 'rencontres.q2' : 'rencontres.q3') }}</legend><div class="puces"><button v-for="i in 6" :key="i" type="button" :aria-pressed="f[q] === i" @click="f[q] = i">{{ maj(x(`rencontres.${q}${i}`)) }}</button></div></fieldset>
      </div>
      <aside class="ecrit terre"><AfroconnectScene :nom="OCCASIONS_RENCONTRE[f.o]" /><div><small>{{ x('rencontres.votre') }}</small><p aria-live="polite">{{ phrase }}</p><button type="button" class="b or plein" @click="continuer">{{ x('rencontres.ajouter') }}</button><p class="nt">{{ x('rencontres.modifier') }}</p></div></aside></div>
    </section>
    <section id="mur" class="s bande-mur de-nuit"><div class="w"><div class="tt"><h2>{{ x('rencontres.mur') }}</h2><p>{{ x('rencontres.mur_t') }}</p></div><AfroconnectMur lien="rencontres" /></div></section>
    <section class="w s"><div class="c pale"><h2>{{ x('rencontres.respect') }}</h2><div class="g g3"><div v-for="i in 3" :key="i"><h3>{{ x(`rencontres.r${i}`) }}</h3><p>{{ x(`rencontres.r${i}_t`) }}</p></div></div><p class="s1">{{ x('rencontres.adultes') }}</p></div></section>
  </div>
</template>
