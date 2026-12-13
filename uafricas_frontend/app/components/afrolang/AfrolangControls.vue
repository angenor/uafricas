<template>
  <div class="bg-af-encre border-t border-af-encre px-4 py-3">
    <div class="flex items-center justify-center gap-2 sm:gap-3">
      <!-- Micro -->
      <button
        class="w-12 h-12 rounded-full flex items-center justify-center transition-all"
        :class="microActif
          ? 'bg-af-encre hover:bg-af-encre text-white'
          : 'bg-af-faux hover:bg-af-faux text-white'"
        :disabled="!connected"
        :title="microActif ? $t('afrolang.seance.controles.couper_micro') : $t('afrolang.seance.controles.activer_micro')"
        @click="$emit('toggleMicro')"
      >
        <font-awesome-icon
          :icon="['fas', microActif ? 'volume-up' : 'volume-mute']"
          class="w-5 h-5"
        />
      </button>

      <!-- Camera -->
      <button
        class="w-12 h-12 rounded-full flex items-center justify-center transition-all"
        :class="cameraActive
          ? 'bg-af-encre hover:bg-af-encre text-white'
          : 'bg-af-faux hover:bg-af-faux text-white'"
        :disabled="!connected"
        :title="cameraActive ? $t('afrolang.seance.controles.couper_camera') : $t('afrolang.seance.controles.activer_camera')"
        @click="$emit('toggleCamera')"
      >
        <font-awesome-icon
          :icon="['fas', 'video']"
          class="w-5 h-5"
        />
      </button>

      <!-- Partage ecran -->
      <button
        class="w-12 h-12 rounded-full flex items-center justify-center transition-all"
        :class="ecranPartage
          ? 'bg-af-indigo hover:bg-af-indigo text-white'
          : 'bg-af-encre hover:bg-af-encre text-white'"
        :disabled="!connected"
        :title="$t('afrolang.seance.controles.partager_ecran')"
        @click="$emit('toggleEcran')"
      >
        <font-awesome-icon :icon="['fas', 'display']" class="w-5 h-5" />
      </button>

      <!-- Tableau blanc -->
      <button
        class="w-12 h-12 rounded-full flex items-center justify-center transition-all"
        :class="tableauBlancOuvert
          ? 'bg-af-vert hover:bg-af-vert text-white'
          : 'bg-af-encre hover:bg-af-encre text-white'"
        :disabled="!connected"
        :title="$t('afrolang.seance.controles.tableau_blanc')"
        @click="$emit('toggleTableauBlanc')"
      >
        <font-awesome-icon :icon="['fas', 'chalkboard-user']" class="w-5 h-5" />
      </button>

      <!-- Réactions emoji (slot injecté par AfrolangRoom) -->
      <slot name="reactions" />

      <!-- Separator -->
      <div class="w-px h-8 bg-af-encre mx-1" />

      <!-- Terminer (moderateur seulement) -->
      <button
        v-if="estModerateur"
        class="px-4 h-12 rounded-full bg-af-chocolat hover:bg-af-chocolat text-white font-medium text-sm flex items-center gap-2 transition-all"
        :disabled="!connected"
        @click="$emit('terminer')"
      >
        <font-awesome-icon :icon="['fas', 'circle-check']" class="w-4 h-4" />
        <span class="hidden sm:inline">{{ $t('commun.actions.terminer') }}</span>
      </button>

      <!-- Quitter -->
      <button
        class="px-4 h-12 rounded-full bg-af-faux hover:bg-af-faux text-white font-medium text-sm flex items-center gap-2 transition-all"
        @click="$emit('quitter')"
      >
        <font-awesome-icon :icon="['fas', 'right-from-bracket']" class="w-4 h-4" />
        <span class="hidden sm:inline">{{ $t('commun.actions.quitter') }}</span>
      </button>

      <!-- Actions supplémentaires (ex : créer ma salle privée) -->
      <slot name="apres-actions" />
    </div>
  </div>
</template>

<script setup lang="ts">
defineProps<{
  microActif: boolean
  cameraActive: boolean
  ecranPartage: boolean
  tableauBlancOuvert: boolean
  estModerateur: boolean
  connected: boolean
}>()

defineEmits<{
  toggleMicro: []
  toggleCamera: []
  toggleEcran: []
  toggleTableauBlanc: []
  quitter: []
  terminer: []
}>()
</script>
