<script setup lang="ts">
/** « Gratuit ici » : AfricanS ne reçoit aucun paiement. Les opérateurs implantés, et ceux que l'équipe a validés pays par pays. */

definePageMeta({ layout: 'marche' })
interface Operateur { id: string, nom: string, genre: 'mob' | 'ban' | 'lig', pays: string[], nb_pays: number | null, source: string, valides: Record<string, string> }
const { x, appel, formaterDateCourte, nom } = useMarche()
const mien = useMonPays()
useHead({ title: () => `${x('payer.titre')} | AfroZmarket`, meta: [{ name: 'description', content: () => x('payer.texte') }] })
const pays = ref('')
onMounted(() => { pays.value = mien.value })
const { data } = useAsyncData('azm-operateurs', () => appel<Operateur[]>('GET', '/operateurs'), { server: false })
const liste = computed(() => (data.value ?? []).filter(o => !pays.value || !o.pays.length || o.pays.includes(pays.value)))
const ICONE = { mob: 'device-mobile', ban: 'building-bank', lig: 'world' }
</script>

<template>
  <div>
    <MarcheAzmBandeau :titre="x('payer.titre')" :texte="x('payer.texte')" />
    <div class="w s2">
      <MarcheAzmPrudence />
      <section class="c zero s2"><b class="grand">0</b><div><h2>{{ x('payer.zero') }}</h2><ul class="gar" style="margin-top: .75rem"><li v-for="i in 3" :key="i"><MarcheAzmIcone nom="check" />{{ x(`payer.zero_${i}`) }}</li></ul></div></section>
      <section class="s"><div class="tt"><h2>{{ x('payer.implantes') }}</h2><p>{{ x('payer.implantes_t') }}</p></div><MarcheAzmRegarde v-model="pays" :mot="x('payer.depuis')" />
        <div class="g g2 s2"><article v-for="o in liste" :key="o.id" class="c oper"><span class="rond"><MarcheAzmIcone :nom="ICONE[o.genre]" /></span><div><h3>{{ o.nom }}</h3><small>{{ x(`payer.${o.genre}`) }} · {{ x('payer.n_pays', { n: o.pays.length || o.nb_pays }, o.pays.length || 2) }}</small></div>
          <p v-if="pays && o.valides[pays]"><span class="jeton n2"><MarcheAzmIcone nom="shield-check" />{{ x('payer.valide', { date: formaterDateCourte(o.valides[pays]!) }) }}</span></p><p v-else><span class="jeton n1"><MarcheAzmIcone nom="clock" />{{ x('payer.a_valider') }}</span></p>
          <div class="presence"><span v-for="c in o.pays" :key="c" :title="nom(c)"><MarcheAzmDrapeau :pays="c" /><span class="sr-only">{{ nom(c) }}</span></span><a class="l" :href="o.source" target="_blank" rel="noopener">{{ x('commun.source') }}</a></div></article></div>
        <p v-if="data && !liste.length" class="vide s2">{{ x('payer.aucun') }}</p><p class="nt s2">{{ x('payer.releve') }}</p></section>
      <div class="g g73 s"><section class="c"><h2>{{ x('payer.comment') }}</h2><ol class="lg"><li v-for="(i, n) in ['building-bank', 'eye-check', 'check']" :key="i"><span class="rond"><MarcheAzmIcone :nom="i" /></span><div><b>{{ x(`payer.c${n + 1}`) }}</b><p>{{ x(`payer.c${n + 1}_t`) }}</p></div></li></ol></section>
        <section class="c"><h2>{{ x('payer.moyen') }}</h2><ul class="lg"><li v-for="(i, n) in ['lock', 'device-mobile', 'building-bank', 'shield-check']" :key="i"><MarcheAzmIcone :nom="i" /><div><b>{{ x(`payer.m${n + 1}`) }}</b><small>{{ x(`payer.m${n + 1}_t`) }}</small></div></li></ul></section></div>
      <NuxtLink class="bande s2" to="/marche-africain/prudence"><span class="rond"><MarcheAzmIcone nom="alert-triangle" /></span><div><h3>{{ x('payer.demande') }}</h3><p>{{ x('payer.demande_t') }}</p></div><span class="b">{{ x('commun.arnaques') }}</span></NuxtLink>
    </div>
  </div>
</template>
