<template>
  <!--
    Zone d'action de l'écran de partie, ancrée en bas.

    Avant la réponse, elle ne porte que « Valider ». Après, elle devient la
    feuille de correction : sa couleur dit le verdict, le griot commente,
    l'explication suit, et « Continuer » prend EXACTEMENT la place de
    « Valider ». Le pouce n'a jamais à chercher le bouton, et la page ne saute
    pas : la correction monte du bas au lieu de s'insérer sous la question.
  -->
  <div
    class="fixed inset-x-0 bottom-0 z-30 border-t transition-colors duration-200"
    :class="ton.fond"
  >
    <div class="mx-auto flex w-full max-w-3xl flex-col gap-3 px-4 pt-4 pb-[max(1rem,env(safe-area-inset-bottom))]">
      <Transition
        enter-active-class="transition duration-250 ease-out"
        enter-from-class="translate-y-4 opacity-0"
        enter-to-class="translate-y-0 opacity-100"
      >
        <section v-if="correction" :key="correction.rang" class="flex flex-col gap-3" aria-live="polite">
          <div class="flex items-center gap-3">
            <img
              :src="`/images/jeu/griot/${humeur}.svg`"
              alt=""
              width="52"
              height="52"
              class="shrink-0 select-none"
              draggable="false"
            >
            <div class="min-w-0 flex-1">
              <p class="flex items-center gap-2 text-[19px]/[1.2] font-bold" :class="ton.texte">
                <font-awesome-icon :icon="ton.icone" />
                {{ ton.titre }}
              </p>
              <p v-if="phrase" class="mt-0.5 text-[14px]/[1.35] text-af-corps">{{ phrase }}</p>
            </div>
            <span
              v-if="correction.score_gagne > 0"
              class="shrink-0 rounded-full bg-af-vert px-3 py-1 text-[15px] font-bold tabular-nums text-white"
            >+{{ correction.score_gagne }}</span>
          </div>

          <div class="max-h-[28svh] overflow-y-auto">
            <p v-if="correction.bon_pays && correction.issue !== 'bonne'" class="text-[15px]/[1.5] text-af-encre">
              Le pays attendu : <strong>{{ correction.bon_pays.nom }}</strong>
            </p>
            <!-- Quatre regards (feature 026) : le mot, et sa traduction s'il
                 vient d'une langue africaine. -->
            <p v-if="correction.mot" class="text-[15px]/[1.5] text-af-encre">
              <span class="font-af-titre text-[18px]">{{ correction.mot }}</span>
              <template v-if="correction.mot_langue">
                — en {{ correction.mot_langue }}, « {{ correction.mot_traduction }} »
              </template>
            </p>
            <p v-if="correction.explication" class="text-[15px]/[1.55] text-af-corps">
              {{ correction.explication }}
            </p>
          </div>

          <!-- Attribution exigée par les licences CC BY / BY-SA. Elle ne vient
               qu'avec la correction : le nom d'un auteur ou d'un fichier dit
               souvent la réponse. -->
          <p v-if="correction.credit_media" class="text-[12px]/[1.4] text-af-atone">
            {{ correction.credit_media }}
            <template v-if="correction.source_media">
              ·
              <a
                :href="correction.source_media"
                target="_blank"
                rel="noopener noreferrer"
                class="underline underline-offset-2 hover:text-af-chocolat"
              >source</a>
            </template>
          </p>
          <p v-if="correction.credits_photos?.length" class="text-[12px]/[1.4] text-af-atone">
            Photos :
            <template v-for="(c, i) in correction.credits_photos" :key="i">
              <span>{{ i + 1 }}. {{ c.credit }}</span>
              <template v-if="c.source">
                (<a
                  :href="c.source"
                  target="_blank"
                  rel="noopener noreferrer"
                  class="underline underline-offset-2 hover:text-af-chocolat"
                >source</a>)</template><template v-if="i < correction.credits_photos.length - 1"> · </template>
            </template>
          </p>

          <div
            v-if="correction.lien || correction.signalable"
            class="flex flex-wrap items-center gap-x-6 gap-y-2"
          >
            <NuxtLink
              v-if="correction.lien"
              :to="correction.lien"
              target="_blank"
              class="inline-flex items-center gap-2 text-[14px]/[1.4] font-bold text-af-chocolat underline-offset-2 hover:underline"
            >
              <font-awesome-icon icon="fa-solid fa-book-open" />
              En savoir plus
            </NuxtLink>
            <JeuSignalerEpreuve
              v-if="correction.signalable"
              :key="correction.epreuve_id"
              :epreuve-id="correction.epreuve_id"
            />
          </div>
        </section>
      </Transition>

      <div class="flex items-center gap-4">
        <p class="hidden flex-1 text-[13px] text-af-atone sm:block">
          <template v-if="!correction && raccourcis">
            <kbd class="rounded border border-af-bordure px-1.5 font-af text-[12px]">1</kbd>–<kbd class="rounded border border-af-bordure px-1.5 font-af text-[12px]">4</kbd>
            pour choisir,
          </template>
          <kbd class="rounded border border-af-bordure px-1.5 font-af text-[12px]">Entrée</kbd>
          pour {{ correction ? 'continuer' : 'valider' }}
        </p>
        <button
          ref="bouton"
          type="button"
          class="h-14 w-full rounded-lg text-[17px] font-bold tracking-[0.01em] transition focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-af-chocolat active:translate-y-px disabled:cursor-not-allowed sm:w-64"
          :class="classesBouton"
          :disabled="envoi || (!correction && !pret)"
          @click="correction ? $emit('continuer') : $emit('valider')"
        >
          <font-awesome-icon v-if="envoi" icon="fa-solid fa-spinner" class="mr-2 animate-spin" />
          {{ libelle }}
        </button>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import type { CorrectionAPI } from '~/composables/useJeu'
