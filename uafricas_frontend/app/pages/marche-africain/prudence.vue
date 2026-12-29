<script setup lang="ts">
/** Reconnaître une arnaque : un entraînement, six signes, les bons réflexes. */
definePageMeta({ layout: 'marche' })
const { x } = useMarche()
useHead({ title: () => `${x('prudence.titre')} | AfroZmarket`, meta: [{ name: 'description', content: () => x('prudence.texte') }] })
const PIEGES = [false, true, true, true, false]
const SIGNES = ['clock', 'coins', 'star', 'message', 'id-badge-2', 'user']
const k = ref(0)
const r = ref<boolean | null>(null)
const suivant = () => { k.value = (k.value + 1) % PIEGES.length; r.value = null }
</script>

<template>
  <div>
    <MarcheAzmBandeau :titre="x('prudence.titre')" :texte="x('prudence.texte')" />
    <div class="w s2">
      <section class="c g g73"><div><small>{{ x('prudence.entrainez', { n: k + 1, total: PIEGES.length }) }}</small><h2>{{ x('prudence.question') }}</h2><blockquote class="bulle" style="margin: 1rem 0 0; font-size: 1.15rem">{{ x(`prudence.m${k + 1}`) }}</blockquote></div>
        <div class="form" style="align-content: center"><template v-if="r === null"><button type="button" class="b" @click="r = false"><MarcheAzmIcone nom="check" />{{ x('prudence.normal') }}</button><button type="button" class="b" @click="r = true"><MarcheAzmIcone nom="alert-triangle" />{{ x('prudence.piege') }}</button></template>
          <template v-else><div role="status"><h3 class="rang serre" :class="{ vert: r === PIEGES[k] }"><MarcheAzmIcone :nom="r === PIEGES[k] ? 'check' : 'x'" />{{ x(r === PIEGES[k] ? 'prudence.bien' : PIEGES[k] ? 'prudence.etait_piege' : 'prudence.etait_normal') }}</h3><p style="margin-top: .4rem">{{ x(`prudence.m${k + 1}_t`) }}</p></div><button type="button" class="b p" @click="suivant">{{ x('prudence.suivant') }}</button></template></div></section>
      <section class="s"><div class="tt"><h2>{{ x('prudence.signes') }}</h2></div><div class="g g3"><div v-for="(i, n) in SIGNES" :key="i" class="c form" style="gap: .4rem"><MarcheAzmIcone class="gd" :nom="i" /><h3>{{ x(`prudence.s${n + 1}`) }}</h3><p>{{ x(`prudence.s${n + 1}_t`) }}</p></div></div></section>
      <div class="g g73 s"><section class="c"><h2>{{ x('prudence.avant') }}</h2><ul class="gar"><li v-for="i in 6" :key="i"><MarcheAzmIcone nom="check" />{{ x(`prudence.r${i}`) }}</li></ul></section>
        <section class="c pale"><MarcheAzmIcone class="gd" nom="alert-triangle" /><h2 style="margin: .4rem 0 .75rem">{{ x('prudence.deja') }}</h2><ol style="list-style: decimal; padding-inline-start: 1.3rem; margin: 0"><li v-for="i in 4" :key="i" style="margin-bottom: .5rem">{{ x(`prudence.d${i}`) }}</li></ol><p class="nt">{{ x('prudence.signaler') }}</p></section></div>
      <section class="s c"><h2>{{ x('prudence.interdits') }}</h2><ul class="gar"><li v-for="i in 5" :key="i" class="no"><MarcheAzmIcone nom="x" />{{ x(`prudence.i${i}`) }}</li></ul></section>
      <p class="av s2"><MarcheAzmIcone nom="info-circle" />{{ x('prudence.vert') }}</p>
      <MarcheAzmAutres sauf="prudence" />
    </div>
  </div>
</template>
