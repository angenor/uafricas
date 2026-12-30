<script setup lang="ts">
/** Un avis d'Afroconnect dans le fil : ce que c'est, où, quand, et le geste qui aide. */
const props = defineProps<{ avis: AvisCarte }>()
defineEmits<{ partager: [] }>()
const { t } = useI18n()
const { formaterRelatif } = useFormatLocale()
const { x, media, nomLien, ouQuand, parQui, lienAvis } = useAfroconnect()
const photo = computed(() => (props.avis.nature === 'rencontre' ? '' : media(props.avis.photo_moi_url || props.avis.photo_floue_url)))
const GESTE = { recherche: 'fiche.reconnais', merci: 'fiche.sais_qui', rencontre: 'rencontres.moi' } as const
</script>

<template>
  <AfricansCartePublication
    :auteur="{ nom: parQui(avis) }"
    :titre="avis.nature === 'recherche' ? t('amis.carte_fil.titre_recherche', { nom: avis.nom }) : avis.nom"
    :texte="avis.mots ? x('commun.cite', { texte: avis.mots }) : undefined"
    :etiquettes="[nomLien(avis.lien), avis.lieu, ouQuand(avis)].filter((e): e is string => !!e)"
    :images="photo ? [photo] : undefined"
    :partages="avis.compteur_partages"
    :actions="['partager']"
    :quand="t('amis.carte_fil.publie', { quand: formaterRelatif(avis.created_at) })"
    @partager="$emit('partager')"
  >
    <template #actions>
      <NuxtLink :to="lienAvis(avis)" class="inline-flex min-h-11 items-center rounded bg-af-chocolat px-3 text-[14px] font-semibold text-af-surface transition-colors duration-150 hover:bg-af-chocolat-fonce">
        {{ x(GESTE[avis.nature]) }}
      </NuxtLink>
    </template>
  </AfricansCartePublication>
</template>
