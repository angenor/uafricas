<script setup lang="ts">
/**
 * Le prix d'un kilo, ville par ville. Un prix ne paraît qu'à trois voix ; on ne
 * compare que des villes de même monnaie (aucun taux de change inventé).
 */
import { FICHE } from '~/marche/calculs'

definePageMeta({ layout: 'marche' })
interface Prix { id: string, filiere: string, ville: string, pays: string, montant: number | null, devise: string, date?: string, voix: number, mien?: boolean, dit?: boolean }
const { x, appel, dire, rater, nom, nomFiliere, bi, formaterNombre } = useMarche()
const { redirigerVersConnexion } = useAuth()
const userStore = useUserStore()
const route = useRoute()
const mien = useMonPays()
const R = '/marche-africain'
useHead({ title: () => `${x('jeux.prix')} | AfroZmarket` })
const f = ref(typeof route.query.filiere === 'string' && /^[a-z-]+$/.test(route.query.filiere) ? route.query.filiere : 'banane')
const { data, refresh } = useAsyncData('azm-prix', () => appel<{ releves: Prix[], a_confirmer: Prix[], filieres: string[] }>('GET', `/prix?filiere=${f.value}`), { server: false, watch: [f] })
useRelireConnecte(refresh)
const devises = computed(() => {
  const g: Record<string, Prix[]> = {}
  for (const p of data.value?.releves ?? []) (g[p.devise] ??= []).push(p)
  return Object.entries(g).map(([d, l]) => ({ d, l: [...l].sort((a, b) => Number(a.montant) - Number(b.montant)) }))
})
const qte = ref(10)
/** Une occasion : 1,3 fois plus cher dans un autre pays, à monnaie égale. */
const occasion = computed(() => devises.value.map(({ d, l }) => ({ d, a: l[0]!, b: l.filter(p => p.pays !== l[0]!.pays).at(-1) })).find(o => o.b && Number(o.b.montant) / Number(o.a.montant) >= 1.3))
const s = reactive({ pays: '', ville: '', montant: '', devise: '' })
watchEffect(() => { if (!s.pays && mien.value) s.pays = mien.value })
watch(() => s.pays, p => { s.devise = FICHE[p]?.dev[0]?.[2] ?? '' }, { immediate: true })
const envoi = ref(false)
const agir = async (g: () => Promise<unknown>, mot: string) => {
  if (!userStore.isAuthenticated) return redirigerVersConnexion()
  envoi.value = true
  try { await g(); dire(x(mot)); await refresh() }
  catch (e) { rater(e) }
  finally { envoi.value = false }
}
const ajouter = () => agir(async () => { await appel('POST', '/prix', { filiere: f.value, pays: s.pays, ville: s.ville, montant: Number(String(s.montant).replace(',', '.').replace(/\s/g, '')), devise: s.devise }); s.ville = ''; s.montant = '' }, 'jeux.prix_merci')
onMounted(useMarche().charger)
</script>

