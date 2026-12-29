<script setup lang="ts">
/** « Annoncer mon projet » : qui, où, avec qui, quand. */
const props = defineProps<{ projet: string, pays: string }>()
const emit = defineEmits<{ faite: [] }>()
const { t, locale } = useI18n()
const { nomPays } = useLibrafrica()
const { annoncer } = useProjetsLibrafrica()
const { messageErreur } = useDepotLibrafrica()
const qui = ref('')
const pays = ref(props.pays)
const associes = ref<string[]>([])
const autre = ref('')
watch(autre, (code) => {
  if (!code) return
  if (code !== pays.value && !associes.value.includes(code) && associes.value.length < 10) associes.value.push(code)
  nextTick(() => { autre.value = '' })
})
const maintenant = new Date()
const mois = ref('')
const annee = ref(String(maintenant.getFullYear()))
const MOIS = computed(() => Array.from({ length: 12 }, (_, i) => ({ v: String(i + 1).padStart(2, '0'), nom: new Intl.DateTimeFormat(locale.value === 'en' ? 'en' : 'fr', { month: 'long' }).format(new Date(2026, i, 15)) })))
const erreur = ref('')
const enCours = ref(false)
async function envoyer() {
  erreur.value = !qui.value.trim() ? t('librafrica.projets.manque_qui') : !pays.value ? t('librafrica.projets.manque_pays') : !mois.value ? t('librafrica.projets.manque_mois') : ''
  if (erreur.value) return
  enCours.value = true
  try { await annoncer({ qui: qui.value, projet: props.projet, pays: pays.value, associes: associes.value.filter(x => x !== pays.value), mois: `${annee.value}-${mois.value}` }); emit('faite') }
  catch (e) { erreur.value = messageErreur(e) }
  finally { enCours.value = false }
}
</script>

<template>
  <form novalidate @submit.prevent="envoyer">
    <label :class="INTITULE_LIBRAFRICA">{{ t('librafrica.projets.qui_etes') }}<input v-model="qui" maxlength="120" autocomplete="organization" :class="CHAMP_LIBRAFRICA" :placeholder="t('librafrica.projets.qui_place')"></label>
    <div class="mt-5"><span class="mb-2" :class="INTITULE_LIBRAFRICA">{{ t('librafrica.projets.pays') }}</span><LibrafricaChoixPays v-model="pays" obligatoire /></div>
    <div class="mt-5"><span class="mb-2" :class="INTITULE_LIBRAFRICA">{{ t('librafrica.projets.avec') }}</span>
      <LibrafricaChoixPays v-model="autre" obligatoire />
      <ul v-if="associes.length" class="mt-2.5 flex flex-wrap gap-2"><li v-for="c in associes" :key="c"><button type="button" class="inline-flex min-h-11 items-center gap-2 rounded-full bg-af-sable px-4 font-semibold hover:text-af-chocolat" :aria-label="t('librafrica.projets.oter', { pays: nomPays(c) })" @click="associes = associes.filter(x => x !== c)">{{ nomPays(c) }}<LibrafricaIcone nom="fermer" class="size-4" /></button></li></ul>
    </div>
    <fieldset class="mt-5"><legend :class="INTITULE_LIBRAFRICA">{{ t('librafrica.projets.quand') }}</legend>
      <div class="grid grid-cols-2 gap-3">
        <select v-model="mois" :class="CHAMP_LIBRAFRICA" :aria-label="t('librafrica.projets.mois')"><option value="" disabled>{{ t('librafrica.projets.mois') }}</option><option v-for="m in MOIS" :key="m.v" :value="m.v">{{ m.nom }}</option></select>
        <select v-model="annee" :class="CHAMP_LIBRAFRICA" :aria-label="t('librafrica.projets.annee')"><option v-for="n in 10" :key="n" :value="String(maintenant.getFullYear() + n - 1)">{{ maintenant.getFullYear() + n - 1 }}</option></select>
      </div>
    </fieldset>
    <p class="mt-4 text-af-atone">{{ t('librafrica.projets.public') }}</p>
    <p v-if="erreur" role="alert" class="mt-3 font-semibold text-af-faux">{{ erreur }}</p>
    <button class="mt-5" :class="BOUTON_PLEIN_LIBRAFRICA" :disabled="enCours">{{ t('librafrica.projets.publier') }}</button>
  </form>
</template>
