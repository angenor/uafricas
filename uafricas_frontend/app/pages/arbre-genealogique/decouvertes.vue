<script setup lang="ts">
import { ref, onMounted, computed } from 'vue'
import { useDecouvertes } from '~/composables/useDecouvertes'
import { useCollaboration } from '~/composables/useCollaboration'
import type { ArbreResume } from '~/mocks/collaboration'
import type { SuggestionCorrespondance, DecouvertesResponse } from '~/mocks/matching'
import CarteSuggestion from '~/components/arbre-genealogique/CarteSuggestion.vue'

definePageMeta({
  middleware: 'auth',
  layout: 'default',
})

const { t } = useI18n()
const { listerDecouvertes, confirmerSuggestion, rejeterSuggestion } = useDecouvertes()
const { mesArbres, modifierConfidentialiteArbre } = useCollaboration()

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

// ─── Ouvrir ou fermer mon arbre ──────────────────────────────────────

const monArbre = ref<ArbreResume | null>(null)
const bascule = ref(false)
const ferme = computed(() => monArbre.value?.arbre_prive === true)

const lireArbre = async () => {
  monArbre.value = await mesArbres().then(r => r.data?.mon_arbre ?? null).catch(() => null)
}

const basculer = async () => {
  if (!monArbre.value || bascule.value) return
  bascule.value = true
  const prive = !monArbre.value.arbre_prive
  try {
    await modifierConfidentialiteArbre(monArbre.value.id, prive)
    monArbre.value.arbre_prive = prive
    // La comparaison se fait en arrière-plan : on lui laisse un instant.
    if (!prive) await new Promise(r => setTimeout(r, 2000))
    await charger()
  } catch (e: any) {
    erreur.value = e?.data?.error || t('arbre.decouvertes.ouverture.erreur')
  } finally {
    bascule.value = false
  }
}

onMounted(() => { lireArbre(); charger() })
</script>

