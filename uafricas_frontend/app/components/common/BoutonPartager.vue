<script setup lang="ts">
/**
 * « Partager » pour une fiche publique qui n'a pas de place sur le mur :
 * réseaux sociaux, feuille de partage du téléphone, lien à copier.
 *
 * L'aperçu (titre, image) que montreront WhatsApp ou Facebook vient de
 * `useApercuSocial`, posé par la page : ce bouton ne fait que donner le lien.
 */
const props = withDefaults(defineProps<{
  /** Phrase qui accompagne le lien, par exemple « Le mafé, sur AfricanS ». */
  texte: string
  /** Lien à partager. Par défaut la page courante. */
  url?: string
  libelle?: string
  /** Posé sur un en-tête de nuit (`JeuEnTeteJeu`) : trait et texte blancs. */
  sombre?: boolean
}>(), {
  libelle: 'Partager',
})

const ouvert = ref(false)
</script>

<template>
  <button
    type="button"
    class="inline-flex items-center gap-2 rounded border px-3.5 py-2 text-[14px]/[1.4] font-semibold transition-colors duration-150 ease-out"
    :class="props.sombre
      ? 'border-white/70 text-white hover:bg-white hover:text-[#14131C]'
      : 'border-af-encre text-af-encre hover:bg-af-encre hover:text-af-surface'"
    @click="ouvert = true"
  >
    <font-awesome-icon icon="fa-solid fa-share-nodes" />
    {{ props.libelle }}
  </button>

  <AfricansModalePartage
    :is-open="ouvert"
    titre="Partager"
    :texte-partage="props.texte"
    :url="props.url"
    sans-mur
    @close="ouvert = false"
  >
    Envoyez ce lien à vos proches ou publiez-le sur vos réseaux : ils verront le titre et l'image de la page.
  </AfricansModalePartage>
</template>
