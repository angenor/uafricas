<script setup lang="ts">
/** Ce qu'on peut lire, et où. Le serveur ne donne l'adresse d'un fichier que s'il est ouvert. */
import type { FicheLibrafrica } from '~/composables/useLibrafrica'

const props = defineProps<{ fiche: FicheLibrafrica }>()
const { t } = useI18n()
const { fichier } = useLibrafrica()
const lecture = ref(false)
const gardien = computed(() => props.fiche.depot?.split(',')[0] ?? '')
const PRINCIPAL = 'mb-2.5 flex min-h-[52px] w-full items-center justify-center gap-2.5 rounded bg-af-chocolat px-4 text-[18px] font-semibold text-af-surface hover:bg-af-chocolat-fonce'
</script>

<template>
  <aside class="overflow-hidden rounded-lg border border-af-bordure bg-af-surface">
    <h2 class="bg-af-chocolat-fonce px-6 py-[18px] text-[24px] !text-af-surface">{{ t(`librafrica.acces.titre.${fiche.acces}`) }}</h2>
    <div class="px-6 py-5">
      <template v-if="fiche.document">
        <button type="button" :class="PRINCIPAL" @click="lecture = true"><LibrafricaIcone nom="lire" />{{ t('librafrica.acces.lire') }}</button>
        <a v-if="fiche.telechargeable" :href="fichier(fiche.document)" download class="mb-2.5 flex min-h-[52px] w-full items-center justify-center gap-2.5 rounded border border-af-atone-2 px-4 text-[18px] font-semibold hover:border-af-chocolat"><LibrafricaIcone nom="telecharger" />{{ t('commun.actions.telecharger') }}</a>
        <p v-else class="text-af-atone">{{ t('librafrica.acces.lecture_seule') }}</p>
      </template>
      <template v-else-if="fiche.lien">
        <a :href="fiche.lien" target="_blank" rel="noopener noreferrer" :class="PRINCIPAL"><LibrafricaIcone nom="lire" />{{ t(fiche.acces === 'extrait' ? 'librafrica.acces.lire_extrait' : 'librafrica.acces.lire') }}</a>
        <p v-if="fiche.acces === 'extrait'" class="text-af-atone">{{ t('librafrica.acces.extrait_texte', { editeur: fiche.editeur }) }}</p>
        <p v-else-if="gardien" class="text-af-atone">{{ t('librafrica.acces.garde_par', { nom: gardien }) }}</p>
      </template>
      <p v-else class="text-af-atone">{{ t(fiche.editeur ? 'librafrica.acces.papier_editeur' : 'librafrica.acces.papier', { editeur: fiche.editeur ?? '' }) }}</p>
      <p v-if="fiche.auteurs" class="mt-3.5 border-t border-af-bordure pt-3.5 font-semibold">© {{ [fiche.auteurs, fiche.annee].filter(Boolean).join(', ') }}</p>
    </div>
    <CommonPdfViewer v-if="lecture && fiche.document" :url="fichier(fiche.document)" :acces="fiche.telechargeable ? 'Téléchargeable' : 'Lecture'" @close="lecture = false" />
  </aside>
</template>
