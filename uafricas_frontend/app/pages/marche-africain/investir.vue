<script setup lang="ts">
/** Investir là où l'échange coince : dix pistes lues dans les échanges. Ni paiement, ni promesse de gain. */
import { estPays } from '~/marche/calculs'
import { APPORTS, FILIERE_PISTE, GROUPES_PISTES, pistes } from '~/marche/pistes'
import type { AnnonceMarche } from '~/composables/useMarche'

definePageMeta({ layout: 'marche' })
const { x, appel, nom, au } = useMarche()
const route = useRoute()
const router = useRouter()
const R = '/marche-africain'
useHead({ title: () => `${x('investir.titre')} | AfroZmarket`, meta: [{ name: 'description', content: () => x('investir.texte') }] })
const pays = computed({ get: () => (estPays(route.query.pays) ? route.query.pays : ''), set: v => router.replace({ query: { ...route.query, pays: v || undefined } }) })
const apport = ref<string>('argent')
const { data: projets } = useAsyncData('azm-projets', () => appel<{ annonces: AnnonceMarche[] }>('GET', `/annonces?genre=investit&par_page=8${pays.value ? `&pays=${pays.value}` : ''}`), { server: false, watch: [pays] })
const publier = (cle?: string) => ({ path: `${R}/publier`, query: { genre: 'investit', de: pays.value || undefined, produit: cle ? FILIERE_PISTE[cle] : undefined, piste: cle, apport: apport.value } })
</script>

