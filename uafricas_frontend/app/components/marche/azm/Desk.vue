<script setup lang="ts">
/** Le desk ZLECAf : une question publique, ou un message que seul le desk lit. */
import type { MembreMarche } from '~/composables/useMarche'

const props = defineProps<{ court?: boolean }>()
interface Reponse { id: string, texte: string, desk: boolean, le: string, auteur: MembreMarche }
interface Question { id: string, texte: string, prive: boolean, le: string, auteur: MembreMarche, mienne: boolean, reponses: Reponse[] }
const { x, appel, dire, rater, formaterDateCourte } = useMarche()
const userStore = useUserStore()
const { redirigerVersConnexion } = useAuth()
const prive = ref(false)
const texte = ref('')
const ouverte = ref('')
const reponse = ref('')
const envoi = ref(false)
const { data, refresh } = useAsyncData('azm-desk', () => appel<{ desk: boolean, questions: Question[] }>('GET', '/desk'), { server: false })
useRelireConnecte(refresh)
const questions = computed(() => (data.value?.questions ?? []).slice(0, props.court ? 3 : 50))
const agir = async (f: () => Promise<unknown>, merci: string) => {
  if (!userStore.isAuthenticated) return redirigerVersConnexion()
  envoi.value = true
  try { await f(); dire(merci); await refresh() }
  catch (e) { rater(e) }
  finally { envoi.value = false }
}
const demander = () => agir(async () => { await appel('POST', '/desk', { texte: texte.value, prive: prive.value }); texte.value = '' }, x(prive.value ? 'desk.envoye' : 'desk.publiee'))
const repondre = (id: string) => agir(async () => { await appel('POST', `/desk/${id}/reponses`, { texte: reponse.value }); reponse.value = '' }, x('desk.repondu'))
</script>

<template>
  <section id="questions" class="c">
    <h2>{{ x('desk.titre') }}</h2>
    <div class="puces"><button type="button" :aria-pressed="!prive" @click="prive = false">{{ x('desk.question') }}</button><button type="button" :aria-pressed="prive" @click="prive = true">{{ x('desk.contacter') }}</button></div>
    <form class="form s2" @submit.prevent="demander">
      <label class="ch">{{ x(prive ? 'desk.message' : 'desk.votre_question') }}<textarea v-model="texte" :rows="prive ? 4 : 2" maxlength="1500" required :placeholder="x('desk.exemple')" /></label>
      <div class="rang"><button class="b p" :disabled="envoi">{{ x(prive ? 'commun.envoyer' : 'desk.demander') }}</button><small>{{ x(prive ? 'desk.prive' : 'desk.public') }}</small></div>
    </form>
    <ul v-if="questions.length" class="lg s2">
      <li v-for="q in questions" :key="q.id" style="display: block">
        <button type="button" class="tout" :aria-expanded="ouverte === q.id" @click="ouverte = ouverte === q.id ? '' : q.id; reponse = ''"><MarcheAzmIcone :nom="q.prive ? 'lock' : 'message'" /><span><b style="overflow-wrap: anywhere">{{ q.texte }}</b><small>{{ q.prive ? `${x('desk.privee')} · ` : '' }}{{ x('desk.reponses', { n: q.reponses.length }, q.reponses.length) }}</small></span></button>
        <div v-if="ouverte === q.id" class="form" style="padding: .75rem 0 .5rem 2.3rem">
          <div v-for="r in q.reponses" :key="r.id" class="bulle"><p>{{ r.texte }}</p><small>{{ r.desk ? x('desk.titre') : r.auteur.nom }} · {{ formaterDateCourte(r.le) }}</small></div>
          <form class="form" @submit.prevent="repondre(q.id)"><label class="ch">{{ x('desk.votre_reponse') }}<textarea v-model="reponse" rows="2" maxlength="1500" required /></label><div><button class="b petit" :disabled="envoi">{{ x('desk.repondre') }}</button></div></form>
        </div>
      </li>
    </ul>
    <p v-else-if="data" class="nt s2">{{ x('desk.aucune') }}</p>
    <NuxtLink v-if="court && (data?.questions.length ?? 0) > 3" class="l" to="/marche-africain/guide#questions">{{ x('commun.tout_voir') }}</NuxtLink>
  </section>
</template>
