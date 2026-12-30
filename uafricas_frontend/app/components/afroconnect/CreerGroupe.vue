<script setup lang="ts">
/** Ouvrir un groupe : un lieu, des années, et qui peut entrer. */
const ouverte = defineModel<boolean>({ required: true })
const { x, appel, messageErreur, dire } = useAfroconnect()
const f = reactive({ type: 'ecole', nom: '', ville: '', pays: '', de: '', a: '', entree: 'route' })
const erreur = ref('')
const enCours = ref(false)
const creer = async () => {
  if (enCours.value) return
  enCours.value = true
  erreur.value = ''
  try {
    const r = await appel<{ id: string }>('POST', '/groupes', { type: f.type, nom: f.nom, ville: f.ville, pays: f.pays, annee_debut: f.de ? Number(f.de) || 0 : null, annee_fin: f.a ? Number(f.a) || 0 : null, entree: f.entree })
    ouverte.value = false
    dire(x('groupes.ouvert'))
    await navigateTo(`/retrouve-amis/groupes/${r.id}`)
  }
  catch (e) { erreur.value = messageErreur(e) }
  finally { enCours.value = false }
}
</script>

<template>
  <AfroconnectFenetre v-model="ouverte" :titre="x('groupes.creer')"><form class="form" novalidate @submit.prevent="creer">
    <label class="ch">{{ x('groupes.c_est') }}<select v-model="f.type"><option v-for="t in TYPES_ETAPE.filter(t => t !== 'ville_residence' && t !== 'origine')" :key="t" :value="t">{{ x(`etapes.${t}`) }}</option></select></label>
    <label class="ch">{{ x('groupes.nom') }}<input v-model="f.nom" maxlength="70" :placeholder="x('annoncer.ex_lieu')"></label>
    <div class="g g2"><label class="ch">{{ x('annoncer.ville') }}<input v-model="f.ville" maxlength="80"></label><AfroconnectChoixPays v-model="f.pays" :libelle="x('annoncer.pays')" /></div>
    <div class="g g2"><label class="ch">{{ x('groupes.de') }}<input v-model="f.de" inputmode="numeric" maxlength="4" placeholder="1985"></label><label class="ch">{{ x('groupes.a') }}<input v-model="f.a" inputmode="numeric" maxlength="4" placeholder="1992"></label></div>
    <fieldset><legend>{{ x('groupes.qui') }}</legend><label v-for="e in ['route', 'accord']" :key="e" class="coche"><input v-model="f.entree" type="radio" :value="e"><span>{{ x(`groupes.e_${e}`) }}</span></label></fieldset>
    <p v-if="erreur" class="er" role="alert">{{ erreur }}</p><button class="b p" :disabled="enCours">{{ x('groupes.creer') }}</button>
  </form></AfroconnectFenetre>
</template>