<template>
  <div>
    <MarcheAzmBandeau :titre="x('jeux.prix')" :texte="x('jeux.prix_intro')" />
    <div class="w s2"><MarcheAzmRegle cle="prix" />
      <div class="rang s2"><div style="flex: 0 1 320px"><MarcheAzmChoixProduit v-model="f" sans-autre :libelle="x('guichet.produit')" /></div><div class="puces"><button v-for="k in data?.filieres.slice(0, 6)" :key="k" type="button" :aria-pressed="k === f" @click="f = k"><MarcheAzmIcone :filiere="k" />{{ nomFiliere(k) }}</button></div></div>
      <section v-if="occasion" class="c pale g g73 s2"><div><small>{{ x('jeux.occasion') }}</small><h2>{{ x('jeux.fois_plus', { n: formaterNombre(Number(occasion.b!.montant) / Number(occasion.a.montant), { maximumFractionDigits: 1 }), ville: occasion.b!.ville }) }}</h2><div class="noms s2"><span><MarcheAzmDrapeau :pays="occasion.a.pays" grand /><span><small>{{ x('jeux.acheter_a', { ville: occasion.a.ville }) }}</small><b>{{ formaterNombre(Number(occasion.a.montant)) }} {{ occasion.d }}</b></span></span><MarcheAzmIcone nom="arrow-right" /><span><MarcheAzmDrapeau :pays="occasion.b!.pays" grand /><span><small>{{ x('jeux.vendre_a', { ville: occasion.b!.ville }) }}</small><b>{{ formaterNombre(Number(occasion.b!.montant)) }} {{ occasion.d }}</b></span></span></div></div>
        <div><div class="puces"><button v-for="n in [1, 10, 20]" :key="n" type="button" :aria-pressed="qte === n" @click="qte = n">{{ x('jeux.tonnes', { n }, n) }}</button></div><p style="margin-top: .75rem">{{ x('jeux.ecart') }}</p><b class="gros">{{ formaterNombre(Math.round((Number(occasion.b!.montant) - Number(occasion.a.montant)) * qte * 1000)) }} {{ occasion.d }}</b><p class="nt">{{ x('jeux.pas_benefice') }}</p><NuxtLink class="b p" style="margin-top: .75rem" :to="`${R}/route/${occasion.a.pays}-${occasion.b!.pays}?produit=${f}`">{{ x('commun.voir_route') }}</NuxtLink></div></section>
      <div class="g g73 s2"><section class="c"><h2>{{ x('jeux.ville_par_ville') }}</h2>
          <div v-for="g in devises" :key="g.d" class="barres s2"><small>{{ g.d }}</small><p v-for="p in g.l" :key="p.id"><span class="rang serre"><MarcheAzmDrapeau :pays="p.pays" />{{ p.ville }}</span><u><i :style="{ width: `${Number(p.montant) / Number(g.l.at(-1)!.montant) * 100}%` }" /></u><b>{{ formaterNombre(Number(p.montant)) }}</b></p></div>
          <p v-if="data && !devises.length" class="vide s2">{{ x('jeux.aucun_prix') }}</p>
          <template v-if="data?.a_confirmer.length"><h3 class="s2">{{ x('jeux.a_confirmer') }}</h3><ul class="lg"><li v-for="p in data.a_confirmer" :key="p.id"><MarcheAzmDrapeau :pays="p.pays" /><div style="flex: 1"><b>{{ p.ville }}, {{ nom(p.pays) }}</b><small>{{ p.montant === null ? x('jeux.prix_cache') : `${formaterNombre(Number(p.montant))} ${p.devise}` }} · {{ x('etat.voix', { n: p.voix }) }}</small></div><button v-if="p.mien" type="button" class="l" @click="agir(() => appel('DELETE', `/prix/${p.id}`), 'jeux.prix_retire')">{{ x('commun.retirer') }}</button><button v-else-if="!p.dit" type="button" class="b petit" :disabled="envoi" @click="agir(() => appel('POST', `/prix/${p.id}/confirmer`), 'donnee.confirmee')">{{ x('etat.je_confirme') }}</button><MarcheAzmIcone v-else nom="check" /></li></ul></template>
          <p class="nt s2">{{ x('jeux.meme_monnaie') }}</p></section>
        <section class="c"><h2>{{ x('jeux.chez_vous') }}</h2><form class="form" @submit.prevent="ajouter"><MarcheAzmChoixPays v-model="s.pays" :libelle="x('filieres.pays')" /><label class="ch">{{ x('jeux.ville') }}<input v-model="s.ville" maxlength="80" required></label><div class="g g2"><label class="ch">{{ x('jeux.prix_kilo') }}<input v-model="s.montant" inputmode="decimal" required></label><label class="ch">{{ x('jeux.monnaie') }}<select v-model="s.devise" required><option v-for="d in FICHE[s.pays]?.dev ?? []" :key="d[2]" :value="d[2]">{{ bi([d[0], d[1]]) }}</option></select></label></div><div><button class="b p" :disabled="envoi || !s.pays">{{ x('jeux.ajouter_prix') }}</button></div></form><p class="nt s2">{{ x('jeux.trois_membres') }}</p></section></div>
      <MarcheAzmAutres sauf="prix" /></div>
  </div>
</template>
