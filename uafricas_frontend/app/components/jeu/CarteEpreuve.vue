<template>
  <!--
    Deux présentations d'une même épreuve :

      • `immersif` (écran de partie plein écran) : le média d'abord, en grand,
        le minuteur posé dessus ; l'énoncé dessous ; les propositions en grille
        2 × 2 repérées A, B, C, D. Toucher une proposition la SÉLECTIONNE, la
        validation se fait dans la barre d'action de la page, toujours au même
        endroit. Le composant n'affiche alors aucun bouton de validation.

      • par défaut (duel en direct, autres écrans) : la carte d'origine, où
        toucher une proposition l'envoie aussitôt.
  -->
  <article v-if="immersif" class="flex flex-col gap-5">
    <div
      v-if="epreuve.media_type === 'image' && source"
      class="relative overflow-hidden rounded-lg bg-af-bordure"
    >
      <img
        :src="source"
        alt=""
        class="aspect-[4/3] max-h-[46svh] w-full object-contain sm:aspect-[16/10]"
        @error="mediaEnErreur = true"
      >
      <div class="absolute top-3 right-3"><slot name="minuteur" /></div>
    </div>

    <div
      v-else-if="epreuve.media_type === 'audio' && source"
      class="relative flex items-center gap-4 rounded-lg bg-af-encre px-5 py-6 text-white"
    >
      <button
        type="button"
        class="grid size-16 shrink-0 place-items-center rounded-full bg-af-orange text-[22px] text-af-encre transition focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-white"
        :aria-label="enLecture ? 'Mettre l\'extrait en pause' : 'Écouter l\'extrait'"
        @click="basculerLecture"
      >
        <font-awesome-icon :icon="enLecture ? 'fa-solid fa-pause' : 'fa-solid fa-play'" />
      </button>
      <div class="flex min-w-0 flex-1 flex-col gap-2">
        <span class="text-[13px] font-bold tracking-[0.08em] text-white/70 uppercase">Écoutez l'extrait</span>
        <div class="h-1.5 overflow-hidden rounded-full bg-white/20">
          <div class="h-full rounded-full bg-af-orange transition-[width] duration-200" :style="{ width: `${avancement * 100}%` }" />
        </div>
      </div>
      <div class="shrink-0"><slot name="minuteur" /></div>
      <audio
        ref="lecteur"
        :src="source"
        preload="auto"
        class="hidden"
        @play="enLecture = true"
        @pause="enLecture = false"
        @ended="enLecture = false"
        @timeupdate="majAvancement"
        @error="mediaEnErreur = true"
      />
    </div>

    <!-- Quatre regards (feature 026) : quatre photos en tirage 2 × 2, le
         minuteur posé dessus. Une photo qui ne charge pas laisse une case grise :
         le jeu continue avec les trois autres. -->
    <div
      v-else-if="epreuve.type_reponse === 'mot' && epreuve.photos?.length"
      class="relative mx-auto grid w-full grid-cols-2 sm:max-w-[40svh] gap-1.5 rounded-lg border border-af-bordure bg-af-surface p-1.5"
    >
      <div v-for="(photo, i) in epreuve.photos" :key="photo.url" class="aspect-square overflow-hidden rounded-sm bg-af-bordure">
        <img
          v-if="!photosEnErreur.has(i)"
          :src="urlMedia(photo.url) ?? ''"
          :alt="photo.alternative"
          class="size-full object-cover"
          @error="photosEnErreur = new Set([...photosEnErreur, i])"
        >
        <span v-else class="grid size-full place-items-center px-2 text-center text-[13px] text-af-atone">Photo indisponible</span>
      </div>
      <div class="absolute top-3 right-3"><slot name="minuteur" /></div>
    </div>

    <!-- Sans média, le minuteur précède l'énoncé. -->
    <div v-else><slot name="minuteur" /></div>

    <p
      v-if="mediaEnErreur && !verrouillee"
      class="flex flex-wrap items-center gap-3 rounded-lg border border-af-live/30 bg-af-live/5 px-4 py-3 text-[14px]/[1.4] text-af-encre"
    >
      <font-awesome-icon icon="fa-solid fa-circle-exclamation" class="text-af-live" />
      <span class="flex-1">Ce média ne se charge pas.</span>
      <button
        type="button"
        class="font-bold text-af-chocolat underline-offset-2 hover:underline"
        @click="$emit('injouable')"
      >
        Passer cette épreuve
      </button>
    </p>

    <!-- `sansEnonce` : un habitant du Tour le pose dans sa bulle (feature 025). -->
    <h2 v-if="!sansEnonce" class="text-[21px]/[1.25] font-bold text-balance text-af-encre sm:text-[24px]/[1.25]">
      {{ epreuve.enonce }}
    </h2>

    <JeuReponseMot
      v-if="epreuve.type_reponse === 'mot'"
      :key="`mot-${epreuve.id}`"
      ref="reponse"
      sans-bouton
      :reserve="epreuve.propositions"
      :nb-lettres="epreuve.nb_lettres ?? 0"
      :indices="epreuve.indices ?? null"
      :verrouillee="verrouillee"
      :solution="solution"
      :jouee="jouee"
      @repondre="$emit('repondre', $event)"
      @indice="$emit('indice', $event)"
    />
    <JeuReponseCarte
      v-else-if="epreuve.type_reponse === 'carte'"
      :key="`carte-${epreuve.id}`"
      ref="reponse"
      sans-bouton
      :verrouillee="verrouillee"
      :solution="solution"
      :jouee="jouee"
      @repondre="$emit('repondre', $event)"
    />
    <JeuReponsePaysMultiples
      v-else-if="epreuve.type_reponse === 'pays_multiples'"
      :key="`pays-multiples-${epreuve.id}`"
      ref="reponse"
      sans-bouton
      :nb-attendus="epreuve.nb_attendus"
      :verrouillee="verrouillee"
      :solution="solution"
      :jouee="jouee"
      @repondre="$emit('repondre', $event)"
    />
    <JeuReponseChoixMultiples
      v-else-if="epreuve.type_reponse === 'choix_multiples'"
      :key="`choix-multiples-${epreuve.id}`"
      ref="reponse"
      sans-bouton
      :propositions="epreuve.propositions"
      :nb-attendus="epreuve.nb_attendus"
      :verrouillee="verrouillee"
      :solution="solution"
      :jouee="jouee"
      @repondre="$emit('repondre', $event)"
    />
    <JeuReponseOrdre
      v-else-if="epreuve.type_reponse === 'ordre'"
      :key="`ordre-${epreuve.id}`"
      ref="reponse"
      sans-bouton
      :elements="epreuve.propositions"
      :verrouillee="verrouillee"
      :solution="solution"
      :jouee="jouee"
      @repondre="$emit('repondre', $event)"
    />
    <JeuReponsePaires
      v-else-if="epreuve.type_reponse === 'paires'"
      :key="`paires-${epreuve.id}`"
      ref="reponse"
      sans-bouton
      :gauche="epreuve.propositions"
      :droite="epreuve.appariements ?? []"
      :verrouillee="verrouillee"
      :solution="solution"
      :jouee="jouee"
      @repondre="$emit('repondre', $event)"
    />

    <ul v-else class="grid grid-cols-1 gap-3 sm:grid-cols-2" role="list">
      <li v-for="(proposition, i) in epreuve.propositions" :key="proposition.cle">
        <button
          type="button"
          class="flex min-h-16 w-full items-center gap-3 rounded-lg border-2 px-4 py-3 text-left text-[16px]/[1.35] font-semibold transition focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-af-chocolat active:translate-y-px"
          :class="classesTuile(proposition.cle)"
          :disabled="verrouillee"
          :aria-pressed="(bonneCle == null ? selection : choix) === proposition.cle"
          @click="$emit('selectionner', proposition.cle)"
        >
          <kbd
            class="grid size-7 shrink-0 place-items-center rounded-lg border-2 font-af text-[12px] font-bold"
            :class="classesLettre(proposition.cle)"
          >{{ LETTRES[i] }}</kbd>
          <span class="flex-1">{{ proposition.texte }}</span>
          <font-awesome-icon
            v-if="bonneCle === proposition.cle"
            icon="fa-solid fa-circle-check"
            class="text-[20px] text-af-vert"
          />
          <font-awesome-icon
            v-else-if="bonneCle != null && choix === proposition.cle"
            icon="fa-solid fa-circle-xmark"
            class="text-[20px] text-af-live"
          />
        </button>
      </li>
    </ul>
  </article>

  <article v-else class="rounded-lg border border-af-bordure bg-af-surface p-6">
    <h2 class="text-[20px]/[1.4] font-bold text-af-encre">{{ epreuve.enonce }}</h2>

    <!-- Média de l'énoncé. Un média qui ne se charge pas n'est pas compté contre
         le membre : il peut le déclarer, l'épreuve est alors consommée sans rien
         rapporter. -->
    <div v-if="epreuve.media_type && source" class="mt-5">
      <img
        v-if="epreuve.media_type === 'image'"
        :src="source"
        alt=""
        class="mx-auto max-h-64 rounded-lg border border-af-bordure object-contain"
        @error="mediaEnErreur = true"
      >
      <audio
        v-else
        :src="source"
        controls
        preload="auto"
        class="w-full"
        @error="mediaEnErreur = true"
      >
        {{ $t('jeu.carte_epreuve.audio_non_supporte') }}
      </audio>

      <p
        v-if="mediaEnErreur && !verrouillee"
        class="mt-3 flex flex-wrap items-center gap-3 rounded-lg border border-af-live/30 bg-af-live/5 px-4 py-3 text-[14px]/[1.4] text-af-encre"
      >
        <font-awesome-icon icon="fa-solid fa-circle-exclamation" class="text-af-live" />
        <span class="flex-1">{{ $t('jeu.carte_epreuve.media_erreur') }}</span>
        <button
          type="button"
          class="font-bold text-af-chocolat underline-offset-2 hover:underline"
          @click="$emit('injouable')"
        >
          {{ $t('jeu.carte_epreuve.passer') }}
        </button>
      </p>
    </div>

    <!-- Feature 014 : les autres façons de répondre. Chacune envoie une réponse
         complète à la validation, et affiche elle-même sa correction. -->
    <template v-if="epreuve.type_reponse === 'mot'">
      <div v-if="epreuve.photos?.length" class="mt-5 grid grid-cols-2 gap-1.5">
        <img
          v-for="photo in epreuve.photos"
          :key="photo.url"
          :src="urlMedia(photo.url) ?? ''"
          :alt="photo.alternative"
          class="aspect-square w-full rounded-sm bg-af-bordure object-cover"
        >
      </div>
      <JeuReponseMot
        :key="`mot-${epreuve.id}`"
        class="mt-6"
        :reserve="epreuve.propositions"
        :nb-lettres="epreuve.nb_lettres ?? 0"
        :indices="epreuve.indices ?? null"
        :verrouillee="verrouillee"
        :solution="solution"
        :jouee="jouee"
        @repondre="$emit('repondre', $event)"
      />
    </template>
    <JeuReponseCarte
      v-else-if="epreuve.type_reponse === 'carte'"
      :key="`carte-${epreuve.id}`"
      class="mt-6"
      :verrouillee="verrouillee"
      :solution="solution"
      :jouee="jouee"
      @repondre="$emit('repondre', $event)"
    />
    <JeuReponsePaysMultiples
      v-else-if="epreuve.type_reponse === 'pays_multiples'"
      :key="`pays-multiples-${epreuve.id}`"
      class="mt-6"
      :nb-attendus="epreuve.nb_attendus"
      :verrouillee="verrouillee"
      :solution="solution"
      :jouee="jouee"
      @repondre="$emit('repondre', $event)"
    />
    <JeuReponseChoixMultiples
      v-else-if="epreuve.type_reponse === 'choix_multiples'"
      :key="`choix-multiples-${epreuve.id}`"
      class="mt-6"
      :propositions="epreuve.propositions"
      :nb-attendus="epreuve.nb_attendus"
      :verrouillee="verrouillee"
      :solution="solution"
      :jouee="jouee"
      @repondre="$emit('repondre', $event)"
    />
    <JeuReponseOrdre
      v-else-if="epreuve.type_reponse === 'ordre'"
      :key="`ordre-${epreuve.id}`"
      class="mt-6"
      :elements="epreuve.propositions"
      :verrouillee="verrouillee"
      :solution="solution"
      :jouee="jouee"
      @repondre="$emit('repondre', $event)"
    />
    <JeuReponsePaires
      v-else-if="epreuve.type_reponse === 'paires'"
      :key="`paires-${epreuve.id}`"
      class="mt-6"
      :gauche="epreuve.propositions"
      :droite="epreuve.appariements ?? []"
      :verrouillee="verrouillee"
      :solution="solution"
      :jouee="jouee"
      @repondre="$emit('repondre', $event)"
    />

    <ul v-else class="mt-6 flex flex-col gap-3" role="list">
      <li v-for="proposition in epreuve.propositions" :key="proposition.cle">
        <button
          type="button"
          class="flex w-full items-center gap-3 rounded-lg border px-4 py-3 text-start text-[16px]/[1.4] transition focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-af-chocolat"
          :class="classesProposition(proposition.cle)"
          :disabled="verrouillee"
          :aria-pressed="choix === proposition.cle"
          @click="$emit('choisir', proposition.cle)"
        >
          <span class="flex-1">{{ proposition.texte }}</span>
          <font-awesome-icon
            v-if="bonneCle === proposition.cle"
            icon="fa-solid fa-circle-check"
            class="text-af-vert"
          />
          <font-awesome-icon
            v-else-if="bonneCle != null && choix === proposition.cle"
            icon="fa-solid fa-circle-xmark"
            class="text-af-live"
          />
        </button>
      </li>
    </ul>
  </article>
