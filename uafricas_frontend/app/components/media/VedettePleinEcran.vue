<script setup lang="ts">
/**
 * Vedette de la page Télé : occupe toute la surface visible à l'ouverture
 * (FR-002) et démarre d'elle-même le son coupé (FR-003).
 *
 * Le bas de la vedette est laissé au parent (slot `filtres`), qui y monte la
 * barre de filtres : c'est elle qui invite désormais à descendre vers les
 * sections (SC-002).
 */
import type { ProgrammeVedette } from '~/composables/useTelevision'
import { youtubeEmbedUrl } from '~/utils/media'

const props = defineProps<{
  programme: ProgrammeVedette | null
  chargement?: boolean
}>()

const { t } = useI18n()

const sonCoupe = ref(true)
const enPause = ref(false)
const lecteur = ref<{ lire: () => void, pause: () => void } | null>(null)

const basculerSon = () => {
  sonCoupe.value = !sonCoupe.value
}

const basculerLecture = () => {
  enPause.value = !enPause.value
  if (enPause.value) lecteur.value?.pause()
  else lecteur.value?.lire()
}

/**
 * Nos commandes ne sont proposées que pour un lecteur que nous pilotons : un
 * fichier hébergé (balise native) ou une vidéo YouTube (API `postMessage`,
 * l'iframe étant jouée en fond, sans son interface). Pour toute autre source,
 * les contrôles natifs restent affichés : les masquer priverait le visiteur de
 * tout moyen de rétablir le son, que la lecture automatique impose de couper
 * (FR-003).
 */
const estYoutube = computed(() => youtubeEmbedUrl(props.programme?.videoUrl) !== null)
const commandesDisponibles = computed(() =>
  props.programme?.sourceMedia === 'hebergee' || estYoutube.value,
)

/** Voir `SectionChaine.vue` : la page de détail arrive au lot suivant. */
const PAGES_DETAIL_DISPONIBLES = false

const lienDetail = computed(() =>
  PAGES_DETAIL_DISPONIBLES && props.programme?.slug
    ? `/medias/programmes-tele/${props.programme.slug}`
    : null,
)
</script>

