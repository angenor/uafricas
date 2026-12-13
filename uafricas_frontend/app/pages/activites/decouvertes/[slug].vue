<script setup lang="ts">
/**
 * Une découverte (feature 028, US1 et US2) : l'objet, puis son fonctionnement
 * étape par étape sur le schéma, puis la RÉVÉLATION (qui, où, quand) et les
 * sources ; enfin l'épreuve, jouée sur l'écran de partie habituel.
 *
 * L'auteur n'apparaît qu'à la révélation (FR-005). Clavier : flèche droite ou
 * Espace avancent, flèche gauche recule, Échap revient à l'atelier.
 */
import { messageErreurJeu } from '~/composables/useJeu'
import { LIBELLES_DOMAINE, noterParcourue } from '~/composables/useAtelierDecouvertes'

definePageMeta({ layout: false })

const route = useRoute()
const slug = computed(() => String(route.params.slug))
const { obtenir, passerEpreuve } = useAtelierDecouvertes()
const userStore = useUserStore()

const { data: decouverte, error } = await useAsyncData(`decouverte-${slug.value}`, () => obtenir(slug.value))
if (error.value || !decouverte.value) {
  throw createError({ statusCode: 404, statusMessage: 'Découverte introuvable', fatal: true })
}

useHead({ title: () => `${decouverte.value?.titre ?? 'Découverte'} | Les Découvertes | AfricanS` })
// Le schéma est un SVG, que les réseaux n'affichent pas : le logo reste.
useApercuSocial(() => decouverte.value && { titre: decouverte.value.titre, description: decouverte.value.accroche, type: 'article' })

/** 1..n : les étapes ; n + 1 : la révélation. */
const position = ref(1)
const nbEtapes = computed(() => decouverte.value?.etapes.length ?? 0)
const revelation = computed(() => position.value > nbEtapes.value)
const etape = computed(() => decouverte.value?.etapes[position.value - 1] ?? null)

const avancer = () => {
  if (position.value <= nbEtapes.value) position.value += 1
}
const reculer = () => {
  if (position.value > 1) position.value -= 1
}
watch(revelation, (r) => { if (r) noterParcourue(slug.value) })

const lancement = ref(false)
const erreur = ref('')
const peutJouer = computed(() => (decouverte.value?.epreuves_jouables ?? 0) >= 2)

const lancerEpreuve = async () => {
  if (!userStore.isAuthenticated) {
    await navigateTo(`/login?redirect=${encodeURIComponent(route.fullPath)}`)
    return
  }
  erreur.value = ''
  lancement.value = true
  try {
    const partie = await passerEpreuve(slug.value)
    if (partie) await navigateTo(`/activites/partie/${partie.id}`)
  }
  catch (e) {
    erreur.value = messageErreurJeu(e, 'L\'épreuve n\'a pas pu commencer.')
  }
  finally {
    lancement.value = false
  }
}

const surTouche = (e: KeyboardEvent) => {
  const cible = e.target
  if (cible instanceof Element && cible.closest('input, textarea, select, [contenteditable="true"], [role="dialog"]')) return
  if (e.metaKey || e.ctrlKey || e.altKey) return
  if (e.key === 'ArrowRight' || (e.key === ' ' && !(cible instanceof HTMLButtonElement || cible instanceof HTMLAnchorElement))) {
    e.preventDefault()
    avancer()
  }
  else if (e.key === 'ArrowLeft') {
    e.preventDefault()
    reculer()
  }
  else if (e.key === 'Escape') {
    navigateTo('/activites/decouvertes')
  }
}
onMounted(() => window.addEventListener('keydown', surTouche))
onBeforeUnmount(() => window.removeEventListener('keydown', surTouche))
</script>

