<script setup lang="ts">
import { ref, onMounted, computed } from 'vue'
import { useDecouvertes } from '~/composables/useDecouvertes'
import type { SuggestionCorrespondance, DecouvertesResponse } from '~/mocks/matching'
import CarteSuggestion from '~/components/arbre-genealogique/CarteSuggestion.vue'

definePageMeta({
  middleware: 'auth',
  layout: 'default',
})

const { t } = useI18n()
const { listerDecouvertes, confirmerSuggestion, rejeterSuggestion } = useDecouvertes()

// ─── État ─────────────────────────────────────────────────────────────

const chargement = ref(true)
const erreur = ref<string | null>(null)
const donnees = ref<DecouvertesResponse | null>(null)
const actionEnCours = ref<string | null>(null)

const estVide = computed(() => {
  if (!donnees.value) return true
  return donnees.value.en_attente.total === 0
    && donnees.value.en_cours.total === 0
    && donnees.value.confirmees.total === 0
})

// ─── Chargement ──────────────────────────────────────────────────────

const charger = async () => {
  chargement.value = true
  erreur.value = null
  try {
    const reponse = await listerDecouvertes()
    if (reponse.success && reponse.data) {
      donnees.value = reponse.data
    }
  } catch (e: any) {
    erreur.value = e?.data?.error || t('arbre.decouvertes.erreur_chargement')
  } finally {
    chargement.value = false
  }
}

// ─── Actions ─────────────────────────────────────────────────────────

const surConfirmer = async (id: string) => {
  actionEnCours.value = id
  try {
    const reponse = await confirmerSuggestion(id)
    if (reponse.success) {
      await charger()
    }
  } catch (e: any) {
    erreur.value = e?.data?.error || t('arbre.decouvertes.erreur_confirmation')
  } finally {
    actionEnCours.value = null
  }
}

const surRejeter = async (id: string) => {
  actionEnCours.value = id
  try {
    const reponse = await rejeterSuggestion(id)
    if (reponse.success) {
      await charger()
    }
  } catch (e: any) {
    erreur.value = e?.data?.error || t('arbre.decouvertes.erreur_rejet')
  } finally {
    actionEnCours.value = null
  }
}

onMounted(charger)
</script>

