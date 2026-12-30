<script setup lang="ts">
/** Mémoire de griot : trois vrais avis à retenir, puis qui vivait où. */
definePageMeta({ layout: 'afroconnect' })
const { x, appel, lienAvis } = useAfroconnect()
const { jouer } = useSonsJeu()
const avis = ref<AvisCarte[]>([])
const pret = ref(false)
const trois = ref<AvisCarte[]>([])
const ordre = ref<AvisCarte[]>([])
const cherche = ref<AvisCarte | null>(null)
const etape = ref<1 | 2>(1)
const choix = ref('')
const serie = ref(0)
/** Trois avis de trois villes : sinon la question aurait deux bonnes réponses. */
const servables = computed(() => { const v = new Set<string>(); const n = new Set<string>(); return avis.value.filter(a => a.nature === 'recherche' && a.etat !== 'cloture' && a.ville && !v.has(a.ville) && !n.has(a.nom) && v.add(a.ville) && n.add(a.nom)) })
const tirer = () => { trois.value = melanger(servables.value).slice(0, 3); ordre.value = melanger(trois.value); cherche.value = melanger(trois.value)[0] ?? null; etape.value = 1; choix.value = '' }
onMounted(async () => { avis.value = await appel<{ avis: AvisCarte[] }>('GET', '/public/rechercher?par_page=48').then(r => melanger(r.avis)).catch(() => []); tirer(); pret.value = true })
const repondre = (a: AvisCarte) => { if (choix.value) return; choix.value = a.id; const ok = a.id === cherche.value?.id; serie.value = ok ? serie.value + 1 : 0; jouer(ok ? 'juste' : 'faux') }
</script>

<template>
  <AfroconnectActivite cle="jeu" decor="conte">
    <p v-if="!pret" class="nt" role="status">{{ x('commun.chargement') }}</p>
    <div v-else-if="servables.length < 3" class="vide"><h2>{{ x('griot.peu') }}</h2><p>{{ x('griot.peu_t') }}</p><NuxtLink class="b p" to="/retrouve-amis/rechercher">{{ x('accueil.tout_voir') }}</NuxtLink></div>
    <div v-else class="c">
      <div class="tt cote"><h2>{{ etape === 1 ? x('griot.retenez') : x('griot.qui', { ville: cherche!.ville }) }}</h2><strong class="jeton n1">{{ x('activites.serie', { n: serie }) }}</strong></div>
      <div class="visages">
        <template v-if="etape === 1"><div v-for="a in trois" :key="a.id"><AfroconnectVisage :avis="a" /><b>{{ a.nom }}</b><span>{{ a.ville }}</span></div></template>
        <button v-for="(a, i) in ordre" v-else :key="a.id" type="button" :disabled="!!choix" :class="{ ju: choix && a.id === cherche!.id, fa: choix === a.id && a.id !== cherche!.id }" :aria-label="choix ? a.nom : x('griot.visage', { n: i + 1 })" @click="repondre(a)"><AfroconnectVisage :avis="a" muet /><template v-if="choix"><b>{{ a.nom }}</b><span>{{ a.ville }}</span></template><b v-else>{{ x('griot.cette') }}</b></button>
      </div>
      <button v-if="etape === 1" type="button" class="b p s1" @click="etape = 2">{{ x('griot.retenu') }}</button>
      <div v-if="choix" class="s1" role="status"><p class="verdict" :class="{ bon: choix === cherche!.id }"><MarcheAzmIcone :nom="choix === cherche!.id ? 'check' : 'x'" />{{ choix === cherche!.id ? x('griot.bravo', { nom: cherche!.nom }) : x('griot.non', { nom: cherche!.nom }) }}</p><p>{{ x('griot.cherche', { nom: cherche!.nom, ville: cherche!.ville }) }}</p>
        <div class="rang s1"><button type="button" class="b p" @click="tirer">{{ x('activites.encore') }}</button><NuxtLink class="b" :to="lienAvis(cherche!)">{{ x('griot.aider') }}</NuxtLink></div></div>
    </div>
  </AfroconnectActivite>
</template>
