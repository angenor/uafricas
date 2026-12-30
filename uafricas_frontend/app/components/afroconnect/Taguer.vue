<script setup lang="ts">
import type { AmiAPI } from '~/composables/useAmis'

/** « Taguer un ami » : l'avis part dans sa messagerie, son nom ne paraît nulle part. */
const props = defineProps<{ avis: AvisCarte }>()
const ouverte = defineModel<boolean>({ required: true })
const emit = defineEmits<{ envoye: [n: number], ailleurs: [] }>()
const { x, appel, dire, rater, ouQuand, parQui } = useAfroconnect()
const { listerAmis } = useAmis()
const amis = ref<AmiAPI[] | null>(null)
const q = ref('')
const choisis = ref<string[]>([])
const mot = ref(x(`taguer.mot_${props.avis.nature}`, { nom: props.avis.surnom || props.avis.nom, ou: [props.avis.lieu, ouQuand(props.avis)].filter(Boolean).join(', '), par: parQui(props.avis) }))
const enCours = ref(false)
onMounted(async () => { amis.value = await listerAmis() })
const plat = (s: string) => s.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase()
const vus = computed(() => (amis.value ?? []).map(a => a.utilisateur).filter(a => plat(`${a.prenom} ${a.nom}`).includes(plat(q.value.replace('@', '').trim()))).slice(0, 30))
const basculer = (id: string) => { choisis.value = choisis.value.includes(id) ? choisis.value.filter(i => i !== id) : [...choisis.value, id] }
const envoyer = async () => {
  if (enCours.value) return
  enCours.value = true
  const faits: string[] = []
  try {
    for (const ami_id of choisis.value) { await appel('POST', `/public/${props.avis.slug}/taguer`, { ami_id, mot: mot.value }); faits.push(ami_id) }
    dire(x('taguer.fait', { n: faits.length }, faits.length))
    ouverte.value = false
  }
  catch (e) { rater(e); choisis.value = choisis.value.filter(i => !faits.includes(i)) }
  finally { enCours.value = false; if (faits.length) emit('envoye', faits.length) }
}
</script>

<template>
  <AfroconnectFenetre v-model="ouverte" :titre="x('taguer.titre')">
    <div class="rappel"><AfroconnectVisage :avis="avis" muet /><p><b>{{ x(avis.nature === 'rencontre' ? 'taguer.qui_etait_la' : 'taguer.qui_connait') }}</b><small>{{ avis.nom }}, {{ ouQuand(avis) }}</small></p></div>
    <template v-if="amis?.length">
      <label class="ch s1">{{ x('taguer.chercher') }}<input v-model="q" type="search" autocomplete="off" :placeholder="x('taguer.exemple')"></label>
      <div class="amis" role="group" :aria-label="x('taguer.vos_amis')">
        <button v-for="a in vus" :key="a.id" type="button" :aria-pressed="choisis.includes(a.id)" @click="basculer(a.id)"><AfroconnectTete :prenom="a.prenom" :photo="a.photoUrl" /><span>{{ a.prenom }} {{ a.nom }}</span></button>
        <p v-if="!vus.length" class="nt">{{ x('taguer.personne') }}</p>
      </div>
      <label class="ch s1">{{ x('taguer.mot') }}<textarea v-model="mot" rows="2" maxlength="300" /></label>
      <button type="button" class="b p plein s1" :disabled="!choisis.length || enCours" @click="envoyer">{{ choisis.length ? x('taguer.envoyer', { n: choisis.length }, choisis.length) : x('taguer.choisir') }}</button>
    </template>
    <p v-else-if="amis" class="vide s1">{{ x('taguer.sans_ami') }}</p>
    <p v-else class="nt s1" role="status">{{ x('commun.chargement') }}</p>
    <button type="button" class="b plein s1" @click="emit('ailleurs')">{{ x('taguer.pas_membre') }}</button>
    <p class="nt s1">{{ x('taguer.discret') }}</p>
  </AfroconnectFenetre>
</template>