import type { HumeurGriot } from '~/components/jeu/ludique/Griot.vue'

const props = defineProps<{
  correction: CorrectionAPI | null
  /** Une réponse est prête à être validée. */
  pret: boolean
  /** Requête en vol. */
  envoi: boolean
  derniere: boolean
  humeur: HumeurGriot
  phrase: string | null
  /** Choix multiple : les touches 1 à 4 choisissent une proposition. */
  raccourcis: boolean
}>()

defineEmits<{ valider: [], continuer: [] }>()

const bouton = ref<HTMLButtonElement | null>(null)
// La correction affichée, le focus passe sur « Continuer » : Entrée enchaîne,
// et un lecteur d'écran annonce le verdict puis le bouton.
watch(() => props.correction?.rang, (rang) => {
  if (rang != null) nextTick(() => bouton.value?.focus())
})

const ton = computed(() => {
  switch (props.correction?.issue) {
    case 'bonne':
      return { titre: 'Bonne réponse', icone: 'fa-solid fa-circle-check', texte: 'text-af-vert', fond: 'border-af-vert/30 bg-[#E6F4E6]' }
    case 'mauvaise':
      return { titre: 'Pas tout à fait', icone: 'fa-solid fa-circle-xmark', texte: 'text-af-live', fond: 'border-af-live/25 bg-[#FDE8E7]' }
    case 'injouable':
      return { titre: 'Épreuve passée, elle ne compte pas', icone: 'fa-solid fa-circle-exclamation', texte: 'text-af-corps', fond: 'border-af-bordure bg-af-surface' }
    case 'sans_reponse':
      return { titre: 'Temps écoulé', icone: 'fa-solid fa-hourglass-half', texte: 'text-af-corps', fond: 'border-af-bordure bg-af-surface' }
    default:
      return { titre: '', icone: '', texte: '', fond: 'border-af-bordure bg-af-fond' }
  }
})

const classesBouton = computed(() => {
  if (!props.correction) {
    return props.pret
      ? 'border-[#7a3510] bg-af-chocolat text-white hover:brightness-110'
      : 'border-af-bordure bg-af-bordure/70 text-af-atone'
  }
  if (props.correction.issue === 'bonne') return 'border-[#11601a] bg-af-vert text-white hover:brightness-110'
  if (props.correction.issue === 'mauvaise') return 'border-[#9a0d0d] bg-af-live text-white hover:brightness-110'
  return 'border-[#7a3510] bg-af-chocolat text-white hover:brightness-110'
})

const libelle = computed(() => {
  if (!props.correction) return 'Valider'
  return props.derniere ? 'Voir le bilan' : 'Continuer'
})
</script>
