<script setup lang="ts">
/**
 * Écran de célébration d'une fin de série ou d'étape (feature 020, US3) :
 * griot, score qui défile, étoiles une à une, boutons d'action en slot.
 * Le mouvement n'existe que si l'appareil ne demande pas de réduire les
 * animations ; chiffres et textes restent toujours lisibles.
 */
const props = withDefaults(defineProps<{
  titre: string
  /** Score de jeu gagné, qui défile de 0 à sa valeur. */
  score: number
  /** Étoiles de l'étape ; omis pour une série « Pose le pays ». */
  etoiles?: number | null
  phrase?: string | null
  /**
   * La fin vient d'arriver sous les yeux du joueur : sons, score qui défile,
   * étoiles une à une. Faux pour un bilan rouvert plus tard : tout s'affiche
   * d'emblée, en silence.
   */
  celebrer?: boolean
}>(), {
  etoiles: null,
  phrase: null,
  celebrer: true,
})

const { jouer } = useSonsJeu()

const affiche = ref(0)

onMounted(() => {
  if (props.celebrer) jouer('fin')
  const reduit = window.matchMedia('(prefers-reduced-motion: reduce)').matches
  if (!props.celebrer || reduit || props.score <= 0) {
    affiche.value = props.score
    return
  }
  const debut = performance.now()
  const duree = 900
  const pas = (t: number) => {
    const avance = Math.min(1, (t - debut) / duree)
    affiche.value = Math.round(props.score * avance)
    if (avance < 1) requestAnimationFrame(pas)
  }
  requestAnimationFrame(pas)
})
</script>

<template>
  <section class="flex flex-col items-center gap-4 rounded-[14px] border border-af-bordure bg-af-surface px-5 py-7 text-center">
    <JeuLudiqueGriot humeur="fin" :phrase="props.phrase" :taille="104" />
    <h2 class="text-[24px]/[1.2] font-bold text-af-encre">{{ props.titre }}</h2>
    <JeuLudiqueEtoiles
      v-if="props.etoiles != null"
      :etoiles="props.etoiles"
      :anime="props.celebrer"
      taille="grande"
      @allumee="jouer('etoile')"
    />
    <p class="text-[15px]/[1.4] text-af-corps">
      <span class="text-[28px] font-bold tabular-nums text-af-chocolat">+{{ affiche }}</span>
      au score de jeu
    </p>
    <slot />
    <div class="flex flex-wrap justify-center gap-3">
      <slot name="actions" />
    </div>
  </section>
</template>
