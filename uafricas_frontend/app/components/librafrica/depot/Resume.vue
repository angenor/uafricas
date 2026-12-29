<script setup lang="ts">
/** La minute, en trois phrases ou pas du tout. L'outil conseille, il ne bloque jamais. */
import type { ResumeLibrafrica } from '~/composables/useDepotLibrafrica'

defineProps<{ sorte: 'oeuvre' | 'commande' | 'travail' }>()
const resume = defineModel<ResumeLibrafrica>({ required: true })
const { t, locale } = useI18n()
const { classement, nommer } = useLibrafrica()

const savants = shallowRef<Record<string, string>>({})
onMounted(async () => { savants.value = (await import('~/contenus/librafrica/mots-savants.json')).default })
// Le relevé des mots savants est en français : ailleurs, l'outil se tait.
const outil = computed(() => locale.value === 'fr')
const clarte = computed(() => clarteLibrafrica([resume.value.probleme, resume.value.trouve, resume.value.en_faire].filter(Boolean).join('. '), savants.value))
const mot = computed(() => (!clarte.value.score ? 'vide' : clarte.value.score >= 85 ? 'clair' : clarte.value.score >= 60 ? 'presque' : 'savant'))

const ligne = (m: string) => resume.value.metiers.find(x => x.metier === m)
const basculer = (metier: string) => {
  resume.value.metiers = ligne(metier) ? resume.value.metiers.filter(x => x.metier !== metier) : [...resume.value.metiers, { metier, texte: '' }]
}
const PHRASES = ['probleme', 'trouve', 'en_faire'] as const
</script>

<template>
  <label v-for="(k, i) in PHRASES" :key="k" class="mb-[18px]" :class="INTITULE_LIBRAFRICA">{{ t(`librafrica.depot.questions.${sorte}_${i + 1}`) }}<textarea v-model="resume[k]" rows="3" maxlength="260" :class="CHAMP_LIBRAFRICA" /></label>
  <div v-if="outil" class="mb-[22px] rounded-lg border border-af-bordure bg-af-surface px-[18px] py-3.5" aria-live="polite">
    <b class="font-semibold">{{ t(`librafrica.depot.clarte.${mot}`) }}</b>
    <div class="mt-2 h-2 overflow-hidden rounded-full bg-af-bordure"><i class="block h-full bg-af-vert transition-[width] duration-300 motion-reduce:transition-none" :style="{ width: `${clarte.score}%` }" /></div>
    <ul v-if="clarte.savants.length || clarte.longues" class="mt-2 list-disc ps-5">
      <li v-for="m in clarte.savants.slice(0, 4)" :key="m">{{ t('librafrica.depot.clarte.dites', { mot: m, plutot: savants[m] ?? '' }) }}</li>
      <li v-if="clarte.longues">{{ t('librafrica.depot.clarte.longues', { n: clarte.longues }, clarte.longues) }}</li>
    </ul>
  </div>
  <label :class="INTITULE_LIBRAFRICA">{{ t('librafrica.depot.limite') }} <small class="font-af text-[16px]">{{ t('librafrica.depot.limite_aide') }}</small><input v-model="resume.limite" maxlength="260" :class="CHAMP_LIBRAFRICA"></label>
  <h3 class="mt-5 mb-3 font-(family-name:--font-af-titre) text-[21px] text-af-chocolat-fonce">{{ t('librafrica.depot.a_qui') }}</h3>
  <div class="flex flex-wrap gap-2">
    <button v-for="m in classement?.metiers ?? []" :key="m.cle" type="button" class="flex min-h-11 items-center gap-2 rounded-full border border-af-bordure bg-af-surface px-4 py-2 font-semibold hover:border-af-chocolat aria-pressed:border-af-chocolat aria-pressed:bg-af-chocolat aria-pressed:text-af-surface" :aria-pressed="!!ligne(m.cle)" @click="basculer(m.cle)"><LibrafricaIcone :nom="m.cle" class="size-5" />{{ nommer('metiers', m.cle) }}</button>
  </div>
  <label v-for="m in resume.metiers" :key="m.metier" class="mt-4" :class="INTITULE_LIBRAFRICA">{{ nommer('metiers', m.metier) }}<input v-model="m.texte" maxlength="260" :class="CHAMP_LIBRAFRICA" :placeholder="t('librafrica.depot.metier_place')"></label>
</template>
