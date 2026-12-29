<script setup lang="ts">
import type { FicheLibrafrica } from '~/composables/useLibrafrica'

const ouvert = defineModel<boolean>({ default: false })
const props = defineProps<{ fiche: FicheLibrafrica }>()
const { t } = useI18n()
const { adresse } = useLibrafrica()

const url = computed(() => props.fiche.lien ?? adresse(props.fiche))
const auteur = computed(() => props.fiche.auteurs ?? '')
const reference_ = computed(() => `${[auteur.value, props.fiche.annee && `(${props.fiche.annee})`].filter(Boolean).join(' ')}. ${[props.fiche.titre, props.fiche.depot].filter(Boolean).join('. ')}. ${url.value}`.replace(/^\. /, ''))
const bibtex = computed(() => {
  const net = (x: string) => x.replace(/[{}\\]/g, '')
  return [`@misc{${props.fiche.ref.replace(/[^a-z0-9]/gi, '').toLowerCase()},`, `  author = {${net(auteur.value)}},`, `  title = {${net(props.fiche.titre)}},`, ...(props.fiche.annee ? [`  year = {${props.fiche.annee}},`] : []), `  url = {${url.value}}`, '}'].join('\n')
})
const copie = ref('')
async function copier(cle: string, texte: string) {
  try { await navigator.clipboard.writeText(texte); copie.value = cle } catch { /* le texte reste à sélectionner */ }
}
watch(ouvert, () => { copie.value = '' })
</script>

<template>
  <AfricansModale v-model="ouvert" :titre="t('librafrica.fiche.citer')" ton="chocolat">
    <div class="grid gap-5">
      <div v-for="b in [{ cle: 'reference', texte: reference_, lignes: 4 }, { cle: 'bibtex', texte: bibtex, lignes: 7 }]" :key="b.cle">
        <label class="block font-semibold">{{ t(`librafrica.citer.${b.cle}`) }}<textarea readonly :rows="b.lignes" :value="b.texte" class="mt-1 w-full rounded border border-af-atone-2 bg-af-surface p-3 font-normal" :class="{ 'font-mono text-[14px]': b.cle === 'bibtex' }" dir="ltr" @focus="($event.target as HTMLTextAreaElement).select()" /></label>
        <button type="button" class="mt-1 min-h-11 font-semibold text-af-chocolat underline underline-offset-4" @click="copier(b.cle, b.texte)">{{ t(copie === b.cle ? 'librafrica.citer.copie' : 'commun.actions.copier') }}</button>
      </div>
      <p class="text-af-atone">{{ t('librafrica.citer.relire') }}</p>
    </div>
  </AfricansModale>
</template>
