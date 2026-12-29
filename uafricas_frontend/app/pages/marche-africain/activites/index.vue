<script setup lang="ts">
/** Les activités : la question du jour (jugée par le serveur), ses trophées, et le reste. */
definePageMeta({ layout: 'marche' })
interface Question { filiere: string, choix: string[], juste: boolean | null, reponses: Array<[string, number]> | null }
const { x, appel, rater, nom, Le, nb, nomFiliere, montant, compte, chargerCompte } = useMarche()
const { redirigerVersConnexion } = useAuth()
const userStore = useUserStore()
useHead({ title: () => `${x('jeux.titre')} | AfroZmarket`, meta: [{ name: 'description', content: () => x('jeux.texte') }] })
const { data: q, refresh } = useAsyncData('azm-question', () => appel<Question | null>('GET', '/question-du-jour'), { server: false })
useRelireConnecte(refresh)
onMounted(useMarche().charger)
const choix = ref('')
const envoi = ref(false)
const TROPHEES = [[1, 'bronze'], [3, 'argent'], [5, 'or']] as const
const bonnes = computed(() => compte.value?.bonnes_reponses ?? 0)
const prochain = computed(() => TROPHEES.find(t => t[0] > bonnes.value))

/* ---- le son : coupé ou non, retenu par le compte, sinon par l'appareil ---- */
const son = ref(true)
onMounted(() => { try { son.value = localStorage.getItem('azm_son') !== '0' } catch { /* stockage fermé */ } })
watch(compte, c => { if (c) son.value = c.son }, { immediate: true })
const basculer = async () => {
  son.value = !son.value
  try { localStorage.setItem('azm_son', son.value ? '1' : '0') } catch { /* stockage fermé */ }
  if (userStore.isAuthenticated) await appel('PUT', '/compte', { son: son.value }).then(() => chargerCompte(true)).catch(rater)
}
const jouer = (juste: boolean) => {
  if (!son.value) return
  try {
    const ctx = new AudioContext()
    const notes = juste ? [523, 659, 784] : [330, 262]
    notes.forEach((hz, i) => {
      const o = ctx.createOscillator()
      const g = ctx.createGain()
      const t = ctx.currentTime + i * 0.13
      o.frequency.value = hz
      g.gain.setValueAtTime(0.12, t)
      g.gain.exponentialRampToValueAtTime(0.001, t + 0.22)
      o.connect(g).connect(ctx.destination)
      o.start(t); o.stop(t + 0.24)
    })
    setTimeout(() => ctx.close(), 900)
  }
  catch { /* pas de son sur cet appareil */ }
}
const repondre = async (pays: string) => {
  if (envoi.value || q.value?.reponses) return
  envoi.value = true
  choix.value = pays
  try {
    const r = await appel<{ juste: boolean, reponses: Array<[string, number]> }>('POST', '/question-du-jour', { pays })
    q.value = { ...q.value!, juste: r.juste, reponses: r.reponses }
    jouer(r.juste)
    await chargerCompte(true)
  }
  catch (e) { choix.value = ''; rater(e) }
  finally { envoi.value = false }
}
</script>

<template>
  <div>
    <MarcheAzmBandeau :titre="x('jeux.titre')" :texte="x('jeux.texte')" />
    <div class="w s2">
      <MarcheAzmPret><section v-if="q" class="question">
        <span class="signe" aria-hidden="true"><MarcheAzmIcone :filiere="q.filiere" /></span>
        <div class="corps"><div class="rang" style="justify-content: space-between"><small>{{ x('jeux.question') }}</small><button type="button" class="b petit" :aria-pressed="son" :aria-label="x('jeux.son')" @click="basculer"><MarcheAzmIcone :nom="son ? 'volume' : 'volume-off'" /></button></div>
          <h2>{{ x('jeux.qui_achete', { produit: nomFiliere(q.filiere) }) }}</h2>
          <div class="g g3 s2" role="group"><button v-for="c in q.choix" :key="c" type="button" class="b" style="min-height: 64px" :disabled="!!q.reponses || envoi" :style="q.reponses?.[0]?.[0] === c ? { borderColor: 'var(--color-af-vert)', opacity: 1 } : undefined" @click="repondre(c)"><MarcheAzmDrapeau :pays="c" />{{ nom(c) }}<MarcheAzmIcone v-if="q.reponses?.[0]?.[0] === c" nom="check" /><MarcheAzmIcone v-else-if="q.reponses && choix === c" nom="x" /></button></div>
          <div v-if="q.reponses" class="s2" role="status"><h3 class="rang serre" :class="{ vert: q.juste }"><MarcheAzmIcone :nom="q.juste ? 'trophy' : 'bulb'" />{{ x(q.juste ? 'jeux.bravo' : 'jeux.presque') }}</h3><p>{{ x('jeux.reponse', { pays: Le(q.reponses[0]![0]), montant: montant(q.reponses[0]![1]) }, nb(q.reponses[0]![0])) }}</p><div class="rang" style="margin-top: .9rem"><NuxtLink class="b p" :to="`/marche-africain/filieres/${q.filiere}`">{{ x('jeux.voir_vend') }}</NuxtLink><small>{{ x('jeux.demain') }}</small></div></div>
          <p v-else class="nt s2">{{ x('jeux.dix_secondes') }}</p></div>
        <div class="gains"><h3>{{ x('jeux.trophees') }}</h3><ul class="lg" style="margin-top: .6rem"><li v-for="[n, k] in TROPHEES" :key="k"><MarcheAzmIcone :nom="bonnes >= n ? 'trophy' : 'lock'" /><div style="flex: 1"><b>{{ x(`jeux.t_${k}`) }}</b><small>{{ x('jeux.n_bonnes', { n }, n) }}</small></div><MarcheAzmIcone v-if="bonnes >= n" nom="check" /></li></ul>
          <p v-if="!userStore.isAuthenticated" class="nt"><button type="button" class="l" @click="redirigerVersConnexion()">{{ x('commun.connexion') }}</button> {{ x('jeux.garder') }}</p><p v-else class="nt">{{ prochain ? x('jeux.encore', { n: prochain[0] - bonnes }, prochain[0] - bonnes) : x('jeux.toutes_gagnees', { n: bonnes }) }}</p></div>
      </section></MarcheAzmPret>
      <MarcheAzmAutres />
      <NuxtLink class="bande claire s" to="/marche-africain/bourses"><span class="rond"><MarcheAzmIcone nom="chart-candle" /></span><div><h3>{{ x('bourses.titre') }}</h3><p class="nt">{{ x('bourses.texte') }}</p></div><MarcheAzmIcone nom="arrow-right" /></NuxtLink>
      <NuxtLink class="bande s2" to="/marche-africain/investir"><span class="rond"><MarcheAzmIcone nom="heart-handshake" /></span><div><h3>{{ x('investir.bande') }}</h3><p>{{ x('investir.bande_t') }}</p></div><MarcheAzmIcone nom="arrow-right" /></NuxtLink>
    </div>
  </div>
</template>
