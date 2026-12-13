<template>
  <div class="relative bg-af-surface rounded-lg overflow-hidden shadow-md hover:shadow-md transition-all duration-300 group">
    <!-- Image avec overlay -->
    <div class="relative h-32 overflow-hidden">
      <img
        class="w-full h-full object-cover transition-transform duration-500"
        :src="salle.image_couverture_url || '/images/investissement-afrique.jpg'"
        :alt="salle.titre"
      />

      <!-- Gradient overlay -->
      <div class="absolute inset-0 bg-black/50" />

      <!-- Badge langue -->
      <div v-if="salle.langue_cible" class="absolute top-3 left-3">
        <span class="bg-white/90 px-2 py-0.5 rounded-full text-[11px] font-medium text-af-corps flex items-center gap-1">
          <font-awesome-icon :icon="['fas', 'language']" class="w-3 h-3 text-af-indigo" />
          {{ salle.langue_cible }}
        </span>
      </div>

      <!-- Indicateur en direct -->
      <div v-if="salle.sessions_en_cours > 0" class="absolute top-3 right-3">
        <span class="bg-af-faux text-white px-2 py-0.5 rounded-full text-[11px] font-medium flex items-center gap-1 animate-pulse">
          <font-awesome-icon :icon="['fas', 'circle']" class="w-1.5 h-1.5" />
          {{ $t('afrolang.salle_carte.en_direct', { n: salle.sessions_en_cours }) }}
        </span>
      </div>

      <!-- Titre en bas de l'image -->
      <div class="absolute bottom-0 left-0 right-0 px-3 pb-2 text-white">
        <h3 class="text-sm font-bold line-clamp-2 leading-tight">{{ salle.titre }}</h3>
      </div>

      <!-- Badge désactivation administrative (feature 001-ressources-fermeture-session) -->
      <div
        v-if="salle.desactivee_admin"
        class="absolute top-2 right-2"
      >
        <AfrolangSalleDesactiveeBadge :desactivation="salle.desactivee_admin" compact />
      </div>
    </div>

    <!-- Contenu de la carte -->
    <div class="p-3">
      <!-- Description courte -->
      <p class="text-af-corps text-xs line-clamp-2 mb-3">
        {{ salle.description || $t('afrolang.salle_carte.description_defaut') }}
      </p>

      <!-- Pays d'origine (feature 001-afrolang-pays-origine) -->
      <div
        v-if="paysAffiches.length > 0"
        class="mb-3"
        :aria-label="$t('afrolang.salle_carte.territoire_origine_aria', { pays: tooltipPays })"
      >
        <div class="text-[10px] uppercase tracking-wide text-af-atone mb-1">
          {{ $t('afrolang.filtres.territoire_origine') }}
        </div>
        <div
          v-if="modeCompact"
          class="flex items-center flex-wrap gap-1"
          :title="tooltipPays"
        >
          <span
            v-for="p in paysAffiches"
            :key="p.id"
            class="text-base leading-none"
            :title="nomTerritoire(p.nom, p.code_iso2)"
          >{{ drapeauEmoji(p.code_iso2) || '·' }}</span>
        </div>
        <div v-else class="flex items-center flex-wrap gap-1">
          <span
            v-for="p in paysAffiches"
            :key="p.id"
            class="inline-flex items-center gap-1 bg-af-fond border border-af-bordure px-1.5 py-0.5 rounded text-[11px] text-af-corps"
          >
            <span class="leading-none">{{ drapeauEmoji(p.code_iso2) }}</span>
            <span class="truncate max-w-[8rem]">{{ nomTerritoire(p.nom, p.code_iso2) }}</span>
          </span>
        </div>
      </div>

      <!-- Informations principales -->
      <div class="flex items-center gap-4 text-xs text-af-atone mb-3">
        <span class="flex items-center gap-1">
          <font-awesome-icon :icon="['fas', 'door-open']" class="w-3 h-3 text-af-indigo" />
          {{ $t('afrolang.salle_carte.cours', { n: salle.nombre_salles_privees }) }}
        </span>
        <span class="flex items-center gap-1">
          <font-awesome-icon :icon="['fas', 'video']" class="w-3 h-3 text-af-atone" />
          {{ $t('afrolang.salle_carte.actives', { n: salle.sessions_en_cours }, salle.sessions_en_cours) }}
        </span>
      </div>

      <!-- Administrateurs de la salle (feature 001-admin-salles-publiques, US3) -->
      <div v-if="(salle.administrateurs?.length ?? 0) > 0" class="mb-3">
        <AfrolangSalleAdministrateursWidget :administrateurs="salle.administrateurs" taille="sm" />
      </div>

      <!-- Boutons d'action -->
      <div class="flex flex-col gap-1.5 pt-3 border-t border-af-bordure">
        <!-- Bandeau désactivation administrative (feature 001-ressources-fermeture-session) -->
        <div
          v-if="salle.desactivee_admin"
          class="text-xs text-af-faux bg-af-faux/10 border-2 border-af-faux/30 rounded-md px-2 py-1.5 flex items-center gap-1.5"
        >
          <font-awesome-icon :icon="['fas', 'ban']" class="w-3 h-3" />
          <span>{{ $t('afrolang.salle_carte.desactivee') }}</span>
        </div>
        <!-- Bouton principal : démarrer / rejoindre la visioconférence -->
        <button
          class="w-full px-3 py-2 text-white text-xs rounded-lg font-semibold hover:shadow-md transition-all flex items-center justify-center gap-1.5 disabled:opacity-60 disabled:cursor-wait"
          :class="salle.desactivee_admin
            ? 'bg-af-atone cursor-not-allowed'
            : salle.sessions_en_cours > 0
              ? 'bg-af-vert'
              : 'bg-af-indigo'"
          :disabled="chargement || !!salle.desactivee_admin"
          @click="!salle.desactivee_admin && $emit('entrer', salle.id)"
        >
          <font-awesome-icon
            :icon="['fas', chargement ? 'spinner' : (salle.sessions_en_cours > 0 ? 'video' : 'right-to-bracket')]"
            class="w-3.5 h-3.5"
            :class="{ 'animate-spin': chargement }"
          />
          <template v-if="chargement">
            {{ $t('afrolang.salle_privee_carte.connexion') }}
          </template>
          <template v-else>
            {{ salle.sessions_en_cours > 0 ? $t('commun.actions.rejoindre') : $t('afrolang.salle_infos.demarrer') }}
          </template>
        </button>

        <!-- Bouton voir cours privés (toggle) -->
        <button
          class="w-full px-3 py-1.5 text-xs rounded-lg font-medium transition-all flex items-center justify-center gap-1.5"
          :class="expanded
            ? 'bg-af-indigo/10 text-af-indigo border border-af-indigo/30'
            : 'bg-af-fond text-af-corps border border-af-bordure hover:bg-af-fond'"
          @click="$emit('toggle-privees', salle.id)"
        >
          <font-awesome-icon :icon="['fas', 'door-open']" class="w-3 h-3" />
          {{ $t('afrolang.salle_carte.canal_prive', { n: salle.nombre_salles_privees }) }}
          <font-awesome-icon
            :icon="['fas', expanded ? 'chevron-up' : 'chevron-down']"
            class="w-2.5 h-2.5 ms-auto"
          />
        </button>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import type { SalleAPI } from '~/composables/useAfrolang'

const props = defineProps<{
  salle: SalleAPI
  expanded: boolean
  chargement: boolean
}>()

defineEmits<{
  'entrer': [salleId: string]
  'toggle-privees': [salleId: string]
}>()

const paysAffiches = computed(() => props.salle.pays_origine ?? [])
const modeCompact = computed(() => paysAffiches.value.length >= 4)
const nomTerritoire = useNomTerritoire()
const tooltipPays = computed(() => paysAffiches.value.map(p => nomTerritoire(p.nom, p.code_iso2)).join(', '))

function drapeauEmoji(codeIso2: string | null): string {
  if (!codeIso2 || codeIso2.length !== 2) return ''
  const code = codeIso2.toUpperCase()
  const c0 = code.charCodeAt(0)
  const c1 = code.charCodeAt(1)
  if (c0 < 65 || c0 > 90 || c1 < 65 || c1 > 90) return ''
  return String.fromCodePoint(0x1F1E6 + c0 - 65, 0x1F1E6 + c1 - 65)
}
</script>

<style scoped>
.line-clamp-2 {
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
}
</style>