<template>
  <div class="mt-28 min-h-screen">
    <!-- Hero Section (compact, titre ↔ description au survol) -->
    <div class="group (--color-custom-green)]/10 (--color-custom-chocolat)]/5 px-4 pt-6 pb-6 text-center select-none bg-[var">
      <div class="mx-auto max-w-2xl">
        <div class="mx-auto mb-3 flex h-14 w-14 items-center justify-center rounded-full bg-[var(--color-custom-green)]/20">
          <font-awesome-icon :icon="['fas', 'users']" class="text-2xl text-[var(--color-custom-green)]" />
        </div>
        <!-- Conteneur fixe : le titre et la description se superposent (crossfade au survol) -->
        <div class="relative flex items-center justify-center min-h-12 md:min-h-14">
          <h1 class="absolute inset-0 flex items-center justify-center text-af-encre text-2xl md:text-3xl font-bold transition-opacity duration-300 group-hover:opacity-0">
            {{ t('arbre.decouvertes.titre') }}
          </h1>
          <p class="absolute inset-0 flex items-center justify-center text-af-atone text-sm md:text-base px-2 opacity-0 transition-opacity duration-300 group-hover:opacity-100">
            {{ t('arbre.decouvertes.description') }}
          </p>
        </div>
      </div>
    </div>

    <div class="mx-auto max-w-4xl px-4 py-8">
      <!-- Mon arbre : fermé au départ, ouvert par le membre lui-même -->
      <section
        v-if="monArbre"
        class="mb-8 flex flex-col gap-4 rounded-2xl border border-af-bordure bg-white p-5 sm:flex-row sm:items-center"
        aria-live="polite"
      >
        <span class="flex h-14 w-14 shrink-0 items-center justify-center rounded-full bg-af-fond">
          <font-awesome-icon :icon="['fas', ferme ? 'lock' : 'lock-open']" class="text-xl text-[var(--color-custom-chocolat)]" />
        </span>
        <div class="flex-1">
          <h2 class="text-lg font-bold text-af-encre">{{ t(ferme ? 'arbre.decouvertes.ouverture.ferme' : 'arbre.decouvertes.ouverture.ouvert') }}</h2>
          <p class="mt-1 text-sm text-af-corps">{{ t(ferme ? 'arbre.decouvertes.ouverture.ferme_texte' : 'arbre.decouvertes.ouverture.ouvert_texte') }}</p>
        </div>
        <button
          type="button"
          :disabled="bascule"
          :class="[
            'min-h-11 shrink-0 rounded-lg px-5 py-2 font-semibold transition-colors disabled:opacity-60',
            ferme
              ? 'bg-[var(--color-custom-chocolat)] text-white hover:bg-[var(--color-custom-chocolat)]/90'
              : 'border border-af-bordure text-af-corps hover:bg-af-fond',
          ]"
          @click="basculer"
        >
          {{ t(bascule ? 'arbre.decouvertes.ouverture.patientez' : ferme ? 'arbre.decouvertes.ouverture.ouvrir' : 'arbre.decouvertes.ouverture.fermer') }}
        </button>
      </section>

      <!-- Chargement -->
      <div v-if="chargement" class="space-y-4">
        <div v-for="i in 3" :key="i" class="h-32 animate-pulse rounded-lg bg-af-fond" />
      </div>

      <!-- Erreur -->
      <div v-else-if="erreur" class="text-center py-12">
        <p class="mb-4 text-lg text-af-faux">{{ erreur }}</p>
        <button
          class="rounded-lg bg-[var(--color-custom-chocolat)] px-6 py-2 text-white transition-colors hover:bg-[var(--color-custom-chocolat)]/90"
          @click="charger"
        >
          {{ t('commun.actions.reessayer') }}
        </button>
      </div>

      <!-- État vide -->
      <div v-else-if="estVide && !ferme" class="text-center py-16">
        <div class="mx-auto mb-4 flex h-20 w-20 items-center justify-center rounded-full bg-af-fond">
          <font-awesome-icon :icon="['fas', 'search']" class="text-3xl text-af-atone" />
        </div>
        <h2 class="mb-2 text-xl font-semibold text-af-corps">{{ t('arbre.decouvertes.vide_titre') }}</h2>
        <p class="mb-6 max-w-md mx-auto text-af-atone">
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
            <h2 class="text-lg font-bold text-af-encre">{{ t('arbre.decouvertes.nouvelles') }}</h2>
            <span class="rounded-full bg-af-or/15 px-2.5 py-0.5 text-xs font-semibold text-af-chocolat">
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
            <h2 class="text-lg font-bold text-af-encre">{{ t('arbre.decouvertes.en_attente_autre') }}</h2>
            <span class="rounded-full bg-af-fond px-2.5 py-0.5 text-xs font-semibold text-af-corps">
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
            <h2 class="text-lg font-bold text-af-encre">{{ t('arbre.decouvertes.confirmees') }}</h2>
            <span class="rounded-full bg-af-vert/10 px-2.5 py-0.5 text-xs font-semibold text-af-vert">
              {{ donnees.confirmees.total }}
            </span>
          </div>
          <div class="space-y-4">
            <div
              v-for="s in donnees.confirmees.suggestions"
              :key="s.id"
              class="rounded-lg border border-af-vert/30 bg-af-vert/50 p-4"
            >
              <div class="mb-2 flex items-center justify-between">
                <p class="font-semibold text-af-encre">
                  {{ s.ma_personne.prenoms }} {{ s.ma_personne.nom }}
                  ↔
                  {{ s.personne_matchee?.prenoms }} {{ s.personne_matchee?.nom }}
                </p>
                <span class="text-xs text-af-vert">{{ t('arbre.decouvertes.confirmee') }}</span>
              </div>
              <div class="flex items-center gap-3">
                <NuxtLink
                  :to="`/arbre-genealogique/visualisation?centre=${s.ma_personne.rattachement_id}`"
                  class="rounded-lg bg-[var(--color-custom-green)] px-4 py-1.5 text-sm font-semibold text-white transition-colors hover:bg-[var(--color-custom-green)]/90"
                >
                  {{ t('arbre.decouvertes.voir_dans_arbre') }}
                </NuxtLink>
                <span class="text-xs text-af-atone">{{ s.membre_id_anonymise }}</span>
              </div>
            </div>
          </div>
        </section>
      </template>
    </div>
  </div>
</template>
