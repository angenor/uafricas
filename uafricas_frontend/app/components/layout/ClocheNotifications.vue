<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { useNotifications } from '~/composables/useNotifications'
import { iconeNotification, couleurNotification } from '~/mocks/notifications'

const { nbNonLues, compteurNonLues, listerNotifications, marquerLue, toutMarquerLu } = useNotifications()

const { t } = useI18n()
const ouvert = ref(false)
const notifications = ref<any[]>([])
const chargement = ref(false)

const charger = async () => {
  chargement.value = true
  try {
    const r = await listerNotifications()
    if (r.success && r.data) notifications.value = r.data
  } finally {
    chargement.value = false
  }
}

const toggle = async () => {
  ouvert.value = !ouvert.value
  if (ouvert.value && notifications.value.length === 0) await charger()
}

const surClicNotif = async (notif: any) => {
  if (!notif.lu) await marquerLue(notif.id, notif.source)
  ouvert.value = false
  if (notif.lien_action) navigateTo(notif.lien_action)
}

const surToutLire = async () => {
  await toutMarquerLu()
  notifications.value = notifications.value.map((n: any) => ({ ...n, lu: true }))
}

const dateRelative = (date: string): string => {
  const diff = Date.now() - new Date(date).getTime()
  const minutes = Math.floor(diff / 60000)
  if (minutes < 60) return t('coquille.visionneuse.il_y_a_minutes', { n: minutes })
  const heures = Math.floor(minutes / 60)
  if (heures < 24) return t('commun.temps.il_y_a_heures', { n: heures })
  const jours = Math.floor(heures / 24)
  return t('commun.temps.il_y_a_jours', { n: jours })
}

onMounted(compteurNonLues)
</script>

<template>
  <div class="relative">
    <!-- Cloche -->
    <button
      class="relative rounded-lg p-2 text-af-atone transition-colors hover:bg-af-fond hover:text-af-corps"
      @click="toggle"
    >
      <font-awesome-icon :icon="['fas', 'bell']" class="text-lg" />
      <span
        v-if="nbNonLues > 0"
        class="absolute -right-0.5 -top-0.5 flex h-5 w-5 items-center justify-center rounded-full bg-af-faux text-[10px] font-bold text-white"
      >
        {{ nbNonLues > 9 ? '9+' : nbNonLues }}
      </span>
    </button>

    <!-- Panneau déroulant -->
    <div
      v-if="ouvert"
      class="absolute right-0 top-full z-50 mt-2 w-80 rounded-lg border border-af-bordure bg-af-surface shadow-md"
    >
      <!-- En-tête -->
      <div class="flex items-center justify-between border-b border-af-bordure px-4 py-3">
        <h3 class="text-sm font-bold text-af-encre">{{ t('coquille.notifications.titre') }}</h3>
        <button
          v-if="nbNonLues > 0"
          class="text-xs text-[var(--color-custom-chocolat)] hover:underline"
          @click="surToutLire"
        >
          {{ t('coquille.notifications.tout_lu') }}
        </button>
      </div>

      <!-- Liste -->
      <div class="max-h-80 overflow-y-auto">
        <div v-if="chargement" class="p-4 text-center text-sm text-af-atone">{{ t('commun.etats.chargement') }}</div>
        <div v-else-if="notifications.length === 0" class="p-6 text-center">
          <font-awesome-icon :icon="['fas', 'bell']" class="mb-2 text-2xl text-af-atone-2" />
          <p class="text-sm text-af-atone">{{ t('coquille.notifications.aucune') }}</p>
        </div>
        <button
          v-for="notif in notifications.slice(0, 20)"
          :key="notif.id"
          :class="[
            'flex w-full items-start gap-3 border-b border-af-bordure px-4 py-3 text-start transition-colors last:border-b-0',
            notif.lu ? 'bg-af-surface' : 'bg-af-indigo/50',
          ]"
          @click="surClicNotif(notif)"
        >
          <font-awesome-icon
            :icon="['fas', iconeNotification(notif.type_)]"
            :class="['mt-0.5 text-sm', couleurNotification(notif.type_)]"
          />
          <div class="min-w-0 flex-1">
            <p :class="['text-sm', notif.lu ? 'text-af-corps' : 'font-semibold text-af-encre']">
              {{ notif.message_cle ? t(notif.message_cle) : notif.message }}
            </p>
            <p class="text-xs text-af-atone">{{ dateRelative(notif.created_at) }}</p>
          </div>
          <span v-if="!notif.lu" class="mt-1 h-2 w-2 shrink-0 rounded-full bg-af-indigo" />
        </button>
      </div>

      <!-- Pied -->
      <div class="border-t border-af-bordure px-4 py-2">
        <NuxtLink
          to="/notifications"
          class="block text-center text-xs text-[var(--color-custom-chocolat)] hover:underline"
          @click="ouvert = false"
        >
          {{ t('coquille.notifications.voir_toutes') }}
        </NuxtLink>
      </div>
    </div>
  </div>
</template>
