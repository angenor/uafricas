<script setup lang="ts">
/** Inscrire une organisation : son métier, ce qu'elle fait, où elle travaille. Rien n'est visible avant vérification. */
import { estPays, UNIONS } from '~/marche/calculs'
import { FAMILLES_ACTEUR, ICONE_ACTEUR, familleDe } from '~/marche/metiers'

definePageMeta({ layout: 'marche' })
const R = '/marche-africain'
const { x, appel, atlas, dire, rater, nomFiliere, charger, sigle } = useMarche()
const { redirigerVersConnexion } = useAuth()
const userStore = useUserStore()
const mien = useMonPays()
const route = useRoute()
useHead({ title: () => `${x('annuaire.inscrire')} | AfroZmarket` })
const q = (k: string) => (typeof route.query[k] === 'string' ? route.query[k] as string : '')
const pas = ref(1)
const f = reactive({ type_acteur: q('metier') in ICONE_ACTEUR ? q('metier') : '', metier_libre: '', nom: '', description: '', pays: estPays(q('pays')) ? q('pays') : estPays(q('de')) ? q('de') : '', ville: '', adresse: '', telephone: '', email: '', site_web: '', licence: '', zone: 'pays', union_code: '', modes: [] as string[], filieres: [] as string[], produits_libres: [] as string[], routes: (estPays(q('de')) && estPays(q('vers')) ? [[q('de'), q('vers')]] : []) as Array<[string, string]> })
const un = ref('')
const unLibre = ref('')
const r = reactive({ de: '', vers: '' })
const envoi = ref(false)
const fini = ref(false)
onMounted(async () => { await charger(); f.pays ||= mien.value })
const transit = computed(() => familleDe(f.type_acteur) === 'transit')
watch(un, v => { if (v) { if (!f.filieres.includes(v) && f.filieres.length < 10) f.filieres.push(v); un.value = '' } })
watch(unLibre, v => { if (v) { if (!f.produits_libres.includes(v) && f.produits_libres.length < 5) f.produits_libres.push(v); unLibre.value = '' } })
watch(r, () => { if (r.de && r.vers) { if (r.de !== r.vers && f.routes.length < 10 && !f.routes.some(y => y[0] === r.de && y[1] === r.vers)) f.routes.push([r.de, r.vers]); r.de = ''; r.vers = '' } })
const basculer = (l: string[], v: string) => { const i = l.indexOf(v); if (i < 0) l.push(v); else l.splice(i, 1) }
const suivant = () => {
  if (pas.value === 1 && !f.type_acteur) return dire(x('inscrire.manque_metier'), true)
  if (pas.value === 1 && f.type_acteur === 'autre_metier' && f.metier_libre.trim().length < 3) return dire(x('inscrire.manque_libre'), true)
  if (pas.value === 2 && (!f.nom.trim() || f.description.trim().length < 20)) return dire(x('inscrire.manque_fiche'), true)
  pas.value++
  scrollTo({ top: 0 })
}
const envoyer = async () => {
  if (!userStore.isAuthenticated) return redirigerVersConnexion()
  if (!f.pays) return dire(x('publier.manque_pays'), true)
  if (f.zone === 'region' && !f.union_code) return dire(x('inscrire.manque_region'), true)
  if (![f.telephone, f.email, f.site_web].some(v => v.trim())) return dire(x('inscrire.manque_contact'), true)
  envoi.value = true
  try {
    const { pays, filieres, ...reste } = f
    await appel('POST', '/acteurs', { ...reste, portee: 'national', pays_id: atlas.value?.pays[pays]?.id ?? null, union_code: f.zone === 'region' ? f.union_code : null, filieres: filieres.map(s => atlas.value?.filiere[s]?.id).filter(Boolean) })
    fini.value = true
    scrollTo({ top: 0 })
  }
  catch (e) { rater(e) }
  finally { envoi.value = false }
}
</script>

