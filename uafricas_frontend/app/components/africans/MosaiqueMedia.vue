<template>
  <!-- Une image : pleine largeur, ratio 16/10.
       Trois et plus : une grande à gauche, deux empilées à droite. Au-delà de
       trois, la troisième vignette porte le compte restant, la maquette ne
       montre jamais plus de trois pavés, et en ajouter casserait la hauteur
       constante de la carte dans le fil. Un clic ouvre la photo en grand,
       avec les animaux de la carte pour réagir sans la refermer. -->
  <div v-if="images.length === 1" class="aspect-[16/10] w-full overflow-hidden bg-af-bordure">
    <button type="button" :class="PAVE" :aria-label="t('accueil.visionneuse.agrandir')" @click="ouvrir(0)">
      <img :src="images[0]" :alt="altDe(0)" class="size-full object-cover" />
    </button>
  </div>

  <div v-else-if="images.length === 2" class="grid aspect-[16/10] grid-cols-2 gap-1 overflow-hidden bg-af-bordure">
    <button v-for="(src, i) in images" :key="i" type="button" :class="PAVE" :aria-label="t('accueil.visionneuse.agrandir')" @click="ouvrir(i)">
      <img :src="src" :alt="altDe(i)" class="size-full object-cover" />
    </button>
  </div>

  <div v-else-if="images.length > 2" class="grid aspect-[16/10] grid-cols-2 grid-rows-2 gap-1 overflow-hidden bg-af-bordure">
    <button type="button" :class="[PAVE, 'row-span-2']" :aria-label="t('accueil.visionneuse.agrandir')" @click="ouvrir(0)">
      <img :src="images[0]" :alt="altDe(0)" class="size-full object-cover" />
    </button>
    <button type="button" :class="PAVE" :aria-label="t('accueil.visionneuse.agrandir')" @click="ouvrir(1)">
      <img :src="images[1]" :alt="altDe(1)" class="size-full object-cover" />
    </button>
    <button type="button" :class="[PAVE, 'relative']" :aria-label="t('accueil.visionneuse.agrandir')" @click="ouvrir(2)">
      <img :src="images[2]" :alt="altDe(2)" class="size-full object-cover" />
      <span
        v-if="images.length > 3"
        class="absolute inset-0 grid place-items-center bg-black/65 text-[20px]/[1.4] font-bold text-white"
      >
        +{{ images.length - 3 }}
      </span>
    </button>
  </div>

  <FilVisionneusePhotos v-model="index" :images="images" :alts="images.map((_, i) => altDe(i))" />
</template>

<script setup lang="ts">
const props = withDefaults(defineProps<{
  images: string[]
  /** Une description par image (publication libre) ; prend le pas sur `alt`. */
  alts?: (string | null)[]
  /**
   * Texte alternatif. Vide par défaut : ces images illustrent une publication
   * dont le texte est juste au-dessus. Un alt répétant ce texte le ferait lire
   * deux fois par un lecteur d'écran ; l'appelant ne le renseigne que si
   * l'image porte une information que le texte ne donne pas.
   */
  alt?: string
}>(), { alt: '' })

const { t } = useI18n()
const PAVE = 'block size-full cursor-zoom-in overflow-hidden focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-af-chocolat'

/** Photo ouverte en grand ; `null` = visionneuse fermée. */
const index = ref<number | null>(null)
const ouvrir = (i: number) => { index.value = i }

const altDe = (i: number) => props.alts?.[i] || props.alt
</script>
