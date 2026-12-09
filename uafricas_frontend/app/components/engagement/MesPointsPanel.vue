<script setup lang="ts">
/**
 * Panneau « Mes points » de l'onglet du profil, Tailwind pur.
 *
 * Ce panneau n'est plus l'écran complet : il tient le rôle de **résumé et de
 * porte d'entrée** vers `/mon-compte/engagement`, qui porte la ventilation, les
 * badges et l'historique filtrable. L'onglet du profil est conservé : des
 * membres l'utilisent, et le retirer serait une régression d'UX non demandée
 * (R13). Le chemin profil → onglet → page fait 2 clics (SC-003).
 */
import { computed, ref, onMounted } from 'vue'
import { useEngagement, type CompteEngagement } from '~/composables/useEngagement'

const { t } = useI18n()
const { formaterNombre } = useFormatLocale()
const { obtenirMonCompte } = useEngagement()

const compte = ref<CompteEngagement | null>(null)
const chargement = ref(true)
const erreur = ref('')

onMounted(async () => {
  try {
    compte.value = await obtenirMonCompte()
  } catch {
    erreur.value = t('engagement.erreurs.chargement_compte')
  } finally {
    chargement.value = false
  }
})

const progression = computed(() => {
  const c = compte.value
  if (!c) return 0
  const prochain = c.prochain_niveau
  if (!prochain) return 100
  const base = c.niveau.seuil_min
  const cible = prochain.seuil_min
  if (cible <= base) return 100
  return Math.min(100, Math.max(0, Math.round(((c.solde_points - base) / (cible - base)) * 100)))
})
</script>

<template>
  <div class="space-y-6">
    <div class="flex items-center justify-between">
      <h2 class="text-lg font-semibold text-gray-800">{{ t('engagement.points_panel.titre') }}</h2>
    </div>

    <div v-if="chargement" class="py-10 text-center text-gray-400">
      <font-awesome-icon icon="fa-solid fa-spinner" class="animate-spin" /> {{ t('commun.etats.chargement') }}
    </div>

    <p v-else-if="erreur" class="text-sm text-red-600">{{ erreur }}</p>

    <template v-else-if="compte">
      <!-- Cartes solde / statut / réputation -->
      <div class="grid grid-cols-1 gap-4 sm:grid-cols-3">
        <div class="rounded-2xl border border-gray-100 bg-linear-to-br from-custom-green/5 to-custom-green/10 p-5">
          <p class="text-xs uppercase tracking-wide text-gray-500">{{ t('engagement.resume.solde') }}</p>
          <p class="mt-1 text-3xl font-bold text-custom-green">{{ formaterNombre(compte.solde_points) }}</p>
          <p class="mt-1 text-xs text-gray-400">{{ t('engagement.points_panel.ce_mois', { n: formaterNombre(compte.solde_points_mensuel) }) }}</p>
        </div>

        <div class="flex flex-col justify-between rounded-2xl border border-gray-100 bg-white p-5">
          <p class="text-xs uppercase tracking-wide text-gray-500">{{ t('engagement.resume.mon_statut') }}</p>
          <div class="mt-2">
            <EngagementBadgeStatut :niveau="compte.niveau" />
          </div>
        </div>

        <div class="rounded-2xl border border-gray-100 bg-white p-5">
          <p class="text-xs uppercase tracking-wide text-gray-500">{{ t('engagement.resume.reputation') }}</p>
          <p class="mt-1 text-3xl font-bold text-custom-chocolat">{{ compte.reputation }}</p>
          <p class="mt-1 text-xs text-gray-400">{{ t('engagement.resume.score_confiance') }}</p>
        </div>
      </div>

      <!-- Progression vers le prochain niveau -->
      <div v-if="compte.prochain_niveau" class="rounded-2xl border border-gray-100 bg-white p-5">
        <div class="flex items-center justify-between text-sm">
          <span class="text-gray-600">
            {{ t('engagement.points_panel.prochain_palier') }} <span class="font-semibold">{{ compte.prochain_niveau.libelle }}</span>
          </span>
          <span class="text-gray-400">
            {{ t('engagement.points_panel.encore', { n: formaterNombre(compte.prochain_niveau.points_restants) }) }}
          </span>
        </div>
        <div class="mt-3 h-2.5 w-full overflow-hidden rounded-full bg-gray-100">
          <div class="h-full rounded-full bg-custom-green transition-all" :style="{ width: progression + '%' }" />
        </div>
      </div>

      <!-- Porte d'entrée vers l'espace complet -->
      <NuxtLink
        to="/mon-compte/engagement"
        class="group flex items-center justify-between gap-4 rounded-2xl border border-custom-green/30 bg-custom-green/5 px-5 py-4 transition hover:border-custom-green/60 hover:bg-custom-green/10"
      >
        <span class="min-w-0">
          <span class="block text-sm font-semibold text-custom-green">{{ t('engagement.points_panel.voir_tout') }}</span>
          <span class="block text-xs text-gray-500">
            {{ t('engagement.points_panel.voir_tout_detail') }}
          </span>
        </span>
        <font-awesome-icon
          icon="fa-solid fa-chevron-right"
          class="shrink-0 text-custom-green transition-transform group-hover:translate-x-1"
        />
      </NuxtLink>
    </template>
  </div>
</template>