</template>

<script setup lang="ts">
import type { EpreuveServieAPI, ReponseJoueur, SolutionAPI } from '~/composables/useJeu'

/**
 * L'épreuve telle qu'elle se joue. Le composant ne connaît la bonne réponse
 * qu'APRÈS la correction (`bonneCle`) : avant, il n'a rien à cacher, le
 * serveur ne la lui a pas donnée.
 */
const props = defineProps<{
  epreuve: EpreuveServieAPI
  /** Proposition choisie par le membre, une fois envoyée. */
  choix?: number | null
  /** Renseignée par la correction : colore la bonne et la mauvaise. */
  bonneCle?: number | null
  /** Plus aucun clic : réponse en vol, ou correction affichée. */
  verrouillee?: boolean
  /** Carte, ordre, paires : la solution complète, après la correction. */
  solution?: SolutionAPI | null
  /** Carte, ordre, paires : ce qui a été joué, après la correction. */
  jouee?: ReponseJoueur | null
  /** Écran de partie plein écran : média d'abord, sélection puis validation par la page. */
  immersif?: boolean
  /** Mode immersif : proposition sélectionnée, pas encore envoyée. */
  selection?: number | null
  /** L'énoncé est porté ailleurs (bulle d'un habitant du Tour, feature 025). */
  sansEnonce?: boolean
}>()

