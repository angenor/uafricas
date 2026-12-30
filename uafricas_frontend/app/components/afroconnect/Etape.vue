<script setup lang="ts">
import { paysDeVille, VILLES_CONNUES } from '~/afroconnect/phrase'

/** Une étape de la route : une question à la fois, une carte postale qui se remplit. L'accord se donne ici, au moment utile. */
export interface SaisieEtape { id?: string, type: TypeEtape, nom?: string, ville?: string, pays?: string, debut?: number | null, fin?: number | null, cache?: boolean }
const props = defineProps<{ depart: SaisieEtape, accords: RouteMembre['accords'] }>()
const ouverte = defineModel<boolean>({ required: true })
const emit = defineEmits<{ fait: [] }>()
const { x, appel, dire, messageErreur, nomPays, annees } = useAfroconnect()
const TYPES = TYPES_ETAPE.filter(t => t !== 'ville_residence' || props.depart.type === 'ville_residence')
const f = reactive({ type: props.depart.type, nom: props.depart.nom && props.depart.nom !== props.depart.ville ? props.depart.nom : '', ville: props.depart.ville ?? '', pays: props.depart.pays ?? '', debut: props.depart.debut ? String(props.depart.debut) : '', fin: props.depart.fin ? String(props.depart.fin) : '', cache: props.depart.cache ?? false })
const genreAccord = computed(() => (f.type === 'origine' ? 'origine' as const : 'croisement' as const))
const accord = ref(props.accords[genreAccord.value])
watch(genreAccord, (g) => { accord.value = props.accords[g] })
const erreur = ref('')
const enCours = ref(false)
const nomme = computed(() => f.type === 'loisir' || f.type === 'evenement')
const un = computed(() => f.type === 'evenement')
watch(() => f.ville, (v) => { const p = paysDeVille(v); if (p) f.pays = p })
const envoyer = async () => {
  if (enCours.value) return
  enCours.value = true
  erreur.value = ''
  try {
    await appel(props.depart.id ? 'PUT' : 'POST', `/route/etapes${props.depart.id ? `/${props.depart.id}` : ''}`, { type: f.type, nom: f.nom, ville: f.ville, pays: f.pays, annee_debut: f.debut ? Number(f.debut) || 0 : null, annee_fin: f.fin ? Number(f.fin) || 0 : null, cache: f.cache, accord: accord.value })
    dire(x(accord.value ? 'route.notee' : 'route.notee_privee'))
    ouverte.value = false
    emit('fait')
  }
  catch (e) { erreur.value = messageErreur(e) }
  finally { enCours.value = false }
}
</script>

<template>
  <AfroconnectFenetre v-model="ouverte" :titre="x(`etapes.${f.type}_q`)" large>
    <div class="g postale">
      <figure><AfroconnectScene :nom="DECOR_ETAPE[f.type]" /><figcaption><b>{{ f.nom || f.ville || x(`etapes.${f.type}`) }}</b><span>{{ [f.nom ? f.ville : '', nomPays(f.pays)].filter(Boolean).join(', ') || x('route.ici') }}</span><em>{{ annees(+f.debut || null, +f.fin || null) }}</em></figcaption><p>{{ x(`etapes.${f.type}_a`) }}</p></figure>
      <form class="form" novalidate @submit.prevent="envoyer">
        <div v-if="!depart.id" class="puces" role="group" :aria-label="x('route.quelle')"><button v-for="t in TYPES" :key="t" type="button" :aria-pressed="f.type === t" @click="f.type = t">{{ x(`etapes.${t}`) }}</button></div>
        <label class="ch">{{ x(`etapes.${f.type}_c`) }}<input v-model="f.nom" maxlength="80" :placeholder="x(`etapes.${f.type}_ex`)"><small v-if="!nomme">{{ x('commun.facultatif') }}</small></label>
        <div class="g g2"><label class="ch">{{ x(f.type === 'origine' ? 'route.village' : 'route.ville') }}<input v-model="f.ville" maxlength="60" list="afc-villes" autocomplete="off" :placeholder="x('route.ex_ville')"></label><datalist id="afc-villes"><option v-for="v in VILLES_CONNUES" :key="v" :value="v" /></datalist><AfroconnectChoixPays v-model="f.pays" :libelle="x('annoncer.pays')" /></div>
        <div v-if="f.type !== 'origine'" class="g g2"><label class="ch">{{ x(un ? 'route.annee' : f.type === 'naissance' ? 'route.ne' : 'route.arrivee') }}<input v-model="f.debut" inputmode="numeric" maxlength="4" placeholder="1986"></label><label v-if="!un" class="ch">{{ x('route.depart') }}<input v-model="f.fin" inputmode="numeric" maxlength="4" placeholder="1992"></label></div>
        <p v-if="f.type !== 'origine' && !un" class="nt">{{ x('route.approx') }}</p>
        <label class="coche av"><input v-model="accord" type="checkbox"><span><b>{{ x(`route.accord_${genreAccord}`) }}</b><br>{{ x(`route.accord_${genreAccord}_t`) }}</span></label>
        <label v-if="depart.id" class="coche"><input v-model="f.cache" type="checkbox"><span>{{ x('route.cacher_t') }}</span></label>
        <p v-if="erreur" class="er" role="alert">{{ erreur }}</p>
        <button class="b p" :disabled="enCours">{{ x(depart.id ? 'annoncer.enregistrer' : 'route.ajouter') }}</button>
      </form>
    </div>
  </AfroconnectFenetre>
</template>
