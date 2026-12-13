<template>
  <div class="bg-af-surface rounded-lg shadow-md hover:shadow-md transition-all duration-300 overflow-hidden border border-af-bordure">
    <!-- Header avec etat -->
    <div
      class="px-4 py-3 flex items-center justify-between"
      :class="headerClass"
    >
      <div class="flex items-center gap-2 text-sm font-medium">
        <font-awesome-icon :icon="['fas', etatInfo.icone]" class="w-4 h-4" />
        {{ libelleEtat }}
      </div>
      <span v-if="session.etat === 'en_cours'" class="flex items-center gap-1 text-xs animate-pulse">
        <font-awesome-icon :icon="['fas', 'circle']" class="w-2 h-2 text-af-faux" />
        {{ $t('afrolang.session_carte.live') }}
      </span>
    </div>

    <!-- Contenu -->
    <div class="p-4">
      <h4 class="font-semibold text-af-encre mb-2">
        {{ session.titre || $t('afrolang.session_carte.sans_titre') }}
      </h4>

      <!-- Infos -->
      <div class="space-y-1.5 text-sm text-af-corps mb-4">
        <div v-if="session.date_debut_prevue" class="flex items-center gap-2">
          <font-awesome-icon :icon="['fas', 'calendar-days']" class="w-4 h-4 text-af-atone" />
          <span>{{ dateFormatee }}</span>
        </div>
        <div v-if="session.duree_secondes" class="flex items-center gap-2">
          <font-awesome-icon :icon="['far', 'clock']" class="w-4 h-4 text-af-atone" />
          <span>{{ dureeFormatee }}</span>
        </div>
        <div v-if="session.max_participants" class="flex items-center gap-2">
          <font-awesome-icon :icon="['fas', 'users']" class="w-4 h-4 text-af-atone" />
          <span>{{ $t('afrolang.session_carte.max_participants', { n: session.max_participants }) }}</span>
        </div>
        <div v-if="session.nombre_participants_pic" class="flex items-center gap-2">
          <font-awesome-icon :icon="['fas', 'chart-line']" class="w-4 h-4 text-af-atone" />
          <span>{{ $t('afrolang.session_carte.pic_participants', { n: session.nombre_participants_pic }) }}</span>
        </div>
      </div>

      <!-- Actions -->
      <NuxtLink
        :to="`/afrolang/session/${session.id}`"
        class="block w-full text-center px-4 py-2 rounded-lg text-sm font-medium transition-all"
        :class="actionClass"
      >
        {{ actionLabel }}
      </NuxtLink>
    </div>
  </div>
</template>

<script setup lang="ts">
import { getEtatInfo, type SessionAPI } from '~/composables/useAfrolang'

const props = defineProps<{
  session: SessionAPI
}>()

const { t, te } = useI18n()
const { formaterDateHeure } = useFormatLocale()

const etatInfo = computed(() => getEtatInfo(props.session.etat))
/** Libellé traduit de l'état (getEtatInfo reste la source des couleurs/icônes). */
const libelleEtat = computed(() => {
  const cle = `afrolang.session_carte.etats.${props.session.etat}`
  return te(cle) ? t(cle) : etatInfo.value.label
})

const dateFormatee = computed(() => {
  if (!props.session.date_debut_prevue) return ''
  return formaterDateHeure(props.session.date_debut_prevue)
})

/** Durée lisible : « 1 h 05 min », « 1 h », « 12 min ». */
const formaterDureeSession = (secondes: number | null): string => {
  if (!secondes || secondes <= 0) return t('afrolang.duree.minutes', { m: 0 })
  const h = Math.floor(secondes / 3600)
  const m = Math.floor((secondes % 3600) / 60)
  if (h > 0 && m > 0) return t('afrolang.duree.heures_minutes', { h, m })
  if (h > 0) return t('afrolang.duree.heures', { h })
  return t('afrolang.duree.minutes', { m })
}

const dureeFormatee = computed(() => formaterDureeSession(props.session.duree_secondes))

const headerClass = computed(() => {
  switch (props.session.etat) {
    case 'en_cours': return 'bg-af-vert/10 text-af-vert'
    case 'planifiee': return 'bg-af-indigo/10 text-af-indigo'
    case 'terminee': return 'bg-af-fond text-af-corps'
    case 'annulee': return 'bg-af-faux/10 text-af-faux'
    default: return 'bg-af-fond text-af-corps'
  }
})

const actionClass = computed(() => {
  switch (props.session.etat) {
    case 'en_cours': return 'text-white hover:shadow-md bg-af-vert'
    case 'planifiee': return 'bg-af-indigo/10 text-af-indigo hover:bg-af-indigo/20'
    default: return 'bg-af-fond text-af-corps hover:bg-af-bordure'
  }
})

const actionLabel = computed(() => {
  switch (props.session.etat) {
    case 'en_cours': return t('afrolang.session_carte.rejoindre')
    case 'planifiee': return t('afrolang.session_carte.voir_details')
    default: return t('afrolang.session_carte.voir_resume')
  }
})
</script>
