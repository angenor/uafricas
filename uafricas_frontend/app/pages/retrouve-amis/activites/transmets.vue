<script setup lang="ts">
/** Je transmets : un geste à la fois ; on sait le faire, on veut l'apprendre, ou on passe. */
definePageMeta({ layout: 'afroconnect' })
const { x, nomPays } = useAfroconnect()
const { status, deGenre, garder } = useBaobabAfc()
const gestes = deGenre('pratique')
const passes = ref<string[]>([])
const carte = computed(() => gestes.value.find(f => !f.garde && !passes.value.includes(f.slug)))
const passer = () => { if (carte.value) passes.value.push(carte.value.slug) }
const dire = (s: GardeFiche) => { if (carte.value) garder(carte.value, s) }
const apprendre = ref<FicheBaobab | null>(null)
const ouvert = computed({ get: () => !!apprendre.value, set: (v) => { if (!v) apprendre.value = null } })
</script>

<template>
  <AfroconnectActivite cle="transmets" decor="tisse">
    <div class="g g73"><div class="etroit">
      <p v-if="['idle', 'pending'].includes(status) && !gestes.length" class="nt" role="status">{{ x('commun.chargement') }}</p>
      <template v-else-if="carte"><AfroconnectGlisser :key="carte.slug" @debut="passer" @fin="dire('transmet')"><div class="c nu carte-tour"><AfroconnectScene :nom="carte.decor || 'cercle'" /><div class="co"><small>{{ x(`baobab.t_pratique_${carte.theme}`) }}</small><h2>{{ carte.nom }}</h2><p>{{ carte.resume }}</p><p class="nt">{{ nomPays(carte.pays_code, carte.pays_nom) }}</p></div></div></AfroconnectGlisser>
        <div class="deux-b"><button type="button" class="b" @click="passer">{{ x('transmets.non') }}</button><button type="button" class="b or" @click="dire('apprend')">{{ x('transmets.apprendre') }}</button><button type="button" class="b p" @click="dire('transmet')">{{ x('transmets.sais') }}</button></div></template>
      <div v-else class="vide"><h2>{{ x(gestes.length ? 'transmets.fini' : 'transmets.aucun') }}</h2><p>{{ x(gestes.length ? 'transmets.fini_t' : 'transmets.aucun_t') }}</p><div class="rang centre-r"><button v-if="passes.length" type="button" class="b" @click="passes = []">{{ x('cles.recommencer') }}</button><NuxtLink class="b p" to="/retrouve-amis/baobab/proposer?genre=pratique">{{ x('proposer.pratique') }}</NuxtLink></div></div></div>
      <aside class="c"><h2>{{ x('transmets.panier') }}</h2><section v-for="s in (['transmet', 'apprend'] as const)" :key="s"><h3 class="s1">{{ x(`transmets.${s}`) }}</h3><ul v-if="gestes.some(f => f.garde === s)" class="lg"><li v-for="f in gestes.filter(f => f.garde === s)" :key="f.slug"><AfroconnectIcone :nom="iconeTheme('pratique', f.theme)" :taille="34" /><NuxtLink class="l" :to="`/retrouve-amis/baobab/${f.slug}`">{{ f.nom }}</NuxtLink><button v-if="s === 'apprend' && f.contenu.etapes?.length" type="button" class="b petit fin" @click="apprendre = f">{{ x('transmets.maintenant') }}</button><button type="button" class="l" :class="{ fin: s === 'transmet' || !f.contenu.etapes?.length }" :aria-label="x('cles.rendre', { nom: f.nom })" @click="garder(f, null)"><MarcheAzmIcone nom="x" /></button></li></ul><p v-else class="nt">{{ x(`transmets.v_${s}`) }}</p></section></aside></div>
    <AfroconnectApprendre v-if="apprendre" v-model="ouvert" :fiche="apprendre" />
  </AfroconnectActivite>
</template>
