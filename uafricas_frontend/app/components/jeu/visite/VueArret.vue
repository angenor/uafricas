<template>
  <!--
    La vue d'un arrêt : panorama 360° ou photo. Un panorama qui ne se charge
    pas (réseau, appareil sans affichage 3D) bascule sur la même image à plat,
    toujours visable : cas limite de la spec.
  -->
  <VisitePanoramaClient
    v-if="arret.nature === 'panorama' && !repli"
    :key="arret.id"
    :source="source"
    :texte-alternatif="arret.texte_alternatif"
    :points="arret.points"
    :vue-u="arret.vue_u"
    :vue-v="arret.vue_v"
    :verrouille="verrouille"
    @viser="(u, v) => $emit('viser', u, v)"
    @erreur="repli = true"
  />
  <JeuVisitePhotoExplorable
    v-else
    :key="`photo-${arret.id}`"
    :source="source"
    :largeur="arret.largeur"
    :hauteur="arret.hauteur"
    :texte-alternatif="arret.texte_alternatif"
    :points="arret.points"
    :verrouille="verrouille"
    @viser="(u, v) => $emit('viser', u, v)"
    @erreur="$emit('illisible')"
  />
</template>

<script setup lang="ts">
import type { ArretCourantAPI } from '~/composables/useVisites'

const props = defineProps<{ arret: ArretCourantAPI, verrouille?: boolean }>()
defineEmits<{ viser: [u: number, v: number], illisible: [] }>()

// La visionneuse 360° ne vit que dans le navigateur (WebGL, import dynamique).
const VisitePanoramaClient = defineAsyncComponent(() => import('~/components/jeu/visite/VisionneusePanorama.vue'))

const repli = ref(false)
watch(() => props.arret.id, () => { repli.value = false })
const source = computed(() => urlMedia(props.arret.media_url) ?? '')
</script>