<template>
  <div class="w s2" style="max-width: 860px">
    <section v-if="fini" class="c pale" role="status"><h1>{{ x('inscrire.recue') }}</h1><p class="s2">{{ x('inscrire.recue_t') }}</p><div class="rang s2"><NuxtLink class="b p" :to="`${R}/mon-marche`">{{ x('barre.moi') }}</NuxtLink><NuxtLink class="b" :to="`${R}/annuaire`">{{ x('barre.annuaire') }}</NuxtLink></div></section>
    <form v-else class="form" @submit.prevent="pas < 3 ? suivant() : envoyer()">
      <ol class="pas3"><li v-for="(k, i) in ['metier', 'fiche', 'ou']" :key="k" :class="{ fini: i + 1 < pas, ici: i + 1 === pas }"><i><MarcheAzmIcone v-if="i + 1 < pas" nom="check" /><template v-else>{{ i + 1 }}</template></i>{{ x(`inscrire.${k}`) }}</li></ol>
      <h1>{{ x(`inscrire.q${pas}`) }}</h1>
      <template v-if="pas === 1"><section v-for="k in FAMILLES_ACTEUR" :key="k.cle"><h2 style="font-size: 1.15rem; margin-bottom: .5rem">{{ x(`familles_acteur.${k.cle}`) }}</h2><div class="g g3"><button v-for="m in k.types" :key="m" type="button" class="voisin" :aria-pressed="f.type_acteur === m" @click="f.type_acteur = m"><MarcheAzmIcone :nom="ICONE_ACTEUR[m]!" /><b>{{ x(`metiers.${m}`) }}</b></button></div></section><label v-if="f.type_acteur === 'autre_metier'" class="ch">{{ x('inscrire.lequel') }}<input v-model="f.metier_libre" maxlength="60" required></label></template>
      <section v-else-if="pas === 2" class="c form"><label class="ch">{{ x('inscrire.nom') }}<input v-model="f.nom" maxlength="200" required></label><label class="ch">{{ x('inscrire.activite') }}<textarea v-model="f.description" rows="4" minlength="20" maxlength="3000" required :placeholder="x('inscrire.activite_ex')" /></label>
        <MarcheAzmChoixProduit v-model="un" v-model:autre="unLibre" :libelle="x('inscrire.produits')" /><div v-if="f.filieres.length || f.produits_libres.length" class="puces"><button v-for="s in f.filieres" :key="s" type="button" @click="basculer(f.filieres, s)">{{ nomFiliere(s) }}<MarcheAzmIcone nom="x" /></button><button v-for="s in f.produits_libres" :key="s" type="button" @click="basculer(f.produits_libres, s)">{{ s }}<MarcheAzmIcone nom="x" /></button></div>
        <label class="ch">{{ x('inscrire.licence') }} <small>{{ x('commun.facultatif') }}</small><input v-model="f.licence" maxlength="120"></label></section>
      <section v-else class="c form"><div class="g g2"><MarcheAzmChoixPays v-model="f.pays" :libelle="x('filieres.pays')" /><label class="ch">{{ x('jeux.ville') }}<input v-model="f.ville" maxlength="120"></label></div>
        <div><b>{{ x('inscrire.zone') }}</b><div class="puces" role="group" style="margin-top: .5rem"><button v-for="z in ['pays', 'region', 'afrique']" :key="z" type="button" :aria-pressed="f.zone === z" @click="f.zone = z">{{ x(`inscrire.z_${z}`) }}</button></div><div v-if="f.zone === 'region'" class="puces" style="margin-top: .5rem"><button v-for="u in UNIONS" :key="u" type="button" :aria-pressed="f.union_code === u" @click="f.union_code = u">{{ sigle(u) }}</button></div></div>
        <template v-if="transit"><div><b>{{ x('inscrire.modes') }}</b><div class="puces" style="margin-top: .5rem"><button v-for="m in ['route', 'mer', 'air', 'froid']" :key="m" type="button" :aria-pressed="f.modes.includes(m)" @click="basculer(f.modes, m)">{{ x(`modes.${m}`) }}</button></div></div><div class="g g2"><MarcheAzmChoixPays v-model="r.de" :libelle="x('inscrire.trajet_de')" /><MarcheAzmChoixPays v-model="r.vers" :libelle="x('donnee.vers')" /></div><ul v-if="f.routes.length" class="lg"><li v-for="(t, i) in f.routes" :key="t.join('-')"><div style="flex: 1"><MarcheAzmPetiteRoute :de="t[0]" :vers="t[1]" /></div><button type="button" class="l" @click="f.routes.splice(i, 1)">{{ x('commun.retirer') }}</button></li></ul></template>
        <div class="g g2"><label class="ch">{{ x('compte.telephone') }}<input v-model="f.telephone" type="tel" maxlength="40"></label><label class="ch">{{ x('compte.courriel') }}<input v-model="f.email" type="email" maxlength="160"></label></div><label class="ch">{{ x('inscrire.site') }}<input v-model="f.site_web" maxlength="300" placeholder="https://"></label><label class="ch">{{ x('inscrire.adresse') }} <small>{{ x('commun.facultatif') }}</small><input v-model="f.adresse" maxlength="250"></label><p class="av"><MarcheAzmIcone nom="eye-check" />{{ x('inscrire.visible') }}</p></section>
      <div class="rang" style="justify-content: space-between"><span>{{ x('publier.etape', { n: pas }) }}</span><span class="rang serre"><button v-if="pas > 1" type="button" class="b" @click="pas--">{{ x('commun.precedent') }}</button><button class="b p" :disabled="envoi">{{ x(pas < 3 ? 'commun.suivant' : 'inscrire.envoyer') }}</button></span></div>
    </form>
  </div>
</template>
