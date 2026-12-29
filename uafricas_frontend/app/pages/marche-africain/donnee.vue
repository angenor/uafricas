<script setup lang="ts">
/** Partager une donnée : ce que les statistiques ne voient pas, avec sa source ; relue, puis confirmée. */
import { estPays } from '~/marche/calculs'

definePageMeta({ layout: 'marche' })
const { x, appel, dire, rater } = useMarche()
const { redirigerVersConnexion } = useAuth()
const route = useRoute()
useHead({ title: () => `${x('donnee.partager')} | AfroZmarket` })
const GENRES = [['package', 'quantite'], ['tag', 'prix'], ['truck', 'transport'], ['file-text', 'regle'], ['plus', 'autre'], ['pencil', 'correction']]
const q = (k: string) => (typeof route.query[k] === 'string' ? route.query[k] as string : '')
const f = reactive({ genre: GENRES.some(g => g[1] === q('genre')) ? q('genre') : 'quantite', texte: '', source: '', filiere: q('produit') || q('filiere'), de: estPays(q('de')) ? q('de') : '', vers: estPays(q('vers')) ? q('vers') : '', montrer_nom: true })
const envoi = ref(false)
const merci = ref(false)
const envoyer = async () => {
  if (!useUserStore().isAuthenticated) return redirigerVersConnexion()
  envoi.value = true
  try { await appel('POST', '/donnees', { ...f, filiere: f.filiere || null, de: f.de || null, vers: f.vers || null }); merci.value = true; f.texte = ''; f.source = ''; dire(x('donnee.merci')) }
  catch (e) { rater(e) }
  finally { envoi.value = false }
}
onMounted(useMarche().charger)
</script>

<template>
  <div>
    <MarcheAzmBandeau :titre="x('donnee.partager')" :texte="x('donnee.intro')" />
    <div class="w s2 g g73">
      <form class="c form" @submit.prevent="envoyer">
        <h2>{{ x('donnee.que_savez') }}</h2>
        <div class="puces" role="group"><button v-for="[i, k] in GENRES" :key="k" type="button" :aria-pressed="f.genre === k" @click="f.genre = k!"><MarcheAzmIcone :nom="i!" />{{ x(`donnee.${k}`) }}</button></div>
        <label class="ch">{{ x('donnee.information') }}<textarea v-model="f.texte" rows="3" maxlength="500" required :placeholder="x(`donnee.${f.genre}_ex`)" /></label>
        <MarcheAzmChoixProduit v-model="f.filiere" sans-autre :libelle="x('guichet.produit')" :vide="x('donnee.tous_produits')" />
        <div class="g g2"><MarcheAzmChoixPays v-model="f.de" :libelle="x('donnee.de')" :vide="x('donnee.un_pays')" /><MarcheAzmChoixPays v-model="f.vers" :libelle="x('donnee.vers')" :vide="x('donnee.un_pays')" /></div>
        <label class="ch">{{ x('donnee.dou') }}<input v-model="f.source" maxlength="300" required :placeholder="x('donnee.dou_ex')"></label>
        <label class="coche"><input v-model="f.montrer_nom" type="checkbox">{{ x('donnee.montrer') }}</label>
        <div><button class="b p" :disabled="envoi">{{ x('commun.partager') }}</button></div>
        <p v-if="merci" class="av" role="status"><MarcheAzmIcone nom="check" />{{ x('donnee.merci_t') }}</p>
      </form>
      <section class="c"><h2>{{ x('donnee.devient') }}</h2><ol class="lg"><li v-for="(i, n) in ['eye-check', 'users', 'check']" :key="i"><span class="rond"><MarcheAzmIcone :nom="i" /></span><div><b>{{ x(`donnee.d${n + 1}`) }}</b><p>{{ x(`donnee.d${n + 1}_t`) }}</p></div></li></ol><p class="av s2"><MarcheAzmIcone nom="lock" />{{ x('donnee.secret') }}</p></section>
    </div>
  </div>
</template>
