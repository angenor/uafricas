<script setup lang="ts">
/** « C'est quoi, la ZLECAf ? » : l'accord en mots simples, ses huit protocoles, ce qu'il n'est pas. */
import { CODES } from '~/marche/calculs'
import { PROTOCOLES, SOURCES, statut } from '~/marche/ratifications'

definePageMeta({ layout: 'marche' })
const { x, nom, le, nb, formaterDateCourte } = useMarche()
const route = useRoute()
const mien = useMonPays()
const R = '/marche-africain'
/* Ancienne adresse de la carte des filières. */
if (route.query.filiere) await navigateTo(`${R}/filieres/${encodeURIComponent(String(route.query.filiere))}`, { redirectCode: 301 })
useHead({ title: () => `${x('zlecaf.quoi')} | AfroZmarket`, meta: [{ name: 'description', content: () => x('zlecaf.quoi_t') }] })
</script>

<template>
  <div>
    <MarcheAzmBandeau :titre="x('zlecaf.quoi')" :texte="x('zlecaf.nom_long')" />
    <MarcheAzmPret v-slot="{ rat }">
      <div class="w s2">
        <section class="c pale zl2" style="grid-template-columns: none"><div class="rang" style="justify-content: space-between; gap: 2rem"><div style="flex: 1 1 24rem"><p class="gros">{{ x('zlecaf.idee') }}</p><p style="margin-top: .75rem">{{ x('zlecaf.idee_t') }}</p></div><MarcheAzmTampon :haut="x('zlecaf.afrique')" bas="ZLECAf" :centre="x('zlecaf.n_pays', { n: CODES.filter(c => statut(rat, c) !== 'non').length + 1 })" :sous="x('zlecaf.ont_signe')" :dit="x('zlecaf.signataires', { n: CODES.filter(c => statut(rat, c) !== 'non').length + 1 })" /></div><p class="nt">{{ x('zlecaf.rasd_signe') }}</p></section>
        <section class="s"><div class="tt"><h2>{{ x('zlecaf.change') }}</h2></div><div class="g g3"><div v-for="[i, k] in [['building-store', 'vendez'], ['package', 'achetez'], ['users', 'travail']]" :key="k" class="c form" style="gap: .4rem"><MarcheAzmIcone class="gd" :nom="i!" /><h3>{{ x(`zlecaf.${k}`) }}</h3><p>{{ x(`zlecaf.${k}_t`) }}</p></div></div></section>
        <section id="protocoles" class="s"><div class="tt"><h2>{{ x('zlecaf.protocoles') }}</h2><p>{{ x('zlecaf.protocoles_t') }}</p></div>
          <template v-for="[k, l] in ([['vigueur', PROTOCOLES.slice(0, 3)], ['adoptes', PROTOCOLES.slice(3)]] as const)" :key="k"><h3 class="rang serre s2" style="margin-bottom: .75rem"><span class="jeton" :class="k === 'vigueur' ? 'n2' : 'n1'"><MarcheAzmIcone :nom="k === 'vigueur' ? 'check' : 'clock'" /></span>{{ x(`zlecaf.${k}`) }}</h3>
            <div class="g g3"><article v-for="p in l" :key="p.cle" class="c form" style="gap: .4rem"><MarcheAzmIcone class="gd" :nom="p.icone" /><h3>{{ x(`protocoles.${p.cle}`) }}</h3><p>{{ x(`protocoles.${p.cle}_t`) }}</p><p class="rang" style="margin-top: auto; justify-content: space-between"><small v-if="p.annee">{{ x('zlecaf.adopte_en', { annee: p.annee }) }}</small><a class="l" :href="p.lien" target="_blank" rel="noopener">{{ x('zlecaf.texte') }}</a></p></article>
              <article v-if="k === 'adoptes'" class="c pale form" style="gap: .4rem"><b class="gros" style="font-size: 2.6rem">22</b><h3>{{ x('zlecaf.doivent') }}</h3><p>{{ x('zlecaf.doivent_t') }}</p><a class="l" :href="SOURCES.protocoles" target="_blank" rel="noopener">{{ x('commun.source') }}</a></article></div></template>
          <p class="nt s2 rang"><MarcheAzmIcone nom="refresh" />{{ x('pays.releve_du', { date: formaterDateCourte(rat.releve_le) }) }} {{ rat.dernier ? x('pays.dernier_pas', { pays: le(rat.dernier.pays), date: formaterDateCourte(rat.dernier.le) }, nb(rat.dernier.pays)) : '' }}</p>
          <ol class="c g g4 s2" style="list-style: none"><li v-for="(k, i) in ['adopte', 'ratifie', 'en_vigueur', 'applique']" :key="k"><span class="rond" style="width: 38px; height: 38px; margin-bottom: .5rem">{{ i + 1 }}</span><h3>{{ x(`zlecaf.${k}`) }}</h3><p>{{ x(`zlecaf.${k}_t`) }}</p></li></ol>
          <div class="bande s2"><span class="rond"><MarcheAzmIcone nom="id-badge-2" /></span><div><h3>{{ x('zlecaf.circuler') }}</h3><p>{{ x('zlecaf.circuler_t', { pays: rat.libre_circulation.map(nom).join(', ') }) }}</p></div><a class="l" :href="SOURCES.personnes" target="_blank" rel="noopener">{{ x('zlecaf.texte') }}</a></div></section>
        <div class="g g73 s"><section class="c"><h2>{{ x('zlecaf.savoir_t') }}</h2><ul class="gar"><li v-for="i in 4" :key="i" :class="{ no: i > 2 }"><MarcheAzmIcone :nom="i > 2 ? 'x' : 'check'" />{{ x(`zlecaf.savoir_${i}`) }}</li></ul></section><section class="c"><h2>{{ x('zlecaf.dates') }}</h2><ul class="lg"><li v-for="a in [2018, 2019, 2021]" :key="a"><b class="gros vert">{{ a }}</b>{{ x(`zlecaf.date_${a}`) }}</li></ul></section></div>
        <div class="rang s" style="justify-content: center"><NuxtLink class="b p" :to="`${R}/guide`">{{ x('zlecaf.lire') }}</NuxtLink><NuxtLink v-if="mien" class="b" :to="`${R}/zlecaf/${mien}?onglet=regles`">{{ x('pays.ou_en_est', { pays: le(mien) }, nb(mien)) }}</NuxtLink></div>
      </div>
    </MarcheAzmPret>
  </div>
</template>
