<script setup lang="ts">
/** Les marchés financiers d'Afrique : un nom, un médaillon, un lien officiel. Aucun conseil. */
import BOURSES from '~/marche/donnees/bourses.json'

definePageMeta({ layout: 'marche' })
const { x, nom, sigle } = useMarche()
/** « UEMOA, 8 pays » dans la langue lue. */
const zone = (z: string) => z.replace(/^(\w+), (\d+) pays$/, (_, u: string, n: string) => `${sigle(u)}, ${x('payer.n_pays', { n }, Number(n))}`)
useHead({ title: () => `${x('bourses.titre')} | AfroZmarket`, meta: [{ name: 'description', content: () => x('bourses.texte') }] })
type Bourse = [sigle: string, quoi: string, pays: string, region: string, lien: string]
const { valeurs, produits } = BOURSES as unknown as { valeurs: Bourse[], produits: Bourse[] }
const GROUPES: Array<[string, Bourse[]]> = [['region', valeurs.slice(0, 2)], ['pays', valeurs.slice(2)], ['produits', produits]]
</script>

<template>
  <div>
    <MarcheAzmBandeau :titre="x('bourses.titre')" :texte="x('bourses.texte')" />
    <div class="w">
      <section v-for="[k, l] in GROUPES" :key="k" class="s"><div class="tt"><h2>{{ x(`bourses.${k}`) }}</h2></div><div class="g g6"><a v-for="b in l" :key="b[0]" class="medaillon" :href="b[4]" target="_blank" rel="noopener"><i :class="{ long: b[0].length > 4 }">{{ b[0] }}<MarcheAzmDrapeau :pays="b[2]" /></i><b>{{ zone(b[3]) || nom(b[2]) }}</b><small lang="fr">{{ b[1] }}</small></a></div></section>
      <p class="nt s2">{{ x('bourses.pied') }}</p>
      <MarcheAzmAutres />
    </div>
  </div>
</template>
