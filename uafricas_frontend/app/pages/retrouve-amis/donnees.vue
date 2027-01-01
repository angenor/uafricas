<script setup lang="ts">
/** Vos données : quatre accords, qui voit quoi, emporter, mettre en pause, effacer. */
definePageMeta({ layout: 'afroconnect' })
const { x, appel, rater, dire, compteRequis } = useAfroconnect()
const store = useUserStore()
const route = ref<RouteMembre | null>(null)
const ACCORDS: NomAccord[] = ['croisement', 'amis', 'origine', 'suggestions', 'messages']
const lire = async () => { route.value = await appel<RouteMembre>('GET', '/route').catch(() => null) }
onMounted(() => { watch(() => store.isAuthenticated, (v) => { if (v) lire() }, { immediate: true }) })
const accorder = async (a: NomAccord, e: Event) => {
  const c = e.target as HTMLInputElement
  if (!compteRequis()) { c.checked = false; return }
  try { const r = await appel<Record<NomAccord, boolean>>('PUT', '/accords', { type: a, oui: c.checked }); if (route.value) route.value.accords = r; dire(x(c.checked ? 'donnees.donne' : 'donnees.retire')) }
  catch (er) { c.checked = !c.checked; rater(er) }
}
const copie = ref('')
const vue = ref(false)
const relire = async () => { const d = await appel<object>('GET', '/donnees'); copie.value = JSON.stringify(d, null, 2) }
const voir = async () => { if (!compteRequis()) return; try { await relire(); vue.value = true } catch (e) { rater(e) } }
const emporter = async () => {
  if (!compteRequis()) return
  try {
    await relire()
    const u = URL.createObjectURL(new Blob([copie.value], { type: 'application/json' }))
    Object.assign(document.createElement('a'), { href: u, download: 'mes-donnees-afroconnect.json' }).click()
    setTimeout(() => URL.revokeObjectURL(u), 2000)
  }
  catch (e) { rater(e) }
}
const pause = async () => {
  if (!compteRequis()) return
  try { const v = !route.value?.en_pause; await appel('PUT', '/donnees/pause', { pause: v }); await lire(); dire(x(v ? 'donnees.en_pause' : 'donnees.repris')) }
  catch (e) { rater(e) }
}
const efface = ref(false)
const mot = ref('')
const effacer = async () => {
  try { await appel('DELETE', '/donnees'); efface.value = false; mot.value = ''; await lire(); dire(x('donnees.efface')) }
  catch (e) { rater(e) }
}
const DROITS = [{ cle: 'voir', icone: 'eye', f: voir }, { cle: 'emporter', icone: 'download', f: emporter }, { cle: 'pause', icone: 'eye-off', f: pause }, { cle: 'effacer', icone: 'x', f: () => { if (compteRequis()) efface.value = true } }]
/** vous, un ami accepté, les autres : 1 oui, 0 non, sinon la clé d'un mot. */
const QUI: Array<[string, Array<number | string>]> = [['prenom', [1, 1, 1]], ['commun', [1, 1, 1]], ['amis', [1, 1, 1]], ['reste', [1, 0, 0]], ['nom', [1, 1, 0]], ['vivez', [1, 1, 'groupe']], ['contact', [1, 0, 0]], ['messages', [1, 'votres', 0]]]
useHead({ title: () => `${x('pied.donnees')} | Afroconnect` })
</script>

<template>
  <div class="w s2">
    <div class="tt"><h1>{{ x('donnees.titre') }}</h1><p class="chapo">{{ x('donnees.chapo') }}</p></div>
    <section class="c"><h2>{{ x('donnees.accords') }}</h2><p class="nt">{{ x('donnees.accords_t') }}</p>
      <div class="g g2 s1"><label v-for="a in ACCORDS" :key="a" class="coche accord"><input type="checkbox" role="switch" :checked="route?.accords[a] ?? false" @change="accorder(a, $event)"><span><b>{{ x(`donnees.a_${a}`) }}</b><br>{{ x(`donnees.a_${a}_t`) }}</span></label></div></section>
    <section class="s"><h2 class="tt">{{ x('donnees.qui') }}</h2>
      <div class="c nu tableau" tabindex="0"><table><thead><tr><th scope="col">{{ x('donnees.info') }}</th><th scope="col">{{ x('groupes.vous') }}</th><th scope="col">{{ x('donnees.un_ami') }}</th><th scope="col">{{ x('donnees.autres') }}</th></tr></thead>
        <tbody><tr v-for="[k, v] in QUI" :key="k"><th scope="row">{{ x(`donnees.q_${k}`) }}</th><td v-for="(o, i) in v" :key="i"><span v-if="o === 1" class="vert"><MarcheAzmIcone nom="check" />{{ x('commun.oui') }}</span><span v-else-if="o === 0" class="nt">{{ x('commun.non') }}</span><template v-else>{{ x(`donnees.v_${o}`) }}</template></td></tr></tbody></table></div></section>
    <section class="s"><h2 class="tt">{{ x('donnees.droits') }}</h2>
      <div class="g g4"><button v-for="d in DROITS" :key="d.cle" type="button" class="outil" @click="d.f"><MarcheAzmIcone :nom="d.icone" /><b>{{ x(d.cle === 'pause' && route?.en_pause ? 'donnees.reprendre' : `donnees.${d.cle}`) }}</b><span>{{ x(`donnees.${d.cle}_t`) }}</span></button></div></section>
    <section class="s g g2"><div class="c pale"><h2>{{ x('donnees.figurez') }}</h2><p>{{ x('donnees.figurez_t') }}</p><NuxtLink class="b p s1" to="/a-propos/contact">{{ x('donnees.demander') }}</NuxtLink></div>
      <div class="c"><h2>{{ x('donnees.temps') }}</h2><ul class="gar"><li v-for="i in 5" :key="i"><MarcheAzmIcone nom="check" />{{ x(`donnees.t${i}`) }}</li></ul></div></section>
    <AfroconnectFenetre v-model="vue" :titre="x('donnees.voir')" large><pre class="copie" tabindex="0">{{ copie }}</pre><div class="rang s1"><NuxtLink class="b p" to="/retrouve-amis/route">{{ x('donnees.corriger') }}</NuxtLink><button type="button" class="b" @click="emporter">{{ x('donnees.emporter') }}</button></div></AfroconnectFenetre>
    <AfroconnectFenetre v-model="efface" :titre="x('donnees.effacer_q')"><p>{{ x('donnees.effacer_d') }}</p><form class="form s1" @submit.prevent="effacer"><label class="ch">{{ x('donnees.ecrivez', { mot: x('donnees.mot') }) }}<input v-model="mot" autocomplete="off"></label><div class="rang"><button class="b p" :disabled="mot.trim().toUpperCase() !== x('donnees.mot')">{{ x('donnees.effacer') }}</button><button type="button" class="b" @click="efface = false">{{ x('commun.annuler') }}</button></div></form></AfroconnectFenetre>
  </div>
</template>