<template>
  <NuxtLayout name="africans-jeu">
    <div v-if="decouverte" class="mx-auto flex w-full max-w-5xl flex-1 flex-col gap-5 px-4 pt-3 pb-8 sm:px-6">
      <!-- Barre : quitter, titre, progression -->
      <header class="flex items-center gap-3">
        <NuxtLink
          to="/activites/decouvertes"
          class="grid size-10 shrink-0 place-items-center rounded-full text-af-encre transition-colors duration-150 ease-out hover:bg-af-encre/5"
          aria-label="Revenir à l'atelier"
        >
          <font-awesome-icon icon="fa-solid fa-xmark" class="text-[20px]" />
        </NuxtLink>
        <div class="min-w-0 flex-1">
          <p class="text-[12px] font-semibold tracking-[0.06em] text-af-chocolat uppercase">
            {{ LIBELLES_DOMAINE[decouverte.domaine] }} · {{ decouverte.epoque }}
          </p>
          <p class="truncate text-[15px] font-semibold text-af-encre">{{ decouverte.titre }}</p>
        </div>
        <ol class="flex shrink-0 gap-1" :aria-label="`Étape ${Math.min(position, nbEtapes)} sur ${nbEtapes}`">
          <li
            v-for="n in nbEtapes + 1"
            :key="n"
            class="h-1.5 w-5 rounded-full transition-colors duration-200 ease-out sm:w-7"
            :class="n <= position ? 'bg-af-chocolat' : 'bg-af-bordure'"
          />
        </ol>
      </header>

      <div class="grid flex-1 gap-6 md:grid-cols-[minmax(0,1.25fr)_minmax(0,1fr)] md:items-start">
        <!-- Le schéma, posé comme un tirage ; le toucher fait avancer. -->
        <button
          type="button"
          class="block w-full rounded-lg border border-af-bordure bg-af-surface p-3 text-left shadow-sm focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-af-chocolat sm:p-5"
          :aria-label="revelation ? 'Schéma complet' : 'Étape suivante'"
          :disabled="revelation"
          @click="avancer"
        >
          <JeuDecouverteSchemaEtapes
            :src="decouverte.schema_url"
            :etape="revelation ? 0 : position"
            :description="revelation ? decouverte.schema_alt : (etape?.description_schema ?? decouverte.schema_alt)"
          />
        </button>

        <section class="flex flex-col gap-4" aria-live="polite">
          <!-- Les étapes -->
          <template v-if="!revelation && etape">
            <p v-if="position === 1" class="text-[16px]/[1.5] text-af-corps">{{ decouverte.accroche }}</p>
            <p class="text-[13px] font-semibold text-af-atone tabular-nums">Étape {{ position }} sur {{ nbEtapes }}</p>
            <h1 class="text-[26px]/[1.15] text-balance text-af-encre">{{ etape.titre }}</h1>
            <p class="text-[17px]/[1.55] text-af-corps">{{ etape.texte }}</p>
          </template>

          <!-- La révélation : qui, où, quand, et les sources -->
          <template v-else>
            <p class="text-[13px] font-semibold tracking-[0.06em] text-af-chocolat uppercase">Qui, où, quand</p>
            <h1 class="text-[28px]/[1.15] text-balance text-af-encre">{{ decouverte.revelation.auteur }}</h1>
            <p class="flex items-center gap-2 text-[15px] text-af-corps">
              <img
                v-if="decouverte.revelation.pays.iso"
                :src="`/medias-jeu/drapeaux/${decouverte.revelation.pays.iso}.svg`"
                alt=""
                class="h-4 w-6 rounded-sm border border-af-bordure object-cover"
              >
              <template v-if="decouverte.revelation.afro_descendant">
                Afro-descendance · naissance : {{ decouverte.revelation.pays.nom }} · {{ decouverte.epoque }}
              </template>
              <template v-else>{{ decouverte.revelation.pays.nom }} · {{ decouverte.epoque }}</template>
            </p>
            <p class="text-[17px]/[1.55] text-af-corps">{{ decouverte.revelation.texte }}</p>
            <div
              v-if="decouverte.revelation.lien_personnalite || decouverte.revelation.lien_pays"
              class="flex flex-wrap gap-x-5 gap-y-2"
            >
              <NuxtLink
                v-if="decouverte.revelation.lien_personnalite"
                :to="decouverte.revelation.lien_personnalite"
                class="flex items-center gap-1.5 text-[15px] font-semibold text-af-chocolat underline-offset-2 hover:underline"
              >
                <font-awesome-icon icon="fa-solid fa-user" class="size-3.5" />Sa fiche de personnalité
              </NuxtLink>
              <NuxtLink
                v-if="decouverte.revelation.lien_pays"
                :to="decouverte.revelation.lien_pays"
                class="flex items-center gap-1.5 text-[15px] font-semibold text-af-chocolat underline-offset-2 hover:underline"
              >
                <font-awesome-icon icon="fa-solid fa-earth-africa" class="size-3.5" />La fiche du pays : {{ decouverte.revelation.pays.nom }}
              </NuxtLink>
            </div>
            <div class="border-t border-af-bordure pt-3">
              <p class="mb-1 text-[13px] font-semibold text-af-atone">Sources</p>
              <ul class="flex flex-col gap-1 text-[14px]/[1.45]" role="list">
                <li v-for="s in decouverte.sources" :key="s.url">
                  <a :href="s.url" target="_blank" rel="noopener noreferrer" class="text-af-corps underline underline-offset-2 hover:text-af-chocolat">{{ s.titre }}</a>
                </li>
              </ul>
            </div>
          </template>

          <p v-if="erreur" class="text-[14px] text-af-faux" role="alert">{{ erreur }}</p>

          <!-- Commandes -->
          <div class="mt-2 flex flex-wrap items-center gap-3">
            <button
              v-if="position > 1"
              type="button"
              class="rounded border border-af-encre px-4 py-2.5 text-[15px] text-af-encre transition-colors duration-150 ease-out hover:bg-af-encre/5"
              @click="reculer"
            >
              Précédent
            </button>
            <button
              v-if="!revelation"
              type="button"
              class="rounded bg-af-chocolat px-5 py-2.5 text-[15px] font-semibold text-af-surface transition-colors duration-150 ease-out hover:bg-af-tampon"
              @click="avancer"
            >
              {{ position === nbEtapes ? 'Qui l\'a fait ?' : 'Étape suivante' }}
            </button>
            <template v-else>
              <button
                v-if="peutJouer"
                type="button"
                class="rounded bg-af-chocolat px-5 py-2.5 text-[15px] font-semibold text-af-surface transition-colors duration-150 ease-out hover:bg-af-tampon disabled:opacity-60"
                :disabled="lancement"
                @click="lancerEpreuve"
              >
                {{ userStore.isAuthenticated ? 'Passer l\'épreuve' : 'Se connecter pour passer l\'épreuve' }}
              </button>
              <!-- Le titre seul : l'auteur est la réponse de l'énigme, il ne part pas dans le lien. -->
              <CommonBoutonPartager :texte="`${decouverte.titre} : une découverte africaine à reconstituer sur AfricanS`" />
              <NuxtLink to="/activites/decouvertes" class="text-[15px] font-semibold text-af-chocolat underline-offset-2 hover:underline">
                Retour à l'atelier
              </NuxtLink>
            </template>
          </div>
          <p class="hidden text-[12px] text-af-atone sm:block">Flèches du clavier pour avancer ou reculer.</p>
        </section>
      </div>
    </div>
  </NuxtLayout>
</template>
