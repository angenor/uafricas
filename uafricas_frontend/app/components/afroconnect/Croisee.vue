<script setup lang="ts">
/** Une personne passée par les mêmes lieux : prénom, portrait, ce qui est en commun. Rien d'autre de sa route. */
const props = defineProps<{ p: PersonneCroisee, groupes?: GroupeAfc[] }>()
const emit = defineEmits<{ change: [] }>()
const { x, appel, dire, rater, ecrireA } = useAfroconnect()
const { trace } = useCroisees()
const enCours = ref(false)
const r = computed(() => props.p.reperes[0])
const agir = async (f: () => Promise<unknown>, mot?: string) => {
  if (enCours.value) return
  enCours.value = true
  try { await f(); if (mot) dire(x(mot)); emit('change') }
  catch (e) { rater(e) }
  finally { enCours.value = false }
}
const inviter = ref(false)
</script>

<template>
  <article class="c croisee">
    <header><AfroconnectTete :prenom="p.prenom" :photo="p.photo_url" :taille="64" /><div><h3>{{ p.prenom }}</h3><p class="niveau" :data-n="p.niveau"><i /><i /><i />{{ x(`croisees.n${p.niveau}`) }}</p></div>
      <button type="button" class="fermer" :aria-label="x('croisees.pas', { nom: p.prenom })" :title="x('croisees.pas', { nom: p.prenom })" :disabled="enCours" @click="agir(() => appel('POST', `/route/croisees/${p.cle}/ecarter`), 'croisees.ecartee')"><MarcheAzmIcone nom="x" /></button></header>
    <p v-if="r" class="quoi">{{ x(r.etape === 'loisir' ? 'croisees.meme_loisir' : r.etape === 'evenement' ? (r.ville ? 'croisees.meme_evenement' : 'croisees.meme_souvenir') : `croisees.${r.genre}_lieu`) }}</p>
    <p v-else class="quoi">{{ x('croisees.par_amis') }}</p>
    <p v-if="r">{{ trace(p) }}</p>
    <p v-if="p.amis_communs" class="amis-c"><MarcheAzmIcone nom="users" />{{ x('croisees.amis_communs', { n: p.amis_communs }, p.amis_communs) }}</p>
    <ul v-if="p.reperes.length > 1" class="autres"><li v-for="(a, i) in p.reperes.slice(1, 4)" :key="i"><AfroconnectIcone :nom="ICONE_ETAPE[a.etape]" :taille="20" />{{ a.nom || a.ville }}</li></ul>
    <div class="gestes3">
      <button v-if="p.relation === 'ami'" type="button" class="b p plein" @click="ecrireA({ id: p.ami_id!, prenom: p.prenom, photo_url: p.photo_url })">{{ x('commun.ecrire') }}</button>
      <NuxtLink v-else-if="p.relation === 'recue'" class="b p plein" to="/retrouve-amis/liens">{{ x('commun.accepter') }}</NuxtLink>
      <p v-else-if="p.relation === 'envoyee'" class="av"><MarcheAzmIcone nom="check" />{{ x('croisees.envoyee') }}</p>
      <button v-else type="button" class="b p plein" :disabled="enCours" @click="agir(() => appel('POST', `/route/croisees/${p.cle}/bonjour`), 'croisees.bonjour_fait')">{{ x('croisees.ami') }}</button>
      <button v-if="groupes?.length" type="button" class="b plein" :aria-expanded="inviter" @click="inviter = !inviter">{{ x('croisees.inviter') }}</button>
    </div>
    <div v-if="inviter" class="puces"><button v-for="g in groupes" :key="g.id!" type="button" @click="agir(() => appel('POST', `/groupes/${g.id}/inviter`, { cle: p.cle }), 'croisees.invitee')">{{ g.nom }}</button></div>
  </article>
</template>