defineEmits<{
  choisir: [cle: number]
  selectionner: [cle: number]
  repondre: [reponse: ReponseJoueur]
  injouable: []
  /** Quatre regards : le joueur demande un indice ; la page l'achète. */
  indice: [nature: 'lettre' | 'intrus']
}>()

const LETTRES = ['A', 'B', 'C', 'D', 'E', 'F']

const mediaEnErreur = ref(false)
const photosEnErreur = ref(new Set<number>())
watch(() => props.epreuve.id, () => {
  mediaEnErreur.value = false
  photosEnErreur.value = new Set()
  enLecture.value = false
  avancement.value = 0
})

const source = computed(() => urlMedia(props.epreuve.media_url))

// ── Lecteur sonore du mode immersif ────────────────────────────────────────
const lecteur = ref<HTMLAudioElement | null>(null)
const enLecture = ref(false)
const avancement = ref(0)
const basculerLecture = () => {
  const a = lecteur.value
  if (!a) return
  if (a.paused) a.play().catch(() => { mediaEnErreur.value = true })
  else a.pause()
}
const majAvancement = () => {
  const a = lecteur.value
  avancement.value = a && a.duration ? a.currentTime / a.duration : 0
}
// La réponse donnée, l'extrait se tait : la correction prend la parole.
watch(() => props.verrouillee, (v) => { if (v) lecteur.value?.pause() })

