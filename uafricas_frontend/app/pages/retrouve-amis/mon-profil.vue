<script setup lang="ts">
/** Être retrouvable : un surnom, un lieu, une année. Rien n'est public ; un rapprochement demande toujours deux oui. */
definePageMeta({ layout: 'afroconnect', middleware: 'auth' })
interface Parcours { id: string, type_entree: string, nom: string, ville?: string | null, periode_debut?: number | null, periode_fin?: number | null }
const { x, appel, dire, rater, messageErreur, annees } = useAfroconnect()
const tableau = ref<{ est_trouvable: boolean } | null>(null)
const parcours = ref<Parcours[]>([])
const route = ref<RouteMembre | null>(null)
const lire = async () => {
  const [t, p, r] = await Promise.all([appel<{ est_trouvable: boolean }>('GET', '/tableau-de-bord').catch(() => null), appel<Parcours[]>('GET', '/profil/parcours', undefined, '/auth').catch(() => []), appel<RouteMembre>('GET', '/route').catch(() => null)])
  tableau.value = t; parcours.value = p; route.value = r
}
onMounted(lire)
const f = reactive({ surnom: '', lieu: '', annee: '', ville: '', pays: '' })
const erreur = ref('')
const enCours = ref(false)
const pays = usePaysAfc()
const { data: listePays } = useAsyncData<PaysAvis[]>('afc-pays', () => appel<PaysAvis[]>('GET', '/pays').catch(() => []), { default: () => [], server: false })
const inscrire = async () => {
  if (enCours.value) return
  const a = f.annee.trim()
  erreur.value = !f.lieu.trim() ? x('retrouvable.e_lieu') : a && !/^(19|20)\d\d$/.test(a) ? x('annoncer.e_annee') : ''
  if (erreur.value) return
  enCours.value = true
  try {
    await appel('POST', '/profil/parcours', { type_entree: 'ecole', nom: f.lieu.trim(), ville: f.ville.trim() || null, pays_id: listePays.value.find(p => p.code === f.pays)?.id ?? null, periode_debut: a ? +a : null, periode_fin: null }, '/auth')
    await appel('PATCH', '/profil/trouvable', { est_trouvable: true, surnom: f.surnom.trim() || null }, '/auth')
    Object.assign(f, { surnom: '', lieu: '', annee: '', ville: '' })
    await lire()
    dire(x('retrouvable.fait'))
  }
  catch (e) { erreur.value = messageErreur(e) }
  finally { enCours.value = false }
}
const basculer = async (v: boolean) => { try { await appel('PATCH', '/profil/trouvable', { est_trouvable: v }, '/auth'); await lire(); dire(x(v ? 'retrouvable.fait' : 'retrouvable.cache')) } catch (e) { rater(e) } }
const retirer = async (p: Parcours) => { try { await appel('DELETE', `/profil/parcours/${p.id}`, undefined, '/auth'); await lire(); dire(x('retrouvable.efface')) } catch (e) { rater(e) } }
useHead({ title: () => `${x('pied.retrouvable')} | Afroconnect` })
</script>

<template>
  <div class="w s2 g g73">
    <div>
      <h1>{{ x('retrouvable.titre') }}</h1><p class="chapo">{{ x('retrouvable.chapo') }}</p>
      <form class="c form s2" novalidate @submit.prevent="inscrire">
        <label class="ch">{{ x('retrouvable.surnom') }}<input v-model="f.surnom" maxlength="60" :placeholder="x('retrouvable.ex_surnom')"><small>{{ x('commun.facultatif') }}</small></label>
        <label class="ch">{{ x('retrouvable.ou') }}<input v-model="f.lieu" maxlength="80" :placeholder="x('retrouvable.ex_ou')"></label>
        <div class="g g3"><label class="ch">{{ x('annoncer.ville') }}<input v-model="f.ville" maxlength="80"></label><AfroconnectChoixPays v-if="pays.length" v-model="f.pays" :libelle="x('annoncer.pays')" /><label class="ch">{{ x('retrouvable.quand') }}<input v-model="f.annee" inputmode="numeric" maxlength="4" placeholder="2003"></label></div>
        <p v-if="erreur" class="er" role="alert">{{ erreur }}</p>
        <button class="b p" :disabled="enCours">{{ x('accueil.retrouvable') }}</button>
      </form>
      <section v-if="tableau?.est_trouvable" class="c s2"><h2>{{ x('retrouvable.vous_etes') }}</h2>
        <ul class="lg"><li v-for="p in parcours" :key="p.id"><MarcheAzmIcone nom="map-pin" /><span>{{ p.nom }}<small>{{ [p.ville, annees(p.periode_debut, p.periode_fin)].filter(Boolean).join(', ') }}</small></span><button type="button" class="l fin" @click="retirer(p)">{{ x('retrouvable.effacer') }}</button></li></ul>
        <button type="button" class="b s1" @click="basculer(false)">{{ x('retrouvable.ne_plus') }}</button></section>
      <section v-else-if="parcours.length" class="bande s2"><div>{{ x('retrouvable.pause', { n: parcours.length }, parcours.length) }}</div><button type="button" class="b p" @click="basculer(true)">{{ x('accueil.retrouvable') }}</button></section>
    </div>
    <aside class="c or"><h2>{{ x('retrouvable.main') }}</h2><ul class="gar s1"><li v-for="i in 3" :key="i"><MarcheAzmIcone nom="check" />{{ x(`retrouvable.m${i}`) }}</li></ul></aside>
  </div>
</template>
