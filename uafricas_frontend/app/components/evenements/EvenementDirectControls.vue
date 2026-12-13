<template>
  <!-- Barre de contrôles du direct (Tailwind v4 pur). Conditionnée au rôle :
       diffuseur (organisateur/intervenant) → micro/caméra/écran ;
       organisateur → clôturer ; spectateur → lever la main ; tous → quitter. -->
  <div class="flex items-center justify-center gap-2 sm:gap-3 px-4 py-3 bg-af-encre border-t border-af-encre">
    <!-- Contrôles diffuseur -->
    <template v-if="estDiffuseur">
      <button
        type="button"
        :disabled="!connected"
        class="flex h-12 w-12 items-center justify-center rounded-full transition-colors disabled:opacity-40"
        :class="microActif ? 'bg-af-encre text-white hover:bg-af-atone' : 'bg-af-faux text-white hover:bg-af-faux'"
        :aria-label="microActif ? t('evenements.direct.controles.couper_micro') : t('evenements.direct.controles.activer_micro')"
        :title="microActif ? t('evenements.direct.controles.couper_micro') : t('evenements.direct.controles.activer_micro')"
        @click="emit('toggle-micro')"
      >
        <font-awesome-icon :icon="['fas', microActif ? 'microphone' : 'microphone-slash']" class="h-5 w-5" />
      </button>
      <button
        type="button"
        :disabled="!connected"
        class="flex h-12 w-12 items-center justify-center rounded-full transition-colors disabled:opacity-40"
        :class="cameraActive ? 'bg-af-encre text-white hover:bg-af-atone' : 'bg-af-faux text-white hover:bg-af-faux'"
        :aria-label="cameraActive ? t('evenements.direct.controles.couper_camera') : t('evenements.direct.controles.activer_camera')"
        :title="cameraActive ? t('evenements.direct.controles.couper_camera') : t('evenements.direct.controles.activer_camera')"
        @click="emit('toggle-camera')"
      >
        <font-awesome-icon :icon="['fas', cameraActive ? 'video' : 'video-slash']" class="h-5 w-5" />
      </button>
      <button
        type="button"
        :disabled="!connected"
        class="hidden h-12 w-12 items-center justify-center rounded-full transition-colors disabled:opacity-40 sm:flex"
        :class="ecranPartage ? 'bg-custom-green text-white hover:brightness-110' : 'bg-af-encre text-white hover:bg-af-atone'"
        :aria-label="ecranPartage ? t('evenements.direct.controles.arreter_ecran') : t('evenements.direct.controles.partager_ecran')"
        :title="ecranPartage ? t('evenements.direct.controles.arreter_ecran') : t('evenements.direct.controles.partager_ecran')"
        @click="emit('toggle-ecran')"
      >
        <font-awesome-icon :icon="['fas', 'display']" class="h-5 w-5" />
      </button>
    </template>

    <!-- Lever la main (spectateur uniquement) -->
    <button
      v-if="role === 'spectateur'"
      type="button"
      :disabled="!connected"
      class="flex items-center gap-2 rounded-full px-4 py-3 text-sm font-medium transition-colors disabled:opacity-40"
      :class="mainLevee ? 'bg-af-or text-white hover:bg-af-chocolat' : 'bg-af-encre text-white hover:bg-af-atone'"
      :aria-label="mainLevee ? t('evenements.direct.controles.baisser_main') : t('evenements.direct.controles.lever_main')"
      @click="emit('lever-main')"
    >
      <font-awesome-icon :icon="['fas', 'hand']" class="h-5 w-5" />
      <span class="hidden sm:inline">{{ mainLevee ? t('evenements.direct.controles.baisser_main') : t('evenements.direct.controles.lever_main') }}</span>
    </button>

    <!-- Insert (picker réactions fourni par le parent) -->
    <slot name="reactions" />

    <!-- Clôturer (organisateur uniquement) -->
    <button
      v-if="role === 'organisateur'"
      type="button"
      class="flex items-center gap-2 rounded-full bg-af-faux px-4 py-3 text-sm font-semibold text-white transition-colors hover:bg-af-faux"
      :aria-label="t('evenements.direct.controles.cloturer_direct')"
      @click="emit('cloturer')"
    >
      <font-awesome-icon :icon="['fas', 'circle-stop']" class="h-5 w-5" />
      <span class="hidden sm:inline">{{ t('evenements.direct.controles.cloturer') }}</span>
    </button>

    <!-- Quitter (tous) -->
    <button
      type="button"
      class="flex items-center gap-2 rounded-full bg-af-encre px-4 py-3 text-sm font-medium text-af-atone-2 transition-colors hover:bg-af-encre"
      :aria-label="t('evenements.direct.controles.quitter_direct')"
      @click="emit('quitter')"
    >
      <font-awesome-icon :icon="['fas', 'right-from-bracket']" class="h-5 w-5" />
      <span class="hidden sm:inline">{{ t('commun.actions.quitter') }}</span>
    </button>
  </div>
</template>

<script setup lang="ts">
import type { RoleDirect } from '~/composables/useEvenements'

const props = defineProps<{
  role: RoleDirect
  microActif: boolean
  cameraActive: boolean
  ecranPartage: boolean
  mainLevee: boolean
  connected: boolean
}>()

const emit = defineEmits<{
  'toggle-micro': []
  'toggle-camera': []
  'toggle-ecran': []
  'lever-main': []
  cloturer: []
  quitter: []
}>()

const { t } = useI18n()

const estDiffuseur = computed(() => props.role === 'organisateur' || props.role === 'intervenant')
</script>
