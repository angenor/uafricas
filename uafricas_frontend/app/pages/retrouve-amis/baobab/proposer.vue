<script setup lang="ts">
/** Proposer une fiche : invisible tant que l'équipe ne l'a pas vérifiée. */
definePageMeta({ layout: 'afroconnect', middleware: 'auth' })
interface Proposee { genre: GenreFiche, nom: string, resume: string, etat: 'en_attente' | 'en_ligne' | 'refusee', motif: string | null, slug: string | null }
const { x, appel, dire, messageErreur } = useAfroconnect()
const GENRES: GenreFiche[] = ['personnalite', 'lieu', 'pratique']
const THEMES: Record<GenreFiche, readonly string[]> = { lieu: THEMES_LIEU, personnalite: THEMES_PERSONNALITE, pratique: THEMES_PRATIQUE }
const q = String(useRoute().query.genre ?? '')
const f = reactive({ genre: (GENRES as string[]).includes(q) ? q as GenreFiche : 'personnalite' as GenreFiche, allie: false, theme: '', nom: '', sous: '', pays: '', texte: '', source: '', decennie: 1990 })
watch(() => f.genre, () => { f.theme = ''; f.allie = false })
const miennes = ref<Proposee[]>([])
const lire = async () => { miennes.value = await appel<Proposee[]>('GET', '/baobab/propositions').catch(() => []) }
onMounted(lire)
const erreur = ref('')
const enCours = ref(false)
const envoyer = async () => {
  if (enCours.value) return
  enCours.value = true; erreur.value = ''
  try {
    await appel('POST', '/baobab/propositions', { genre: f.genre, theme: f.allie ? 'al' : f.theme, nom: f.nom, sous_titre: f.sous, pays: f.pays, texte: f.texte, source: f.source, decennie: f.genre === 'lieu' ? f.decennie : null })
    Object.assign(f, { nom: '', sous: '', texte: '', source: '' }); await lire(); dire(x('proposer.merci'))
  }
  catch (e) { erreur.value = messageErreur(e) }
  finally { enCours.value = false }
}
useHead({ title: () => `${x(`proposer.${f.genre}`)} | Afroconnect` })
</script>

<template>
  <div class="w s2"><div class="tt"><h1>{{ x(`proposer.${f.genre}`) }}</h1><p class="chapo">{{ x(`proposer.${f.genre}_t`) }}</p></div>
    <div class="g g73"><form class="c form" novalidate @submit.prevent="envoyer">
      <div class="puces" role="group" :aria-label="x('proposer.quoi')"><button v-for="g in GENRES" :key="g" type="button" :aria-pressed="f.genre === g" @click="f.genre = g">{{ x(`baobab.un_${g}`) }}</button></div>
      <fieldset v-if="f.genre === 'personnalite'"><label class="coche"><input v-model="f.allie" type="radio" :value="false"><span>{{ x('proposer.africaine') }}</span></label><label class="coche"><input v-model="f.allie" type="radio" :value="true"><span>{{ x('proposer.alliee') }}</span></label></fieldset>
      <label class="ch">{{ x(`proposer.nom_${f.genre}`) }}<input v-model="f.nom" maxlength="60"></label>
      <div class="g g2"><label class="ch">{{ x(f.genre === 'personnalite' ? 'proposer.role' : f.genre === 'lieu' ? 'annoncer.ville' : 'proposer.en_bref') }}<input v-model="f.sous" maxlength="60"></label><AfroconnectChoixPays v-model="f.pays" :libelle="x('annoncer.pays')" /></div>
      <label v-if="!f.allie" class="ch">{{ x('proposer.theme') }}<select v-model="f.theme"><option value="">{{ x('commun.choisir') }}</option><option v-for="t in THEMES[f.genre].filter(t => t !== 'al')" :key="t" :value="t">{{ x(`baobab.t_${f.genre}_${t}`) }}</option></select></label>
      <label v-if="f.genre === 'lieu'" class="ch">{{ x('baobab.epoque') }}<select v-model.number="f.decennie"><option v-for="d in [1950, 1960, 1970, 1980, 1990, 2000, 2010, 2020]" :key="d" :value="d">{{ d }}</option></select></label>
      <label class="ch">{{ x(`proposer.texte_${f.genre}`) }}<small>{{ x(`proposer.texte_${f.genre}_t`) }}</small><textarea v-model="f.texte" rows="4" :maxlength="f.genre === 'lieu' ? 160 : 300" /></label><AfroconnectDictee v-model="f.texte" :max="f.genre === 'lieu' ? 160 : 300" />
      <label v-if="f.genre !== 'lieu'" class="ch">{{ x('proposer.source') }}<small>{{ x('proposer.source_t') }}</small><input v-model="f.source" maxlength="200" type="url" placeholder="https://"></label>
      <p v-if="erreur" class="er" role="alert">{{ erreur }}</p><button class="b p" :disabled="enCours">{{ x('commun.envoyer') }}</button></form>
      <aside class="form"><section class="c pale"><h2>{{ x('proposer.ensuite') }}</h2><ol class="indices"><li v-for="i in 3" :key="i">{{ x(`proposer.e${i}`) }}</li></ol></section>
        <section v-if="miennes.length" class="c"><h2>{{ x('proposer.miennes') }}</h2><ul class="lg"><li v-for="(p, i) in miennes" :key="i"><span><b>{{ p.nom }}</b><small>{{ p.motif }}</small></span><NuxtLink v-if="p.slug" class="l fin" :to="`/retrouve-amis/baobab/${p.slug}`">{{ x('proposer.en_ligne') }}</NuxtLink><span v-else class="jeton fin">{{ x(`proposer.${p.etat}`) }}</span></li></ul></section></aside></div></div>
</template>
