<script setup lang="ts">
/** L'auteur écrit une question à deviner et une phrase à traduire. Les deux sont facultatives. */
const props = defineProps<{ livre: string }>()
const emit = defineEmits<{ fait: [] }>()
const { t } = useI18n()
const { lireMesJeux, ecrireMesJeux } = useJeuxLibrafrica()
const { messageErreur } = useDepotLibrafrica()
const pret = ref(false)
const erreur = ref('')
const enCours = ref(false)
const d = reactive({ q: '', u: '', min: '' as number | '', max: '' as number | '', r: '' as number | '' })
const e = reactive({ phrase: '', juste: '', fort: '', cote: '' })
onMounted(async () => {
  try { const j = await lireMesJeux(props.livre); if (j.deviner) Object.assign(d, j.deviner); if (j.en_clair) Object.assign(e, j.en_clair); pret.value = true }
  catch (x) { erreur.value = messageErreur(x) }
})
async function garder() {
  erreur.value = ''
  const devine = Object.values(d).some(x => x !== '') && !!d.q.trim(), clair = Object.values(e).some(x => x.trim())
  if (devine && (d.min === '' || d.max === '' || d.r === '')) { erreur.value = t('librafrica.mes_jeux.manque_nombres'); return }
  enCours.value = true
  try { await ecrireMesJeux(props.livre, { deviner: devine ? { q: d.q, u: d.u, min: Number(d.min), max: Number(d.max), r: Number(d.r) } : null, en_clair: clair ? { ...e } : null }); emit('fait') }
  catch (x) { erreur.value = messageErreur(x) }
  finally { enCours.value = false }
}
const NOMBRES = ['r', 'min', 'max'] as const
const PHRASES = ['phrase', 'juste', 'fort', 'cote'] as const
const H3 = 'font-(family-name:--font-af-titre) text-[24px] leading-tight text-af-chocolat-fonce'
</script>

<template>
  <form novalidate @submit.prevent="garder">
    <template v-if="pret">
      <h3 :class="H3">{{ t('librafrica.activites.nom.deviner') }}</h3>
      <label class="mt-3.5" :class="INTITULE_LIBRAFRICA">{{ t('librafrica.mes_jeux.question') }}<input v-model="d.q" maxlength="220" :class="CHAMP_LIBRAFRICA" :placeholder="t('librafrica.mes_jeux.question_place')"></label>
      <div class="mt-3.5 grid grid-cols-2 items-end gap-3.5">
        <label v-for="k in NOMBRES" :key="k" :class="INTITULE_LIBRAFRICA">{{ t(`librafrica.mes_jeux.${k}`) }}<input v-model="d[k]" type="number" step="any" inputmode="decimal" :class="CHAMP_LIBRAFRICA"></label>
        <label :class="INTITULE_LIBRAFRICA">{{ t('librafrica.mes_jeux.unite') }}<input v-model="d.u" maxlength="40" :class="CHAMP_LIBRAFRICA" :placeholder="t('librafrica.mes_jeux.unite_place')"></label>
      </div>
      <h3 class="mt-8" :class="H3">{{ t('librafrica.activites.nom.clair') }}</h3>
      <label v-for="k in PHRASES" :key="k" class="mt-3.5" :class="INTITULE_LIBRAFRICA">{{ t(`librafrica.mes_jeux.${k}`) }}<textarea v-model="e[k]" rows="2" :maxlength="k === 'phrase' ? 260 : 200" :class="CHAMP_LIBRAFRICA" /></label>
    </template>
    <p v-if="erreur" role="alert" class="mt-4 font-semibold text-af-faux">{{ erreur }}</p>
    <button v-if="pret" class="mt-5" :class="BOUTON_PLEIN_LIBRAFRICA" :disabled="enCours">{{ t('commun.actions.enregistrer') }}</button>
  </form>
</template>
