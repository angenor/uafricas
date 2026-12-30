<script setup lang="ts">
/** La fiche d'un avis : le visage, les mots, et cinq façons d'aider. Un avis refermé dit seulement comment il s'est fini. */
definePageMeta({ layout: 'afroconnect' })
const { x, appel, nomLien, ouQuand, paysDe, parQui, decorDe, compteRequis, dire, rater, media, annees, messageErreur } = useAfroconnect()
const route = useRoute()
const slug = computed(() => String(route.params.slug))
const { data, error, refresh } = await useAsyncData<AvisFiche | AvisFerme>(`afc-fiche-${slug.value}`, () => appel('GET', `/public/${encodeURIComponent(slug.value)}`))
if (error.value && import.meta.server) setResponseStatus(useRequestEvent()!, 404)
useRelireConnecte(refresh)
const fiche = computed(() => (data.value && 'mes' in data.value ? data.value : null))
const ferme = computed(() => (data.value && !('mes' in data.value) ? data.value : null))
const vu = computed(() => fiche.value ?? ferme.value?.carte ?? null)
const { data: proches } = await useAsyncData<AvisCarte[]>(`afc-proches-${slug.value}`, async () => {
  const lire = (p: string) => appel<{ avis: AvisCarte[] }>('GET', `/public/rechercher?par_page=8${p}`).then(r => r.avis).catch(() => [])
  const [m, t] = await Promise.all([vu.value?.pays?.code ? lire(`&pays=${vu.value.pays.code}`) : [], lire('')])
  return [...m, ...t].filter((a, i, l) => a.slug !== slug.value && l.findIndex(b => b.id === a.id) === i).slice(0, 4)
}, { default: () => [] })
const resumes = useReactionsAvis(() => [...(fiche.value ? [fiche.value] : []), ...proches.value])
const sorte = ref<SorteReponse>('je_la_connais')
const repond = ref(false)
const tague = ref(false)
const repondre = (s: SorteReponse) => { if (compteRequis()) { sorte.value = s; repond.value = true } }
const suivre = async () => {
  if (!compteRequis() || !fiche.value) return
  try { await appel(fiche.value.mes.suivi ? 'DELETE' : 'PUT', `/public/${slug.value}/suivi`); await refresh(); dire(x(fiche.value.mes.suivi ? 'fiche.suivi_oui' : 'fiche.suivi_non')) }
  catch (e) { rater(e) }
}
const panneau = ref<'signaler' | 'retrait' | null>(null)
const ouvert = computed({ get: () => !!panneau.value, set: (v) => { if (!v) panneau.value = null } })
const f = reactive({ motif: 'contenu_abusif', texte: '', erreur: '' })
const MOTIFS = ['contenu_abusif', 'usurpation_identite', 'harcelement', 'autre']
const ouvrir = (p: 'signaler' | 'retrait') => { if (compteRequis()) { Object.assign(f, { texte: '', erreur: '' }); panneau.value = p } }
const envoyer = async () => {
  try {
    if (panneau.value === 'signaler') await appel('POST', `/public/${slug.value}/signaler`, { motif: f.motif, description: f.texte || null })
    else await appel('POST', `/public/${slug.value}/demande-retrait`, { motif: f.texte || null })
    dire(x(panneau.value === 'signaler' ? 'fiche.signale' : 'fiche.retrait_envoye'))
    panneau.value = null
  }
  catch (e) { f.erreur = messageErreur(e) }
}
useHead({ title: () => `${vu.value?.nom ?? 'Afroconnect'} | Afroconnect` })
useApercuSocial(() => (vu.value ? { titre: vu.value.nom, description: [vu.value.mots, vu.value.lieu, ouQuand(vu.value)].filter(Boolean).join('. '), image: vu.value.nature === 'rencontre' ? null : media(vu.value.photo_moi_url || vu.value.photo_floue_url), type: 'article' } : null))
</script>

