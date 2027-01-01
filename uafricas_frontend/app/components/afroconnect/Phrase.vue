<script setup lang="ts">
import { lirePhrase, paysDeVille, VILLES_CONNUES } from '~/afroconnect/phrase'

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
/* Ce que la personne corrige sur une étape l'emporte sur ce que nous avons lu ; l'étape garde sa correction tant que son début ne change pas. */
interface Correction { ville?: string, pays?: string, debut?: string, fin?: string, retiree?: boolean }
const corrections = reactive<Record<string, Correction>>({})
const ouvertes = ref<string[]>([])
const an = (v: string | undefined, lu: number | null) => (v === undefined ? lu : v.trim() ? Number(v) || 0 : null)
const lues = computed(() => {
  const vus: Record<string, number> = {}
  return lirePhrase(texte.value, pays.value).map((e) => {
    const base = `${e.type}:${e.nom}`
    const cle = `${base}:${vus[base] = (vus[base] ?? 0) + 1}`
    const c = corrections[cle] ?? {}
    const ville = c.ville ?? e.ville
    return { cle, retiree: !!c.retiree, incomplete: !e.ville || !e.pays || (e.type === 'evenement' && !e.annee_debut), e: { ...e, ville: ville.trim(), pays: c.pays ?? (e.pays || paysDeVille(ville)), annee_debut: an(c.debut, e.annee_debut), annee_fin: an(c.fin, e.annee_fin) } }
  }).filter(l => !l.retiree)
})
const etapes = computed(() => lues.value.map(l => l.e))
const corriger = (cle: string, c: Correction) => { corrections[cle] = { ...corrections[cle], ...c }; if (!ouvertes.value.includes(cle)) ouvertes.value.push(cle); erreur.value = '' }
watch(texte, () => { erreur.value = '' })
/** Déjà enregistrées : un second essai après une panne ne les ajoute pas deux fois. */
const faites = new Set<string>()
const envoyer = async () => {
  erreur.value = !etapes.value.length ? x('phrase.rien') : etapes.value.some(e => !e.pays) ? x('phrase.sans_pays') : etapes.value.some(e => !e.ville) ? x('phrase.sans_ville') : etapes.value.some(e => e.type === 'evenement' && !e.annee_debut) ? x('phrase.sans_annee') : ''
  if (erreur.value || enCours.value) return
  enCours.value = true
  try {
    for (const e of etapes.value) {
      const cle = JSON.stringify(e)
      if (faites.has(cle)) continue
      await appel('POST', '/route/etapes', { ...e, accord: e.type === 'origine' ? undefined : accord.value })
      faites.add(cle)
    }
    dire(x('phrase.fait', { n: etapes.value.length }, etapes.value.length))
    ouverte.value = false
  }
  catch (e) { erreur.value = messageErreur(e) }
  finally { enCours.value = false; emit('fait') }
}
</script>

<template>
  <AfroconnectFenetre v-model="ouverte" :titre="x('phrase.titre')" large>
    <div class="g postale phrase">
      <div class="lues"><h3 role="status">{{ etapes.length ? x('phrase.reconnues', { n: etapes.length }, etapes.length) : x('phrase.apparait') }}</h3>
        <ol class="lg"><li v-for="l in lues" :key="l.cle"><AfroconnectIcone :nom="ICONE_ETAPE[l.e.type as TypeEtape]" :taille="34" /><span><b>{{ l.e.ville || nomPays(l.e.pays) || x('phrase.lieu') }}</b><small>{{ [x(`etapes.${l.e.type}`), l.e.nom, l.e.ville ? nomPays(l.e.pays) : '', annees(l.e.annee_debut, l.e.annee_fin)].filter(Boolean).join(', ') }}</small>
          <button v-if="!l.incomplete && !ouvertes.includes(l.cle)" type="button" class="l" @click="ouvertes.push(l.cle)">{{ x('commun.modifier') }}</button></span>
          <div v-if="l.incomplete || ouvertes.includes(l.cle)" class="retouche">
            <label class="ch">{{ x('route.ville') }}<input :value="l.e.ville" maxlength="60" list="afc-villes-phrase" autocomplete="off" :aria-invalid="!l.e.ville" @change="corriger(l.cle, { ville: ($event.target as HTMLInputElement).value })"></label>
            <AfroconnectChoixPays :model-value="l.e.pays" :libelle="x('annoncer.pays')" @update:model-value="corriger(l.cle, { pays: $event })" />
            <template v-if="l.e.type !== 'origine'"><label class="ch">{{ x(l.e.type === 'evenement' ? 'route.annee' : l.e.type === 'naissance' ? 'route.ne' : 'route.arrivee') }}<input :value="l.e.annee_debut ?? ''" inputmode="numeric" maxlength="4" @change="corriger(l.cle, { debut: ($event.target as HTMLInputElement).value })"></label>
            <label v-if="l.e.type !== 'evenement'" class="ch">{{ x('route.depart') }}<input :value="l.e.annee_fin ?? ''" inputmode="numeric" maxlength="4" @change="corriger(l.cle, { fin: ($event.target as HTMLInputElement).value })"></label></template>
            <button type="button" class="l" @click="corriger(l.cle, { retiree: true })">{{ x('route.retirer') }}</button>
          </div></li></ol><datalist id="afc-villes-phrase"><option v-for="v in VILLES_CONNUES" :key="v" :value="v" /></datalist></div>
      <form class="form" @submit.prevent="envoyer">
        <label class="ch">{{ x('phrase.aide') }}<small>{{ x('phrase.separez') }}</small><textarea v-model="texte" rows="8" maxlength="1500" :placeholder="x('phrase.exemple')" /></label>
        <div class="rang"><AfroconnectDictee v-model="texte" :max="1500" joint=", " /><button type="button" class="l" @click="texte = x('phrase.exemple')">{{ x('phrase.voir') }}</button></div>
        <label class="coche av"><input v-model="accord" type="checkbox"><span><b>{{ x('route.accord_croisement') }}</b><br>{{ x('route.accord_croisement_t') }}</span></label>
        <p v-if="erreur" class="er" role="alert">{{ erreur }}</p>
        <div class="rang"><button class="b p" :disabled="enCours">{{ x('phrase.dessiner') }}</button><button type="button" class="l" @click="emit('questions')">{{ x('phrase.questions') }}</button></div>
        <p class="nt">{{ x('phrase.voix') }}</p>
      </form>
    </div>
  </AfroconnectFenetre>
</template>
