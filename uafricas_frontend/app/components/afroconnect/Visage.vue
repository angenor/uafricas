<script setup lang="ts">
/** Ce qu'on montre d'un avis : la photo (floutée par le serveur, ou « moi, à l'époque »), le portrait dessiné, sinon un décor. */
const props = defineProps<{ avis: Pick<AvisCarte, 'nature' | 'nom' | 'lien' | 'decor' | 'portrait' | 'photo_floue_url' | 'photo_moi_url'>, muet?: boolean }>()
const { x, media, decorDe } = useAfroconnect()
const photo = computed(() => (props.avis.nature === 'rencontre' ? '' : media(props.avis.photo_moi_url || props.avis.photo_floue_url)))
const alt = computed(() => (props.muet ? '' : x('commun.portrait_de', { nom: props.avis.nom })))
</script>

<template>
  <span class="vis">
    <img v-if="photo" :src="photo" :alt="alt" loading="lazy" decoding="async">
    <AfroconnectPortrait v-else-if="avis.portrait && avis.nature !== 'rencontre'" :dessin="avis.portrait" :alt="alt" />
    <AfroconnectScene v-else :nom="decorDe(avis)" />
  </span>
</template>