// ── Validation portée par la page (carte, ordre, paires) ──────────────────
const reponse = ref<{ valider: () => void, pret: boolean } | null>(null)
defineExpose({
  /** Valide la réponse en cours d'un type carte, ordre, paires ou mot. */
  valider: () => reponse.value?.valider(),
  /** Vrai quand la réponse en cours peut être validée. */
  pret: computed(() => {
    if (props.epreuve.type_reponse === 'choix') return props.selection != null
    return reponse.value?.pret ?? false
  }),
})

const classesProposition = (cle: number) => {
  if (props.bonneCle != null) {
    if (cle === props.bonneCle) return 'border-af-vert bg-af-vert/10 font-bold text-af-encre'
    if (cle === props.choix) return 'border-af-live bg-af-live/5 text-af-encre'
    return 'border-af-bordure text-af-atone'
  }
  if (cle === props.choix) return 'border-af-chocolat bg-af-chocolat/[0.07] font-bold text-af-encre'
  return props.verrouillee
    ? 'border-af-bordure text-af-atone'
    : 'border-af-bordure text-af-encre hover:border-af-chocolat hover:bg-af-chocolat/[0.04]'
}

const classesTuile = (cle: number) => {
  if (props.bonneCle != null) {
    if (cle === props.bonneCle) return 'border-af-vert bg-af-vert/10 text-af-encre'
    if (cle === props.choix) return 'border-af-live bg-af-live/[0.07] text-af-encre'
    return 'border-af-bordure bg-af-surface text-af-atone'
  }
  if (cle === props.selection) return 'border-af-chocolat bg-af-chocolat/[0.08] text-af-encre'
  return props.verrouillee
    ? 'border-af-bordure bg-af-surface text-af-atone'
    : 'border-af-bordure bg-af-surface text-af-encre hover:border-af-chocolat/60'
}

const classesLettre = (cle: number) => {
  if (props.bonneCle != null) {
    if (cle === props.bonneCle) return 'border-af-vert bg-af-vert text-white'
    if (cle === props.choix) return 'border-af-live bg-af-live text-white'
    return 'border-af-bordure text-af-atone-2'
  }
  if (cle === props.selection) return 'border-af-chocolat bg-af-chocolat text-white'
  return 'border-af-bordure text-af-atone'
}
</script>
