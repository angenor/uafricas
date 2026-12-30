<script setup lang="ts">
/** « Je la connais », « J'ai un indice », « C'est moi » : lu par l'auteur de l'avis seulement. */
const props = defineProps<{ avis: AvisFiche, sorte: SorteReponse }>()
const ouverte = defineModel<boolean>({ required: true })
const emit = defineEmits<{ envoye: [sorte: SorteReponse], taguer: [] }>()
const { x, appel, messageErreur } = useAfroconnect()
const COMMENTS = ['contact', 'sait_ou', 'famille', 'croit'] as const
const precision = ref('')
const message = ref('')
const reponse = ref('')
const erreur = ref('')
const enCours = ref(false)
const fait = ref(false)
const auteur = computed(() => props.avis.auteur ?? x('repondre.auteur'))
const moi = computed(() => props.sorte === 'je_suis_cette_personne')
const cle = computed(() => ({ je_suis_cette_personne: 'moi', je_la_connais: 'connais', jai_des_informations: 'indice' })[props.sorte])
const envoyer = async () => {
  if (enCours.value) return
  erreur.value = ''
  if (moi.value && props.avis.a_question && !reponse.value.trim()) { erreur.value = x('repondre.sans_reponse'); return }
  if (!moi.value && !precision.value && !message.value.trim()) { erreur.value = x('repondre.sans_mot'); return }
  enCours.value = true
  try {
    await appel('POST', `/public/${props.avis.slug}/repondre`, { type_reponse: props.sorte, message: message.value, precision: precision.value || null, reponse: reponse.value })
    fait.value = true
    emit('envoye', props.sorte)
  }
  catch (e) { erreur.value = messageErreur(e) }
  finally { enCours.value = false; reponse.value = '' }
}
</script>

<template>
  <AfroconnectFenetre v-model="ouverte" :titre="fait ? x('repondre.merci') : x(`repondre.${cle}_titre`, { nom: auteur })">
    <div v-if="fait" class="centre" role="status">
      <AfroconnectVisage :avis="avis" muet class="moyen" />
      <h3>{{ x(moi ? 'repondre.fait_moi' : 'repondre.fait', { nom: auteur }) }}</h3>
      <p>{{ x(moi ? 'repondre.suite_moi' : 'repondre.suite', { nom: auteur }) }}</p>
      <div class="rang s1"><button v-if="!moi" type="button" class="b p" @click="emit('taguer')">{{ x('repondre.taguer_aussi') }}</button><button type="button" class="b" @click="ouverte = false">{{ x('commun.fermer') }}</button></div>
    </div>
    <form v-else class="form" @submit.prevent="envoyer">
      <template v-if="moi">
        <p v-if="avis.a_question" class="question">{{ avis.question }}</p>
        <label v-if="avis.a_question" class="ch">{{ x('repondre.votre_reponse') }}<input v-model="reponse" autocomplete="off" maxlength="80"></label>
      </template>
      <fieldset v-else-if="sorte === 'je_la_connais'"><legend>{{ x('repondre.comment') }}</legend><div class="puces"><button v-for="c in COMMENTS" :key="c" type="button" :aria-pressed="precision === c" @click="precision = precision === c ? '' : c">{{ x(`repondre.c_${c}`) }}</button></div></fieldset>
      <label class="ch">{{ x('repondre.message', { nom: auteur }) }}<textarea v-model="message" rows="3" maxlength="400" :placeholder="x(`repondre.ex_${cle}`)" /></label>
      <AfroconnectDictee v-model="message" />
      <p class="av"><AfroconnectIcone nom="bouclier" /><span><b>{{ x('repondre.prive', { nom: auteur }) }}</b> {{ x(moi ? 'repondre.prive_moi' : 'repondre.prive_t') }}</span></p>
      <p v-if="erreur" class="er" role="alert">{{ erreur }}</p>
      <button class="b p" :disabled="enCours">{{ x(moi ? 'repondre.repondre' : 'repondre.prevenir', { nom: auteur }) }}</button>
    </form>
  </AfroconnectFenetre>
</template>
