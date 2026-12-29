<script setup lang="ts">
/** Une question chiffrée : on place le curseur, puis le travail donne son chiffre. */
import type { DevinetteLibrafrica } from '~/composables/useJeuxLibrafrica'

const props = defineProps<{ questions: DevinetteLibrafrica[] }>()
const { t } = useI18n()
const { formaterNombre } = useFormatLocale()
const { ce, lien } = useLibrafrica()
const { deviner } = useJeuxLibrafrica()
const { messageErreur } = useDepotLibrafrica()
const rang = ref(0)
const d = computed(() => props.questions[rang.value % props.questions.length]!)
const milieu = (q: DevinetteLibrafrica) => { const n = q.min + Math.round((q.max - q.min) / 2 / q.pas) * q.pas; return Math.round(n * 1e6) / 1e6 }
const valeur = ref(0)
const rendu = shallowRef<{ moi: number, reponse: number, proche: boolean, trouve: string | null } | null>(null)
const erreur = ref('')
const enCours = ref(false)
watch(d, (q) => { valeur.value = milieu(q); rendu.value = null; erreur.value = '' }, { immediate: true })
async function valider() {
  const { id } = d.value, moi = Number(valeur.value)
  enCours.value = true
  erreur.value = ''
  try { const r = await deviner(id, moi); if (d.value.id === id) rendu.value = { moi, ...r } }
  catch (e) { erreur.value = messageErreur(e) }
  finally { enCours.value = false }
}
const place = (n: number) => (n - d.value.min) / (d.value.max - d.value.min) * 100
/** L'étiquette reste dans le cadre. */
const bord = (n: number) => Math.min(88, Math.max(12, place(n)))
const nombre = (n: number) => formaterNombre(n, { maximumFractionDigits: 2 })
</script>

<template>
  <div class="grid overflow-hidden rounded-lg border border-af-bordure bg-af-surface md:grid-cols-[250px_minmax(0,1fr)]">
    <div class="bg-af-sable p-5 md:p-7"><NuxtLink :to="lien(d.titre)" tabindex="-1" aria-hidden="true" class="block max-w-[130px] md:max-w-none"><LibrafricaCouverture :titre="d.titre" /></NuxtLink></div>
    <div class="px-5 py-6 md:px-[38px] md:py-[34px]">
      <h3 class="max-w-[22em] font-(family-name:--font-af-titre) text-[23px] leading-tight text-af-chocolat-fonce md:text-[27px]">{{ d.question }}</h3>
      <template v-if="!rendu">
        <p class="mt-5 mb-1 font-(family-name:--font-af-titre) text-[46px] leading-tight text-af-chocolat tabular-nums" aria-hidden="true">{{ nombre(valeur) }} <small class="text-[22px]">{{ d.unite }}</small></p>
        <input v-model.number="valeur" type="range" :min="d.min" :max="d.max" :step="d.pas" class="h-11 w-full accent-af-chocolat" :aria-label="t('librafrica.deviner.votre_reponse')" :aria-valuetext="`${nombre(valeur)} ${d.unite}`">
        <p v-if="erreur" role="alert" class="mt-2 font-semibold text-af-faux">{{ erreur }}</p>
        <button type="button" class="mt-4" :class="BOUTON_PLEIN_LIBRAFRICA" :disabled="enCours" @click="valider">{{ t('librafrica.deviner.valide') }}</button>
      </template>
      <div v-else aria-live="polite">
        <div class="relative mt-[22px] mb-1 h-[74px]" dir="ltr">
          <span class="absolute inset-x-0 top-9 h-1.5 rounded-full bg-af-sable" />
          <span class="absolute top-7 -ms-[11px] size-[22px] rounded-full bg-af-or" :style="{ left: `${place(rendu.moi)}%` }" />
          <span class="absolute top-7 -ms-[11px] size-[22px] rounded-full bg-af-vert" :style="{ left: `${place(rendu.reponse)}%` }" />
          <b class="absolute top-0 -translate-x-1/2 text-[15px] whitespace-nowrap" :style="{ left: `${bord(rendu.moi)}%` }">{{ t('librafrica.deviner.vous', { n: nombre(rendu.moi) }) }}</b>
          <b class="absolute top-[54px] -translate-x-1/2 text-[15px] whitespace-nowrap text-af-vert" :style="{ left: `${bord(rendu.reponse)}%` }">{{ t('librafrica.deviner.le_travail', { n: nombre(rendu.reponse) }) }}</b>
        </div>
        <p class="mt-[18px] text-[19px]"><b>{{ t(rendu.proche ? 'librafrica.deviner.pres' : 'librafrica.deviner.surprise') }}</b> {{ rendu.trouve }}</p>
        <div class="mt-5 flex flex-wrap gap-3"><NuxtLink :to="lien(d.titre)" :class="BOUTON_PLEIN_LIBRAFRICA">{{ t('librafrica.activites.lire_ce', { ce: ce(d.titre) }) }}</NuxtLink><button v-if="questions.length > 1" type="button" :class="BOUTON_LIBRAFRICA" @click="rang++">{{ t('librafrica.deviner.autre') }}</button></div>
      </div>
    </div>
  </div>
</template>
