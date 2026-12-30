<script setup lang="ts">
/** Deux récits qui se ressemblent : chacun dit oui, ou non sans explication. Le contact s'ouvre à deux oui. */
const props = defineProps<{ r: Rapprochement }>()
const emit = defineEmits<{ change: [] }>()
const { x, appel, dire, messageErreur, ecrireA, ouQuand } = useAfroconnect()
const mot = ref('')
const reponse = ref('')
const erreur = ref('')
const enCours = ref(false)
const ami = ref<string | null>(null)
const mutuelle = computed(() => props.r.etat === 'mutuelle' || !!ami.value)
const DEBUTS = ['drole', 'merci', 'simple'] as const
const dire1 = async (oui: boolean) => {
  if (enCours.value) return
  if (oui && props.r.question && !reponse.value.trim()) { erreur.value = x('repondre.sans_reponse'); return }
  enCours.value = true
  erreur.value = ''
  try {
    if (oui) {
      const d = await appel<{ mutuelle: boolean, membre_id: string | null }>('POST', `/correspondances/${props.r.id}/accepter`, { mot: mot.value, reponse: reponse.value })
      dire(x(d.mutuelle ? 'deux.ouvert' : 'deux.attente'))
      if (d.membre_id) ami.value = d.membre_id
    }
    else { await appel('POST', `/correspondances/${props.r.id}/refuser`); dire(x('deux.non_fait')) }
    emit('change')
  }
  catch (e) { erreur.value = messageErreur(e) }
  finally { enCours.value = false; reponse.value = '' }
}
const id = computed(() => props.r.autre?.id ?? ami.value)
</script>

<template>
  <article class="c rap">
    <AfroconnectVisage :avis="r.avis" class="moyen" muet />
    <div class="form">
      <div><h2>{{ x(mutuelle ? 'deux.oui' : 'deux.peut_etre', { nom: r.autre?.prenom ?? r.avis.nom }) }}</h2><p>{{ [r.avis.nom, r.avis.lieu, ouQuand(r.avis)].filter(Boolean).join(', ') }}</p></div>
      <ul v-if="r.criteres.length" class="gar"><li v-for="c in r.criteres" :key="c"><MarcheAzmIcone nom="check" />{{ c }}</li></ul>
      <p v-if="r.mot" class="mots">{{ x('commun.cite', { texte: r.mot }) }}</p>
      <template v-if="mutuelle"><p>{{ x('deux.suite') }}</p><div class="rang"><button v-if="id" type="button" class="b p" @click="ecrireA({ id, prenom: r.autre?.prenom, photo_url: r.autre?.photo_url })">{{ x('commun.ecrire') }}</button></div></template>
      <p v-else-if="r.j_attends" class="av"><MarcheAzmIcone nom="clock" />{{ x('deux.j_attends') }}</p>
      <p v-else-if="['declinee', 'archivee'].includes(r.etat)" class="nt">{{ x('deux.finie') }}</p>
      <form v-else class="form" @submit.prevent="dire1(true)">
        <div v-if="r.question" class="c pale"><h3>{{ x('deux.question') }}</h3><p class="question">{{ r.question }}</p><label class="ch">{{ x('repondre.votre_reponse') }}<input v-model="reponse" autocomplete="off" maxlength="80"></label></div>
        <div class="puces"><button v-for="d in DEBUTS" :key="d" type="button" @click="mot = x(`deux.${d}_t`, { lieu: r.avis.lieu || r.avis.ville || '' })">{{ x(`deux.${d}`) }}</button></div>
        <label class="ch">{{ x('deux.message') }}<textarea v-model="mot" rows="2" maxlength="400" /><small>{{ x('deux.message_t') }}</small></label>
        <p v-if="erreur" class="er" role="alert">{{ erreur }}</p>
        <div class="rang"><button class="b p" :disabled="enCours">{{ x('deux.dire_oui') }}</button><button type="button" class="b" :disabled="enCours" @click="dire1(false)">{{ x('deux.dire_non') }}</button></div>
        <p class="nt">{{ x('deux.discret') }}</p>
      </form>
    </div>
  </article>
</template>
