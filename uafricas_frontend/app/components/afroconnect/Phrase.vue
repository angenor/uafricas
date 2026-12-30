<script setup lang="ts">
import { lirePhrase } from '~/afroconnect/phrase'

/** Raconter sa route en une phrase : elle se dessine pendant qu'on écrit ou qu'on parle. */
const props = defineProps<{ accord: boolean }>()
const ouverte = defineModel<boolean>({ required: true })
const emit = defineEmits<{ fait: [], questions: [] }>()
const { x, appel, dire, messageErreur, nomPays, annees } = useAfroconnect()
const pays = usePaysAfc()
const texte = ref('')
const accord = ref(props.accord)
const erreur = ref('')
const enCours = ref(false)
const etapes = computed(() => lirePhrase(texte.value, pays.value))
const envoyer = async () => {
  erreur.value = !etapes.value.length ? x('phrase.rien') : etapes.value.some(e => !e.pays) ? x('phrase.sans_pays') : etapes.value.some(e => !e.ville) ? x('phrase.sans_ville') : ''
  if (erreur.value || enCours.value) return
  enCours.value = true
  try {
    for (const e of etapes.value) await appel('POST', '/route/etapes', { ...e, accord: e.type === 'origine' ? undefined : accord.value })
    dire(x('phrase.fait', { n: etapes.value.length }, etapes.value.length))
    ouverte.value = false
  }
  catch (e) { erreur.value = messageErreur(e) }
  finally { enCours.value = false; emit('fait') }
}
</script>

<template>
  <AfroconnectFenetre v-model="ouverte" :titre="x('phrase.titre')" large>
    <div class="g postale">
      <div class="lues"><h3 role="status">{{ etapes.length ? x('phrase.reconnues', { n: etapes.length }, etapes.length) : x('phrase.apparait') }}</h3>
        <ol class="lg"><li v-for="(e, i) in etapes" :key="i"><AfroconnectIcone :nom="ICONE_ETAPE[e.type as TypeEtape]" :taille="34" /><span><b>{{ e.ville || nomPays(e.pays) || x('phrase.lieu') }}</b><small>{{ [x(`etapes.${e.type}`), e.nom, annees(e.annee_debut, e.annee_fin)].filter(Boolean).join(', ') }}</small><em v-if="!e.pays">{{ x('phrase.pays') }}</em></span></li></ol></div>
      <form class="form" @submit.prevent="envoyer">
        <label class="ch">{{ x('phrase.aide') }}<textarea v-model="texte" rows="5" maxlength="700" :placeholder="x('phrase.exemple')" /></label>
        <div class="rang"><AfroconnectDictee v-model="texte" :max="700" joint=", " /><button type="button" class="l" @click="texte = x('phrase.exemple')">{{ x('phrase.voir') }}</button></div>
        <label class="coche av"><input v-model="accord" type="checkbox"><span><b>{{ x('route.accord_croisement') }}</b><br>{{ x('route.accord_croisement_t') }}</span></label>
        <p v-if="erreur" class="er" role="alert">{{ erreur }}</p>
        <div class="rang"><button class="b p" :disabled="enCours">{{ x('phrase.dessiner') }}</button><button type="button" class="l" @click="emit('questions')">{{ x('phrase.questions') }}</button></div>
        <p class="nt">{{ x('phrase.voix') }}</p>
      </form>
    </div>
  </AfroconnectFenetre>
</template>