<template>
  <div>
    <MarcheAzmBandeau :titre="x('investir.titre')" :texte="x('investir.texte')"><NuxtLink class="b p" :to="publier()"><MarcheAzmIcone nom="plus" />{{ x('pays.presenter') }}</NuxtLink></MarcheAzmBandeau>
    <div class="w s2">
      <MarcheAzmPrudence />
      <section class="s2"><div class="tt cote"><div><h2>{{ x('investir.apporter') }}</h2><p>{{ x('investir.apporter_t') }}</p></div><div style="min-width: 260px"><MarcheAzmChoixPays v-model="pays" :libelle="x('investir.je_pense')" :vide="x('commun.toute_afrique')" /></div></div>
        <div class="g g4" role="group" :aria-label="x('investir.apporter')"><button v-for="[k, i] in APPORTS" :key="k" type="button" class="outil" :aria-pressed="apport === k" @click="apport = k"><MarcheAzmIcone :nom="i" /><b>{{ x(`investir.${k}`) }}</b><small>{{ x(`investir.${k}_t`) }}</small></button></div></section>
      <MarcheAzmPret v-slot="{ at }">
        <section class="s"><div class="tt"><h2>{{ x('investir.dix') }}</h2><p>{{ pays ? x('investir.dix_pays', { au: au(pays), pays: nom(pays) }) : x('investir.dix_t') }}</p></div>
          <template v-for="g in GROUPES_PISTES" :key="g.cle"><div class="rang serre s2" style="margin-bottom: .9rem"><MarcheAzmIcone :nom="g.icone" /><div><h3>{{ x(`investir.${g.cle}`) }}</h3><small>{{ x(`investir.${g.cle}_t`) }}</small></div></div>
            <div class="g" :class="g.pistes.length === 3 ? 'g3' : 'g2'"><article v-for="p in pistes(at).filter(z => g.pistes.includes(z.cle))" :key="p.cle" class="c form" :style="pays && p.rang.slice(0, 15).some(z => z[0] === pays) ? { borderColor: 'var(--azm-terre)' } : undefined">
              <h3 class="rang serre piste"><span class="rond"><MarcheAzmIcone :nom="p.icone" /></span><span>{{ x(`investir.pistes.${p.cle}.titre`) }}</span></h3><p>{{ x(`investir.pistes.${p.cle}.texte`) }}</p><p class="gagne"><MarcheAzmIcone nom="check" /><span>{{ x(`investir.pistes.${p.cle}.gagne`) }}</span></p>
              <p v-if="pays && p.rang.slice(0, 15).some(z => z[0] === pays)"><b>{{ x('investir.besoin', { au: au(pays), pays: nom(pays) }) }}</b></p>
              <div><small>{{ x(`investir.pistes.${p.cle}.ou`) }}</small><div v-if="p.rang.length" class="rang" style="margin-top: .4rem"><NuxtLink v-for="[c] in p.rang.slice(0, 3)" :key="c" class="b petit" :to="`${R}/zlecaf/${c}#investir`"><MarcheAzmDrapeau :pays="c" />{{ nom(c) }}</NuxtLink></div></div>
              <p v-if="p.source" class="nt">{{ x(`investir.pistes.${p.cle}.fait`) }} <a class="l" :href="p.source" target="_blank" rel="noopener">{{ x('commun.source') }}</a></p>
              <dl class="tailles"><div v-for="t in ['petit', 'moyen', 'grand']" :key="t"><dt>{{ x(`investir.${t}`) }}</dt><dd>{{ x(`investir.pistes.${p.cle}.${t}`) }}</dd></div></dl>
              <div class="bas-carte"><NuxtLink class="b" :to="publier(p.cle)">{{ x(`investir.${apport}_b`) }}</NuxtLink></div></article></div></template>
          <MarcheAzmSource /></section>
      </MarcheAzmPret>
      <section class="s"><div class="tt"><h2>{{ x('investir.portes') }}</h2></div><div class="g g3"><div v-for="[i, k] in [['users-plus', 'plusieurs'], ['signature', 'entreprise'], ['building-bank', 'institution']]" :key="k" class="c form" style="gap: .5rem"><span class="rond"><MarcheAzmIcone :nom="i!" /></span><h3>{{ x(`investir.${k}`) }}</h3><p>{{ x(`investir.${k}_t`) }}</p><a v-if="k === 'institution'" class="l" href="https://media.afreximbank.com/afrexim/Afreximbank-Annual-Report-2024-en.pdf" target="_blank" rel="noopener">{{ x('investir.fonds') }}</a></div></div></section>
      <NuxtLink class="bande s2" :to="`${R}/zlecaf#protocoles`"><span class="rond"><MarcheAzmIcone nom="trending-up" /></span><div><h3>{{ x('investir.depuis') }}</h3><p>{{ x('investir.depuis_t') }}</p></div><span class="b">{{ x('investir.voir_protocole') }}</span></NuxtLink>
      <div class="g g73 s"><section class="c"><h2>{{ x('investir.avant') }}</h2><ul class="gar"><li v-for="i in 5" :key="i"><MarcheAzmIcone nom="check" />{{ x(`investir.avant_${i}`) }}</li><li class="no"><MarcheAzmIcone nom="x" />{{ x('investir.avant_non') }}</li></ul></section><section class="c pale form" style="align-content: start"><MarcheAzmIcone class="gd" nom="shield-check" /><h2>{{ x('investir.role') }}</h2><p>{{ x('investir.role_1') }}</p><p>{{ x('investir.role_2') }}</p><NuxtLink class="l" :to="`${R}/payer`">{{ x('payer.lien') }}</NuxtLink></section></div>
      <section class="s"><div class="tt"><h2>{{ x('investir.projets') }}</h2></div><div v-if="projets?.annonces.length" class="g g4"><MarcheAzmAnnonce v-for="a in projets.annonces" :key="a.id" :annonce="a" /></div><div v-else class="vide">{{ x('pays.aucun_projet') }}<br><NuxtLink class="b" :to="publier()">{{ x('pays.presenter') }}</NuxtLink></div></section>
      <NuxtLink class="bande claire s" :to="`${R}/bourses`"><span class="rond"><MarcheAzmIcone nom="chart-candle" /></span><div><h3>{{ x('bourses.titre') }}</h3><p class="nt">{{ x('bourses.texte') }}</p></div><MarcheAzmIcone nom="arrow-right" /></NuxtLink>
    </div>
  </div>
</template>
