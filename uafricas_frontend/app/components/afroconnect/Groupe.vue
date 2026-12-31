<script setup lang="ts">
/** Un groupe dans une grille : le lieu, les années, combien ils sont. */
const props = defineProps<{ g: GroupeAfc }>()
const emit = defineEmits<{ change: [] }>()
const { x, appel, rater, dire, annees } = useAfroconnect()
const enCours = ref(false)
const rejoindre = async () => {
  if (enCours.value) return
  enCours.value = true
  try {
    const r = await appel<{ id: string, etat: string }>('POST', props.g.id ? `/groupes/${props.g.id}/rejoindre` : '/groupes/lieu', { cle: props.g.cle_lieu })
    if (r.etat === 'membre') await navigateTo(`/retrouve-amis/groupes/${r.id}`)
    else { dire(x('groupes.demande')); emit('change') }
  }
  catch (e) { rater(e) }
  finally { enCours.value = false }
}
</script>

<template>
  <article class="lic groupe"><AfroconnectScene :nom="g.cle_lieu ? 'palabre' : DECOR_ETAPE[g.type_lieu]" />
    <div class="co"><small>{{ g.cle_lieu ? x('groupes.du_lieu') : g.est_createur ? x('groupes.le_votre') : g.createur ? x('groupes.cree_par', { nom: g.createur }) : '' }}</small>
      <b><NuxtLink v-if="g.id" class="etire" :to="`/retrouve-amis/groupes/${g.id}`">{{ g.nom }}</NuxtLink><template v-else>{{ g.nom }}</template></b><span>{{ annees(g.annee_debut, g.annee_fin) || x('groupes.epoques') }}</span><span>{{ g.membres ? x('groupes.membres', { n: g.membres }, g.membres) : x('groupes.premier') }}<em v-if="g.non_lus" class="pt">{{ g.non_lus }}</em></span>
      <div class="rang"><NuxtLink v-if="g.mon_etat === 'membre'" class="b p" :to="`/retrouve-amis/groupes/${g.id}`">{{ x('groupes.ouvrir') }}</NuxtLink><span v-else-if="g.mon_etat === 'demande'" class="jeton">{{ x('groupes.attend') }}</span><template v-else><button type="button" class="b p" :disabled="enCours" @click="rejoindre">{{ x('groupes.rejoindre') }}</button><NuxtLink v-if="g.id" class="l" :to="`/retrouve-amis/groupes/${g.id}`">{{ x('groupes.voir') }}</NuxtLink></template></div></div>
  </article>
</template>
