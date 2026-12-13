<template>
  <!-- Le schéma d'une découverte (feature 028). Le SVG vient du dépôt
       (`/images/jeu/decouvertes/`, contrainte de la base) : il est inséré tel
       quel pour que ses groupes `data-n` puissent changer d'état. Ce qui n'est
       pas encore vu reste éteint, l'étape courante passe à l'accent, les
       étapes passées restent à l'encre. -->
  <figure class="schema-decouverte flex flex-col items-center" :class="{ apercu }">
    <div
      v-if="contenu"
      ref="cadre"
      class="w-full"
      role="img"
      :aria-label="description"
      v-html="contenu"
    />
    <div v-else-if="erreur" class="grid aspect-[400/260] w-full place-items-center rounded border border-dashed border-af-bordure text-[14px] text-af-atone">
      Schéma indisponible
    </div>
    <div v-else class="aspect-[400/260] w-full animate-pulse rounded bg-af-bordure/40" aria-hidden="true" />
  </figure>
</template>

<script setup lang="ts">
const props = withDefaults(defineProps<{
  /** `/images/jeu/decouvertes/<slug>.svg` */
  src: string
  /** Étape courante (à partir de 1). `0` : tout est montré (vignette de l'atelier). */
  etape?: number
  /** Description textuelle de l'état montré (lecteur d'écran). */
  description: string
  /** Vignette de l'atelier : traits plus fins, aucun accent. */
  apercu?: boolean
}>(), { etape: 0, apercu: false })

const contenu = ref<string | null>(null)
const erreur = ref(false)
const cadre = ref<HTMLElement | null>(null)

// Seuls les fichiers du dépôt sont insérés : la base l'impose déjà
// (`ck_decouverte_schema`), le composant le revérifie.
const sur = (s: string) => /^\/images\/jeu\/decouvertes\/[a-z0-9-]+\.svg$/.test(s)

const charger = async () => {
  erreur.value = false
  contenu.value = null
  if (!sur(props.src)) {
    erreur.value = true
    return
  }
  try {
    const texte = await $fetch<string>(props.src, { responseType: 'text' })
    contenu.value = texte.trim().startsWith('<svg') ? texte : null
    erreur.value = contenu.value == null
  }
  catch {
    erreur.value = true
  }
}

const appliquer = () => {
  const racine = cadre.value
  if (!racine) return
  for (const groupe of racine.querySelectorAll<SVGGElement>('[data-n]')) {
    const n = Number(groupe.dataset.n)
    const montre = props.etape === 0 || n <= props.etape
    groupe.classList.toggle('vu', montre)
    groupe.classList.toggle('courant', props.etape > 0 && n === props.etape)
  }
}

onMounted(charger)
watch(() => props.src, charger)
watch([contenu, () => props.etape], () => nextTick(appliquer))
</script>

<style scoped>
.schema-decouverte :deep(svg) {
  display: block;
  width: 100%;
  height: auto;
}
.schema-decouverte :deep(.t) {
  fill: none;
  stroke: var(--color-af-encre);
  stroke-width: 2;
  stroke-linecap: round;
  stroke-linejoin: round;
}
.schema-decouverte :deep(.f) {
  fill: var(--color-af-surface);
}
/* Niveaux de gris d'une image calculée (scanner) : l'opacité porte la nuance. */
.schema-decouverte :deep(.g) {
  fill: var(--color-af-encre);
  stroke: none;
}
.schema-decouverte :deep(.a) {
  fill: none;
  stroke: var(--color-af-chocolat);
  stroke-width: 2.5;
  stroke-linecap: round;
}
.schema-decouverte :deep(rect.a.t),
.schema-decouverte :deep(rect.a) {
  fill: color-mix(in srgb, var(--color-af-chocolat) 18%, transparent);
}
.schema-decouverte :deep(.p) {
  fill: none;
  stroke: var(--color-af-atone);
  stroke-width: 1.5;
  stroke-dasharray: 4 4;
}
.schema-decouverte :deep(.x) {
  fill: var(--color-af-corps);
  stroke: none;
  font-family: var(--font-af-carnet, sans-serif);
  font-size: 13px;
}
.schema-decouverte :deep(.x.a) {
  fill: var(--color-af-chocolat);
}
/* États : éteint tant que non vu, l'étape courante ressort. */
.schema-decouverte :deep([data-n]) {
  opacity: 0;
  transition: opacity 250ms ease-out;
}
.schema-decouverte :deep([data-n].vu) {
  opacity: 1;
}
/* L'étape courante passe à l'accent ; les étapes vues restent à l'encre. */
.schema-decouverte:not(.apercu) :deep([data-n].courant .t) {
  stroke: var(--color-af-chocolat);
  stroke-width: 2.5;
}
.schema-decouverte.apercu :deep(.a) {
  stroke: var(--color-af-encre);
}
@media (prefers-reduced-motion: reduce) {
  .schema-decouverte :deep([data-n]) {
    transition: none;
  }
}
</style>
