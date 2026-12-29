<script setup lang="ts">
/** « Poser notre question » : le lieu, le sujet, qui la pose. Avant l'envoi, ce qui en parle déjà. */
import type { CarteLibrafrica } from '~/composables/useLibrafrica'
import type { QuestionLibrafrica } from '~/composables/useQuestionsLibrafrica'

const props = defineProps<{ texte?: string, pays?: string, domaine?: string }>()
const ouvert = defineModel<boolean>({ default: false })
const emit = defineEmits<{ posee: [QuestionLibrafrica] }>()
const { t, locale } = useI18n()
const { classement, nomPays, nommer, nomType, nomLieu } = useLibrafrica()
const { poser, proches } = useQuestionsLibrafrica()
const { messageErreur } = useDepotLibrafrica()
const f = reactive({ pays: '', lieu: '', domaine: '', metier: 'asso', texte: '' })
const erreur = ref('')
const enCours = ref(false)
const deja = shallowRef<CarteLibrafrica[]>([])
const pays = computed(() => (classement.value?.territoires ?? []).map(x => ({ code: x.code, nom: nomPays(x.code) })).sort((a, b) => a.nom.localeCompare(b.nom, locale.value)))
watch(ouvert, (o) => {
  if (!o) return
  Object.assign(f, { pays: props.pays?.toUpperCase() || f.pays, domaine: props.domaine || f.domaine, texte: props.texte ?? '', lieu: '' })
  erreur.value = ''
})
let attente: ReturnType<typeof setTimeout> | undefined
watch(() => [f.texte, f.pays, f.domaine, ouvert.value], () => {
  clearTimeout(attente)
  attente = setTimeout(async () => {
    if (!ouvert.value || !f.pays || f.texte.trim().length < 4) { deja.value = []; return }
    const q = f.texte
    try { const r = await proches(q, f.pays, f.domaine); if (q === f.texte) deja.value = r }
    catch { deja.value = [] }
  }, 350)
})
onBeforeUnmount(() => clearTimeout(attente))
async function envoyer() {
  erreur.value = ''
  enCours.value = true
  try { const q = await poser({ ...f }); ouvert.value = false; emit('posee', q) }
  catch (e) { erreur.value = messageErreur(e) }
  finally { enCours.value = false }
}
</script>

<template>
  <AfricansModale v-model="ouvert" :titre="t('librafrica.questions.poser_titre')" ton="chocolat">
    <form class="grid gap-5" @submit.prevent="envoyer">
      <label :class="INTITULE_LIBRAFRICA">{{ t('librafrica.questions.quoi') }}<textarea v-model="f.texte" rows="2" maxlength="140" required :class="CHAMP_LIBRAFRICA" :placeholder="t('librafrica.questions.pourquoi')" /></label>
      <div class="grid gap-5 sm:grid-cols-2">
        <label :class="INTITULE_LIBRAFRICA">{{ t('librafrica.questions.pays') }}<select v-model="f.pays" required :class="CHAMP_LIBRAFRICA"><option value="" disabled>{{ t('librafrica.pays.choisir') }}</option><option v-for="p in pays" :key="p.code" :value="p.code">{{ p.nom }}</option></select></label>
        <label :class="INTITULE_LIBRAFRICA">{{ t('librafrica.questions.sujet') }}<select v-model="f.domaine" required :class="CHAMP_LIBRAFRICA"><option value="" disabled>{{ t('librafrica.questions.choisir_sujet') }}</option><option v-for="d in classement?.domaines" :key="d.cle" :value="d.cle">{{ nommer('domaines', d.cle) }}</option></select></label>
      </div>
      <label :class="INTITULE_LIBRAFRICA">{{ t('librafrica.questions.lieu') }}<input v-model="f.lieu" maxlength="120" autocomplete="off" :class="CHAMP_LIBRAFRICA"></label>
      <label :class="INTITULE_LIBRAFRICA">{{ t('librafrica.questions.vous_etes') }}<select v-model="f.metier" :class="CHAMP_LIBRAFRICA"><option v-for="m in classement?.metiers" :key="m.cle" :value="m.cle">{{ nommer('metiers', m.cle) }}</option></select></label>
      <div v-if="deja.length" aria-live="polite" class="rounded-lg bg-af-fond p-4">
        <p class="mb-3 font-semibold">{{ t('librafrica.questions.deja', deja.length) }}</p>
        <div class="grid gap-2.5"><LibrafricaPetit v-for="c in deja" :key="c.ref" :titre="c" :texte="[nomType(c), nomLieu(c)].filter(Boolean).join(', ')" /></div>
      </div>
      <p class="text-af-atone">{{ t('librafrica.questions.publique') }}</p>
      <p v-if="erreur" role="alert" class="font-semibold text-af-faux">{{ erreur }}</p>
      <button class="justify-self-start" :class="BOUTON_PLEIN_LIBRAFRICA" :disabled="enCours">{{ t('librafrica.questions.poser') }}</button>
    </form>
  </AfricansModale>
</template>
