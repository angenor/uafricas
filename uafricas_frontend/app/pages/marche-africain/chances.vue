<script setup lang="ts">
/** « Que m'apporte chaque pays ? » : lui vendre, lui acheter, y aller, vu de chez soi. */
import { CODES, sensible } from '~/marche/calculs'
import { plat } from '~/marche/comprendre'

definePageMeta({ layout: 'marche' })
const { x, nom, du, nb, nomFiliere } = useMarche()
const mien = useMonPays()
const R = '/marche-africain'
useHead({ title: () => `${x('chances.titre')} | AfroZmarket` })
const m = computed(() => mien.value || 'ci')
const q = ref('')
const sansVisa = ref(false)
</script>

<template>
  <div>
    <MarcheAzmBandeau :titre="x('chances.titre')" :texte="x('chances.vu', { du: du(m) })" />
    <MarcheAzmPret v-slot="{ at }">
      <div class="w s2">
        <div class="c g g3" style="align-items: center"><MarcheAzmMonPays /><label class="phr"><MarcheAzmIcone nom="search" /><input v-model="q" type="search" maxlength="40" :placeholder="x('chances.un_pays')" :aria-label="x('chances.un_pays')"></label><label class="coche"><input v-model="sansVisa" type="checkbox">{{ x('chances.sans_visa') }}</label></div>
        <div class="g g4 s2"><template v-for="c in CODES" :key="c"><article v-if="c !== m && (!q || plat(nom(c)).includes(plat(q))) && (!sansVisa || at.chance(m, c).entree.cas === 'sans' || at.chance(m, c).entree.cas === 'cedeao')" class="c"><h3 class="rang serre"><MarcheAzmDrapeau :pays="c" grand /><NuxtLink :to="`${R}/zlecaf/${c}`">{{ nom(c) }}</NuxtLink></h3>
          <ul v-for="h in [at.chance(m, c)]" :key="c" class="lg" style="margin-top: .75rem">
            <li><NuxtLink class="tout" :to="h.vendre && !sensible(m, c) ? `${R}/route/${m}-${c}?produit=${h.vendre}` : `${R}/zlecaf/${c}?onglet=achats`"><MarcheAzmIcone nom="trending-up" /><span><small>{{ x('accueil.vendez', {}, nb(c)) }}</small><b>{{ h.vendre ? nomFiliere(h.vendre) : x('accueil.decouvrir') }}</b></span></NuxtLink></li>
            <li><NuxtLink class="tout" :to="h.acheter && !sensible(m, c) ? `${R}/route/${c}-${m}?produit=${h.acheter}&sens=acheter` : `${R}/zlecaf/${c}`"><MarcheAzmIcone nom="package" /><span><small>{{ x('accueil.achetez', {}, nb(c)) }}</small><b>{{ h.acheter ? nomFiliere(h.acheter) : x('accueil.decouvrir') }}</b></span></NuxtLink></li>
            <li><NuxtLink class="tout" :to="`${R}/zlecaf/${c}?onglet=regles`"><MarcheAzmIcone nom="door-enter" /><span><small>{{ x('accueil.allez') }}</small><b>{{ x(`visa.${h.entree.cas}`) }}</b></span></NuxtLink></li>
          </ul></article></template></div>
        <MarcheAzmSource>{{ x('commun.source_baci', { periode: at.periode }) }} {{ x('chances.source_visas') }} <a class="l" href="https://www.visaopenness.org/" target="_blank" rel="noopener">visaopenness.org</a></MarcheAzmSource>
      </div>
    </MarcheAzmPret>
  </div>
</template>