<template>
  <div class="mt-28 min-h-screen">
    <!-- Hero Section (compact, titre ↔ description au survol) -->
    <div class="group bg-gradient-to-br from-[var(--color-custom-green)]/10 to-[var(--color-custom-chocolat)]/5 px-4 pt-6 pb-6 text-center select-none">
      <div class="mx-auto max-w-2xl">
        <div class="mx-auto mb-3 flex h-14 w-14 items-center justify-center rounded-full bg-[var(--color-custom-green)]/20">
          <font-awesome-icon :icon="['fas', 'users']" class="text-2xl text-[var(--color-custom-green)]" />
        </div>
        <!-- Conteneur fixe : le titre et la description se superposent (crossfade au survol) -->
        <div class="relative flex items-center justify-center min-h-12 md:min-h-14">
          <h1 class="absolute inset-0 flex items-center justify-center text-stone-800 text-2xl md:text-3xl font-bold transition-opacity duration-300 group-hover:opacity-0">
            {{ t('arbre.decouvertes.titre') }}
          </h1>
          <p class="absolute inset-0 flex items-center justify-center text-stone-500 text-sm md:text-base px-2 opacity-0 transition-opacity duration-300 group-hover:opacity-100">
            {{ t('arbre.decouvertes.description') }}
          </p>
        </div>
      </div>
    </div>

    <div class="mx-auto max-w-4xl px-4 py-8">
      <!-- Chargement -->
      <div v-if="chargement" class="space-y-4">
        <div v-for="i in 3" :key="i" class="h-32 animate-pulse rounded-xl bg-stone-100" />
      </div>

      <!-- Erreur -->
      <div v-else-if="erreur" class="text-center py-12">
        <p class="mb-4 text-lg text-red-600">{{ erreur }}</p>
        <button
          class="rounded-lg bg-[var(--color-custom-chocolat)] px-6 py-2 text-white transition-colors hover:bg-[var(--color-custom-chocolat)]/90"
          @click="charger"
        >
          {{ t('commun.actions.reessayer') }}
        </button>
      </div>

      <!-- État vide -->
      <div v-else-if="estVide" class="text-center py-16">
        <div class="mx-auto mb-4 flex h-20 w-20 items-center justify-center rounded-full bg-stone-100">
          <font-awesome-icon :icon="['fas', 'search']" class="text-3xl text-stone-400" />
        </div>
        <h2 class="mb-2 text-xl font-semibold text-stone-700">{{ t('arbre.decouvertes.vide_titre') }}</h2>
        <p class="mb-6 max-w-md mx-auto text-stone-500">
          {{ t('arbre.decouvertes.vide_texte') }}
        </p>
        <NuxtLink
          to="/arbre-genealogique"
          class="rounded-lg bg-[var(--color-custom-chocolat)] px-6 py-2 text-white transition-colors hover:bg-[var(--color-custom-chocolat)]/90"
        >
          {{ t('arbre.decouvertes.enrichir') }}
        </NuxtLink>
      </div>

      <!-- Sections -->
      <template v-else-if="donnees">
        <!-- Suggestions en attente -->
        <section v-if="donnees.en_attente.total > 0" class="mb-10">
          <div class="mb-4 flex items-center gap-2">
            <h2 class="text-lg font-bold text-stone-800">{{ t('arbre.decouvertes.nouvelles') }}</h2>
            <span class="rounded-full bg-amber-100 px-2.5 py-0.5 text-xs font-semibold text-amber-700">
              {{ donnees.en_attente.total }}
            </span>
          </div>
          <div class="space-y-4">
            <CarteSuggestion
              v-for="s in donnees.en_attente.suggestions"
              :key="s.id"
              :suggestion="s"
              @confirmer="surConfirmer"
              @rejeter="surRejeter"
            />
          </div>
        </section>

        <!-- En cours de confirmation -->
        <section v-if="donnees.en_cours.total > 0" class="mb-10">
          <div class="mb-4 flex items-center gap-2">
            <h2 class="text-lg font-bold text-stone-800">{{ t('arbre.decouvertes.en_attente_autre') }}</h2>
            <span class="rounded-full bg-stone-100 px-2.5 py-0.5 text-xs font-semibold text-stone-600">
              {{ donnees.en_cours.total }}
            </span>
          </div>
          <div class="space-y-4">
            <CarteSuggestion
              v-for="s in donnees.en_cours.suggestions"
              :key="s.id"
              :suggestion="s"
              @confirmer="surConfirmer"
              @rejeter="surRejeter"
            />
          </div>
        </section>

        <!-- Correspondances confirmées -->
        <section v-if="donnees.confirmees.total > 0" class="mb-10">
          <div class="mb-4 flex items-center gap-2">
            <h2 class="text-lg font-bold text-stone-800">{{ t('arbre.decouvertes.confirmees') }}</h2>
            <span class="rounded-full bg-green-100 px-2.5 py-0.5 text-xs font-semibold text-green-700">
              {{ donnees.confirmees.total }}
            </span>
          </div>
          <div class="space-y-4">
            <div
              v-for="s in donnees.confirmees.suggestions"
              :key="s.id"
              class="rounded-xl border border-green-200 bg-green-50/50 p-4"
            >
              <div class="mb-2 flex items-center justify-between">
                <p class="font-semibold text-stone-800">
                  {{ s.ma_personne.prenoms }} {{ s.ma_personne.nom }}
                  ↔
                  {{ s.personne_matchee.prenoms }} {{ s.personne_matchee.nom }}
                </p>
                <span class="text-xs text-green-600">{{ t('arbre.decouvertes.confirmee') }}</span>
              </div>
              <div class="flex items-center gap-3">
                <NuxtLink
                  :to="`/arbre-genealogique/visualisation?centre=${s.ma_personne.rattachement_id}`"
                  class="rounded-lg bg-[var(--color-custom-green)] px-4 py-1.5 text-sm font-semibold text-white transition-colors hover:bg-[var(--color-custom-green)]/90"
                >
                  {{ t('arbre.decouvertes.voir_dans_arbre') }}
                </NuxtLink>
                <span class="text-xs text-stone-500">{{ s.membre_id_anonymise }}</span>
              </div>
            </div>
          </div>
        </section>
      </template>
    </div>
  </div>
</template>
