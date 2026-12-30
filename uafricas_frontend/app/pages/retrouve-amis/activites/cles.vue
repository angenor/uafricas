<script setup lang="ts">
/** Mes clés : des lieux un à un ; on garde la clé de ceux où l'on a vécu. */
definePageMeta({ layout: 'afroconnect' })
const { x, nomPays } = useAfroconnect()
const { status, deGenre, garder } = useBaobabAfc()
const lieux = deGenre('lieu')
const passes = ref<string[]>([])
const carte = computed(() => lieux.value.find(f => f.garde !== 'cle' && !passes.value.includes(f.slug)))
const cles = computed(() => lieux.value.filter(f => f.garde === 'cle'))
const non = () => { if (carte.value) passes.value.push(carte.value.slug) }
const oui = () => { if (carte.value) garder(carte.value, 'cle') }
const TYPE: Record<string, TypeEtape> = { ecole: 'ecole', travail: 'travail', marche: 'travail', jeu: 'loisir', fete: 'evenement' }
const versRoute = (f: FicheBaobab) => ({ path: '/retrouve-amis/route', query: { ajouter: TYPE[f.theme] ?? 'naissance', nom: f.nom, ville: f.sous_titre ?? '', pays: f.pays_code ?? '' } })
</script>

<template>
  <AfroconnectActivite cle="cles" decor="quartier">
    <div class="g g73"><div class="etroit">
      <p v-if="['idle', 'pending'].includes(status) && !lieux.length" class="nt" role="status">{{ x('commun.chargement') }}</p>
      <template v-else-if="carte"><AfroconnectGlisser :key="carte.slug" @debut="non" @fin="oui"><div class="c nu carte-tour"><AfroconnectScene :nom="carte.decor || 'pirogue'" /><div class="co"><small>{{ x(`baobab.t_lieu_${carte.theme}`) }}</small><h2>{{ carte.nom }}</h2><p>{{ [carte.sous_titre, nomPays(carte.pays_code, carte.pays_nom)].filter(Boolean).join(', ') }}</p></div></div></AfroconnectGlisser>
        <div class="deux-b"><button type="button" class="b" @click="non">{{ x('cles.non') }}</button><button type="button" class="b p" @click="oui"><AfroconnectIcone nom="cles" :taille="26" />{{ x('cles.oui') }}</button></div></template>
      <div v-else class="vide"><h2>{{ x(lieux.length ? 'cles.fini' : 'cles.aucun') }}</h2><p>{{ x(lieux.length ? 'cles.fini_t' : 'cles.aucun_t') }}</p><div class="rang centre-r"><button v-if="passes.length" type="button" class="b" @click="passes = []">{{ x('cles.recommencer') }}</button><NuxtLink class="b p" to="/retrouve-amis/baobab/proposer?genre=lieu">{{ x('cles.le_mien') }}</NuxtLink></div></div></div>
      <aside class="c"><h2>{{ x('cles.trousseau') }}</h2><ul v-if="cles.length" class="lg"><li v-for="f in cles" :key="f.slug"><AfroconnectIcone nom="cles" :taille="30" /><span><b>{{ f.nom }}</b><small>{{ f.sous_titre }}</small></span><NuxtLink class="b petit fin" :to="versRoute(f)">{{ x('cles.route') }}</NuxtLink><button type="button" class="l" :aria-label="x('cles.rendre', { nom: f.nom })" @click="garder(f, null)"><MarcheAzmIcone nom="x" /></button></li></ul><p v-else class="nt">{{ x('cles.vide') }}</p></aside></div>
  </AfroconnectActivite>
</template>
