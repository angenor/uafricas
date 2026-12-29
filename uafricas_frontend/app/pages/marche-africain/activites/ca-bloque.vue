<script setup lang="ts">
/** « Ça bloque ? » : prépare le texte pour le site officiel des obstacles. Rien n'est gardé ici. */
import { estPays } from '~/marche/calculs'
import { SOURCES } from '~/marche/ratifications'

definePageMeta({ layout: 'marche' })
const { x, dire, nom } = useMarche()
const route = useRoute()
useHead({ title: () => `${x('jeux.bloque')} | AfroZmarket` })
const q = (k: string) => (estPays(route.query[k]) ? route.query[k] as string : '')
const f = reactive({ quoi: 0, de: q('de'), vers: q('vers'), detail: '' })
const texte = computed(() => (f.quoi ? [`${x(`bloque.o${f.quoi}`)}.`, f.de && f.vers ? x('bloque.route', { a: nom(f.de), b: nom(f.vers) }) : f.de ? x('bloque.pays', { a: nom(f.de) }) : '', f.detail.trim()].filter(Boolean).join(' ') : ''))
const copier = async () => {
  try { await navigator.clipboard.writeText(texte.value); dire(x('bloque.copie')) }
  catch { dire(x('bloque.a_la_main'), true) }
}
</script>

<template>
  <div>
    <MarcheAzmBandeau :titre="x('jeux.bloque')" :texte="x('bloque.texte')" />
    <div class="w s2"><div class="g g73">
      <section class="c form"><h2>{{ x('bloque.que') }}</h2><div class="puces" role="group"><button v-for="i in 7" :key="i" type="button" :aria-pressed="f.quoi === i" @click="f.quoi = i">{{ x(`bloque.o${i}`) }}</button></div><div class="g g2"><MarcheAzmChoixPays v-model="f.de" :libelle="x('donnee.de')" :vide="x('donnee.un_pays')" /><MarcheAzmChoixPays v-model="f.vers" :libelle="x('donnee.vers')" :vide="x('donnee.un_pays')" /></div><label class="ch">{{ x('bloque.ou_quand') }} <small>{{ x('commun.facultatif') }}</small><textarea v-model="f.detail" rows="3" maxlength="300" :placeholder="x('bloque.exemple')" /></label></section>
      <section class="c form" style="align-content: start"><h2>{{ x('bloque.signalement') }}</h2><p class="bulle" aria-live="polite">{{ texte || x('bloque.dabord') }}</p><div class="rang"><button type="button" class="b" :disabled="!texte" @click="copier"><MarcheAzmIcone nom="copy" />{{ x('bloque.copier') }}</button><a class="b p" :href="SOURCES.obstacles" target="_blank" rel="noopener"><MarcheAzmIcone nom="external-link" />{{ x('bloque.ouvrir') }}</a></div><p class="nt">{{ x('bloque.pied') }}</p></section></div>
      <MarcheAzmAutres sauf="bloque" /></div>
  </div>
</template>
