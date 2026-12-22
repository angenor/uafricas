<template>
  <!-- Lecteur d'un lien vidéo. Rien n'est chargé chez le réseau avant
       « Lecture » (note, partie 5) : ni lecteur, ni vignette. -->
  <div>
    <div
      class="relative w-full overflow-hidden bg-af-encre"
      :class="lien.vertical ? 'mx-auto aspect-[9/16] max-h-[560px] max-w-[315px]' : 'aspect-video'"
    >
      <iframe
        v-if="joue && adresse"
        :src="adresse"
        :title="t('accueil.lecteur.titre', { reseau: nom })"
        class="absolute inset-0 size-full border-0"
        allow="autoplay; encrypted-media; picture-in-picture; fullscreen"
        allowfullscreen
        referrerpolicy="strict-origin-when-cross-origin"
      />
      <button
        v-else
        type="button"
        class="absolute inset-0 flex flex-col items-center justify-center gap-3 text-white focus-visible:outline-2 focus-visible:-outline-offset-4 focus-visible:outline-white"
        :aria-label="adresse ? t('accueil.lecteur.lire', { reseau: nom }) : t('accueil.lecteur.voir_sur', { reseau: nom })"
        @click="lire"
      >
        <span class="grid size-16 place-items-center rounded-full border-2 border-white">
          <font-awesome-icon :icon="adresse ? 'fa-solid fa-play' : 'fa-solid fa-arrow-up-right-from-square'" class="text-2xl" :class="adresse ? 'ms-1' : ''" />
        </span>
        <span class="text-[16px]/[1.4] font-semibold">{{ nom }}</span>
      </button>
    </div>
    <p class="flex flex-wrap items-center gap-x-4 gap-y-1 px-4 py-2 text-[12px]/[1.4] text-af-atone">
      <span v-if="!adresse">{{ t('accueil.lecteur.se_regarde', { reseau: nom }) }}</span>
      <span v-else-if="!joue">{{ t('accueil.lecteur.aucune_donnee', { reseau: nom }) }}</span>
      <a :href="lien.url" target="_blank" rel="noopener noreferrer" class="ms-auto font-semibold text-af-chocolat hover:underline">
        {{ t('accueil.lecteur.ouvrir', { reseau: nom }) }}
      </a>
    </p>
  </div>
</template>

<script setup lang="ts">
import { NOMS_RESEAUX, adresseLecteur, type LienVideo } from '~/utils/liensVideo'

const props = defineProps<{ lien: LienVideo }>()
const { t } = useI18n()

const joue = ref(false)
const nom = computed(() => NOMS_RESEAUX[props.lien.reseau])
const adresse = computed(() => adresseLecteur(props.lien))

watch(() => props.lien.url, () => { joue.value = false })

function lire() {
  if (adresse.value) joue.value = true
  else window.open(props.lien.url, '_blank', 'noopener')
}
</script>