<template>
  <!-- `100svh` et non `100vh` : sur mobile, `vh` inclut la barre d'URL et fait
       déborder la vedette sous le pli. La hauteur de la barre supérieure en est
       retranchée : celle-ci est DANS le flux, au-dessus de la vedette. Sans ce
       retrait, l'ensemble mesure un écran plus 89 px, et la vedette est coupée
       en bas de tout ce qui la précède. -->
  <section class="relative h-[calc(100svh-var(--spacing-af-barre))] w-full overflow-hidden bg-black">
    <!-- Le lecteur occupe tout le cadre. Il portait un `top-24` hérité du temps
         où la barre était posée EN SURIMPRESSION : depuis qu'elle occupe sa
         propre hauteur au-dessus, ce décalage n'esquivait plus rien et ouvrait
         une bande vide en haut de la vedette. -->
    <div class="absolute inset-0">
      <MediaLecteurMedia
        v-if="programme"
        ref="lecteur"
        :url="programme.videoUrl"
        type="video"
        :titre="programme.title"
        :poster="programme.banner"
        lecture-auto
        boucle
        :son-coupe="sonCoupe"
        :controles="!commandesDisponibles"
        :couverture="estYoutube"
      />
      <div v-else-if="chargement" class="w-full h-full flex items-center justify-center">
        <div class="animate-spin rounded-full h-12 w-12 border-b-2 border-af-orange" />
      </div>
      <!-- État vide explicite : aucun programme publié à mettre en avant. -->
      <div v-else class="w-full h-full flex flex-col items-center justify-center gap-4 px-6 text-center">
        <font-awesome-icon :icon="['fas', 'tv']" class="text-4xl text-white/50" />
        <p class="text-white/80 text-lg font-semibold">{{ t('media.vedette_plein_ecran.vide') }}</p>
        <p class="text-white/60 text-sm">{{ t('media.vedette_plein_ecran.vide_conseil') }}</p>
      </div>
    </div>

    <!-- Voiles de lisibilité. Le texte est posé en bas à gauche : un dégradé
         latéral l'assoit sans assombrir toute l'image, le dégradé bas fond la
         vedette dans la barre de filtres, le léger voile haut adoucit la jonction
         avec la barre supérieure. -->
    <template v-if="programme">
      <div class="absolute inset-0 bg-linear-to-r from-black/85 via-black/35 to-transparent pointer-events-none" />
      <div class="absolute inset-x-0 bottom-0 h-3/5 bg-linear-to-t from-black via-black/60 to-transparent pointer-events-none" />
      <div class="absolute inset-x-0 top-0 h-28 bg-linear-to-b from-black/60 to-transparent pointer-events-none" />
    </template>

    <!-- Identité du contenu. Le bas est réservé à la barre de filtres : le bloc
         s'arrête au-dessus d'elle. -->
    <div
      v-if="programme"
      class="vedette-identite absolute bottom-40 sm:bottom-36 left-4 sm:left-10 lg:left-14 right-4 max-w-xl text-white"
    >
      <div class="flex flex-wrap items-center gap-2 mb-3">
        <span
          v-if="!programme.estRepli"
          class="inline-flex items-center gap-1.5 rounded-sm bg-af-orange px-2 py-0.5 text-[11px] font-bold uppercase tracking-wider text-white"
        >
          <font-awesome-icon :icon="['fas', 'star']" class="text-[9px]" />
          {{ t('media.vedette_plein_ecran.a_la_une') }}
        </span>
        <span v-if="programme.chaineNom" class="text-xs font-semibold uppercase tracking-[0.18em] text-white/90">
          {{ programme.chaineNom }}
        </span>
        <template v-if="programme.themePhare">
          <span class="h-1 w-1 rounded-full bg-white/50" aria-hidden="true" />
          <span class="text-xs text-white/70">{{ programme.themePhare }}</span>
        </template>
      </div>

      <h1 class="text-2xl sm:text-3xl lg:text-4xl font-semibold leading-tight tracking-tight mb-2 line-clamp-2 drop-shadow-lg">
        {{ programme.title }}
      </h1>
      <p v-if="programme.description" class="text-white/80 text-sm leading-relaxed line-clamp-2 mb-5 max-w-lg">
        {{ programme.description }}
      </p>

      <div class="flex flex-wrap items-center gap-2.5">
        <button
          v-if="commandesDisponibles"
          type="button"
          class="inline-flex items-center gap-2 rounded-md bg-white text-black text-sm font-semibold px-5 py-2.5 hover:bg-white/85 transition-colors focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-af-orange"
          :aria-label="enPause ? t('media.lecteur.reprendre_lecture') : t('media.lecteur.mettre_en_pause')"
          @click="basculerLecture"
        >
          <font-awesome-icon :icon="['fas', enPause ? 'play' : 'pause']" />
          {{ enPause ? t('media.lecteur.reprendre') : t('media.lecteur.pause') }}
        </button>

        <NuxtLink
          v-if="lienDetail"
          :to="lienDetail"
          class="inline-flex items-center gap-2 rounded-md bg-white/20 backdrop-blur-sm text-white text-sm font-semibold px-5 py-2.5 hover:bg-white/30 transition-colors"
        >
          <font-awesome-icon :icon="['fas', 'circle-info']" />
          {{ t('commun.actions.en_savoir_plus') }}
        </NuxtLink>
      </div>
    </div>

    <!-- Son : à droite, à hauteur du bloc d'identité, comme sur les vitrines
         de catalogue. Isolé des boutons d'action, il ne se confond pas avec eux. -->
    <button
      v-if="programme && commandesDisponibles"
      type="button"
      class="absolute bottom-40 sm:bottom-36 right-4 sm:right-10 lg:right-14 inline-flex items-center justify-center h-10 w-10 rounded-full bg-black/30 backdrop-blur-sm text-white ring-1 ring-white/50 hover:bg-white/15 hover:ring-white transition focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-af-orange"
      :aria-label="sonCoupe ? t('media.lecteur.retablir_son') : t('media.lecteur.couper_son')"

      :aria-pressed="!sonCoupe"
      @click="basculerSon"
    >
      <font-awesome-icon :icon="['fas', sonCoupe ? 'volume-xmark' : 'volume-high']" class="text-sm" />
    </button>

    <!-- Bas de vedette : la barre de filtres a remplacé le repère de défilement
         animé (SC-002). Elle signale tout aussi bien qu'il y a du contenu sous
         le pli, et donne en plus une prise pour y entrer. -->
    <div class="absolute inset-x-0 bottom-0 pb-5">
      <slot name="filtres" />
    </div>
  </section>
</template>

<style scoped>
/* Entrée douce du bloc d'identité, une fois la vedette affichée. */
.vedette-identite {
  animation: vedette-entree 0.9s cubic-bezier(0.22, 1, 0.36, 1) both;
  animation-delay: 0.2s;
}

@keyframes vedette-entree {
  from { opacity: 0; transform: translateY(16px); }
  to { opacity: 1; transform: translateY(0); }
}

@media (prefers-reduced-motion: reduce) {
  .vedette-identite { animation: none; }
}
</style>