<template>
  <div>
    <div v-if="!vu" class="w s"><div class="vide"><h1>{{ x('fiche.absente') }}</h1><p>{{ x('fiche.absente_t') }}</p><NuxtLink class="b p" to="/retrouve-amis/rechercher">{{ x('avis.titre') }}</NuxtLink></div></div>
    <template v-else>
      <header class="hero-fiche">
        <div class="fond"><AfroconnectScene :nom="decorDe(vu)" /></div>
        <div class="w">
          <figure class="polaroid"><AfroconnectVisage :avis="vu" /><figcaption>{{ vu.annee_debut ? x('fiche.vers', { a: vu.annee_debut }) : nomLien(vu.lien) }}</figcaption></figure>
          <div>
            <p class="qui">{{ ferme ? x('avis.retrouves') : x(`fiche.cherche_${vu.nature}`, { nom: vu.auteur ?? x('fiche.un_membre') }) }}</p>
            <h1>{{ vu.nom }}</h1>
            <p v-if="vu.surnom && vu.surnom !== vu.nom" class="sur">{{ x('fiche.dit', { nom: vu.surnom }) }}</p>
            <p v-if="vu.mots" class="mots">{{ x('commun.cite', { texte: vu.mots }) }}</p>
            <ul class="infos"><li><AfroconnectIcone :nom="vu.lien" :taille="22" />{{ nomLien(vu.lien) }}</li><li v-if="vu.lieu"><MarcheAzmIcone nom="map-pin" />{{ vu.lieu }}</li><li v-if="ouQuand(vu)"><MarcheAzmIcone nom="calendar" />{{ ouQuand(vu) }}</li></ul>
            <AfroconnectEcouter :textes="[x(`fiche.cherche_${vu.nature}`, { nom: vu.auteur ?? x('fiche.un_membre') }) + ' ' + vu.nom, vu.mots, vu.lieu, ouQuand(vu)]" />
          </div>
        </div>
      </header>

      <div v-if="ferme" class="w s"><div class="c pale"><h2>{{ x('fiche.fin') }}</h2><p>{{ ferme.message }}</p><NuxtLink class="b p s1" to="/retrouve-amis/rechercher">{{ x('fiche.aider_autre') }}</NuxtLink></div></div>
      <div v-else-if="fiche" class="w">
        <AfroconnectBarre :avis="fiche" :resume="resumes[fiche.id]" :tags="fiche.mes.tags" />

        <section v-if="fiche.est_a_moi" class="s2 bande"><MarcheAzmIcone nom="pencil" /><div><b>{{ x('fiche.votre_avis') }}</b><br>{{ x('fiche.votre_avis_t') }}</div><NuxtLink class="b p" to="/retrouve-amis/mes-recherches">{{ x('fiche.gerer') }}</NuxtLink></section>
        <section v-else class="s2 aider">
          <h2>{{ x(`fiche.vous_${fiche.nature}`, { nom: fiche.surnom || fiche.nom }) }}</h2>
          <p v-if="fiche.mes.reponse" class="av"><MarcheAzmIcone nom="check" />{{ x('fiche.deja', { nom: fiche.auteur ?? x('repondre.auteur') }) }}</p>
          <p v-if="fiche.nature === 'rencontre'">{{ x('fiche.personne_decrit') }}</p>
          <div v-if="fiche.nature === 'rencontre'" class="cinq deux">
            <button type="button" class="fort" @click="repondre('je_suis_cette_personne')"><AfroconnectIcone nom="cestmoi" :taille="44" /><b>{{ x('rencontres.moi') }}</b><small>{{ x('fiche.raconte') }}</small></button>
            <button type="button" @click="compteRequis() && (tague = true)"><AfroconnectIcone nom="taguer" :taille="44" /><b>{{ x('fiche.taguer') }}</b><small>{{ x('fiche.taguer_t') }}</small></button>
          </div>
          <div v-else class="cinq">
            <button type="button" class="fort" @click="repondre('je_suis_cette_personne')"><AfroconnectIcone nom="cestmoi" :taille="44" /><b>{{ x('fiche.cest_moi') }}</b><small>{{ x('fiche.cest_moi_t') }}</small></button>
            <button type="button" class="fort2" @click="repondre('je_la_connais')"><AfroconnectIcone nom="reconnais" :taille="44" /><b>{{ x(fiche.nature === 'merci' ? 'fiche.sais_qui' : 'fiche.reconnais') }}</b><small>{{ x('fiche.reconnais_t') }}</small></button>
            <NuxtLink :to="{ path: '/retrouve-amis/route', query: { ajouter: 'ecole', nom: fiche.lieu ?? undefined, ville: fiche.ville ?? undefined, pays: fiche.pays?.code ?? undefined, de: fiche.annee_debut ?? undefined, a: fiche.annee_fin ?? undefined } }"><AfroconnectIcone nom="jyetais" :taille="44" /><b>{{ x('fiche.jy_etais') }}</b><small>{{ x('fiche.jy_etais_t') }}</small></NuxtLink>
            <button type="button" @click="repondre('jai_des_informations')"><AfroconnectIcone nom="indice" :taille="44" /><b>{{ x('fiche.indice') }}</b><small>{{ x('fiche.indice_t') }}</small></button>
            <button type="button" @click="compteRequis() && (tague = true)"><AfroconnectIcone nom="taguer" :taille="44" /><b>{{ x('fiche.taguer') }}</b><small>{{ x('fiche.taguer_t') }}</small></button>
          </div>
        </section>

        <div class="s2 g g73">
          <section class="c">
            <h2>{{ x('fiche.connu') }}</h2>
            <dl class="faits">
              <template v-if="fiche.lieu"><dt>{{ x('fiche.lieu') }}</dt><dd>{{ fiche.lieu }}</dd></template>
              <template v-if="fiche.ville || fiche.pays"><dt>{{ x('fiche.ville') }}</dt><dd>{{ [fiche.ville, paysDe(fiche)].filter(Boolean).join(', ') }}</dd></template>
              <template v-if="fiche.annee_debut"><dt>{{ x('fiche.epoque') }}</dt><dd>{{ annees(fiche.annee_debut, fiche.annee_fin) }}</dd></template>
              <template v-if="fiche.comment"><dt>{{ x(fiche.nature === 'rencontre' ? 'fiche.moment' : 'fiche.comment') }}</dt><dd>{{ fiche.comment }}</dd></template>
              <template v-if="fiche.detail"><dt>{{ x('fiche.detail') }}</dt><dd>{{ fiche.detail }}</dd></template>
              <dt>{{ x('fiche.par') }}</dt><dd>{{ parQui(fiche) }}</dd>
            </dl>
          </section>
          <section class="c">
            <h2>{{ x(`fiche.bouge_${fiche.nature}`) }}</h2>
            <ul class="lg">
              <li v-if="fiche.tags"><MarcheAzmIcone nom="tag" /><span>{{ x('fiche.b_tags', { n: fiche.tags }, fiche.tags) }}</span></li>
              <li v-if="fiche.suivis"><MarcheAzmIcone nom="bell" /><span>{{ x('fiche.b_suivis', { n: fiche.suivis }, fiche.suivis) }}</span></li>
              <li v-if="fiche.compteur_partages"><MarcheAzmIcone nom="share" /><span>{{ x('fiche.b_partages', { n: fiche.compteur_partages }, fiche.compteur_partages) }}</span></li>
            </ul>
            <p class="nt">{{ x(fiche.tags || fiche.suivis || fiche.compteur_partages ? 'fiche.sans_nom' : 'fiche.b_rien') }}</p>
          </section>
        </div>
        <div class="rang s2 gestes">
          <button v-if="!fiche.est_a_moi" type="button" class="l" @click="suivre"><MarcheAzmIcone nom="bell" />{{ x(fiche.mes.suivi ? 'fiche.ne_plus_suivre' : 'fiche.suivre') }}</button>
          <button v-if="!fiche.est_a_moi" type="button" class="l" @click="ouvrir('signaler')"><MarcheAzmIcone nom="flag" />{{ x('fiche.signaler') }}</button>
          <button v-if="!fiche.est_a_moi" type="button" class="l" @click="ouvrir('retrait')"><MarcheAzmIcone nom="eye-off" />{{ x('fiche.me_concerne') }}</button>
          <NuxtLink class="l" to="/retrouve-amis/protection"><MarcheAzmIcone nom="shield-check" />{{ x('pied.protection') }}</NuxtLink>
        </div>
        <AfroconnectRepondre v-if="repond" :key="sorte" v-model="repond" :avis="fiche" :sorte="sorte" @envoye="refresh()" @taguer="repond = false; tague = true" />
        <AfroconnectTaguer v-if="tague" v-model="tague" :avis="fiche" @envoye="refresh()" @ailleurs="tague = false" />
        <AfroconnectFenetre v-model="ouvert" :titre="x(panneau === 'signaler' ? 'fiche.signaler' : 'fiche.me_concerne')">
          <form class="form" @submit.prevent="envoyer">
            <p>{{ x(panneau === 'signaler' ? 'fiche.signaler_t' : 'fiche.retrait_t') }}</p>
            <label v-if="panneau === 'signaler'" class="ch">{{ x('fiche.motif') }}<select v-model="f.motif"><option v-for="m in MOTIFS" :key="m" :value="m">{{ x(`fiche.m_${m}`) }}</option></select></label>
            <label class="ch">{{ x('fiche.precisez') }}<textarea v-model="f.texte" rows="3" maxlength="500" /></label>
            <p v-if="f.erreur" class="er" role="alert">{{ f.erreur }}</p>
            <button class="b p">{{ x('commun.envoyer') }}</button>
          </form>
        </AfroconnectFenetre>
      </div>
      <section v-if="proches.length" class="w s"><h2 class="tt">{{ x('avis.peut_etre') }}</h2><div class="avis"><AfroconnectCarte v-for="a in proches" :key="a.id" :avis="a" :resume="resumes[a.id]" /></div></section>
    </template>
  </div>
</template>
