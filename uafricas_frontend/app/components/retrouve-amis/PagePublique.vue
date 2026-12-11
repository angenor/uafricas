<script setup lang="ts">
import type { AvisPublicDetail } from '~/composables/useRetrouvAmis'
import { TYPES_RELATION, GENRES_PERSONNE } from '~/composables/useRetrouvAmis'

const props = withDefaults(defineProps<{
  avis: AvisPublicDetail
  /**
   * Faux pour l'AUTEUR de l'avis : l'appel à l'action ne s'adresse pas à
   * celui qui cherche, et la page ne lui sert aucun formulaire de réponse.
   * Le défaut est `true` : hors de la page publique, un consommateur qui ne
   * connaît pas l'identité du lecteur ne doit pas masquer l'invitation.
   */
  peutRepondre?: boolean
}>(), { peutRepondre: true })

const { t } = useI18n()
const { formaterDate } = useFormatLocale()
const config = useRuntimeConfig()
const apiBase = config.public.apiBaseUrl as string

const auteurDisplay = computed(() => {
  if (props.avis.auteur_anonyme) return t('amis.anonyme')
  return props.avis.auteur_pseudonyme ?? t('amis.anonyme')
})

const photoComplete = computed(() => {
  if (!props.avis.photo_url) return null
  if (props.avis.photo_url.startsWith('http')) return props.avis.photo_url
  return `${apiBase}${props.avis.photo_url}`
})

const labelRelation = computed(() => {
  if (!props.avis.type_relation) return null
  const relation = TYPES_RELATION.find(r => r.value === props.avis.type_relation)
  return relation ? t(relation.label) : props.avis.type_relation
})

const labelGenre = computed(() => {
  if (!props.avis.genre_recherche) return null
  const genre = GENRES_PERSONNE.find(g => g.value === props.avis.genre_recherche)
  return genre ? t(genre.label) : props.avis.genre_recherche
})

/** Groupe nominal de la phrase « X recherche … perdue de vue », décidé sur la VALEUR de l'enum (le libellé dépend de la langue). */
const phraseRelation = computed(() => {
  if (!labelRelation.value) return t('amis.page_publique.relation_aucune')
  if (props.avis.type_relation === 'autre') return t('amis.page_publique.relation_autre')
  if (props.avis.type_relation === 'collegue') return t('amis.page_publique.relation_collegue')
  return t('amis.page_publique.relation_ancien', { relation: labelRelation.value.toLowerCase() })
})

const periodeLabel = computed(() => {
  const { periode_debut: debut, periode_fin: fin } = props.avis
  if (debut && fin) return `${debut} - ${fin}`
  if (debut) return t('amis.periode.depuis', { annee: debut })
  if (fin) return t('amis.periode.jusqu_en', { annee: fin })
  return ''
})

const lieuxRencontre = computed(() => {
  const lieux: { label: string; valeur: string; icone: string }[] = []
  if (props.avis.localite_rencontre) lieux.push({ label: t('amis.page_publique.localite'), valeur: props.avis.localite_rencontre, icone: 'map-pin' })
  if (props.avis.ecole_rencontre) lieux.push({ label: t('amis.page_publique.ecole_lieu'), valeur: props.avis.ecole_rencontre, icone: 'school' })
  if (props.avis.ville_rencontre) lieux.push({ label: t('amis.page_publique.ville'), valeur: props.avis.ville_rencontre, icone: 'city' })
  return lieux
})
</script>

<template>
  <article class="max-w-4xl mx-auto">
    <div class="overflow-hidden rounded-2xl bg-white shadow-lg ring-1 ring-af-bordure/60">

      <!-- ═══════════════════════════════════════════════════════
           BANDEAU "AVIS DE RECHERCHE"
           ═══════════════════════════════════════════════════════ -->
      <div class="bg-af-chocolat px-6 py-4 text-center">
        <div class="flex items-center justify-center gap-3">
          <span class="hidden sm:block h-px w-12 bg-white/30" />
          <div>
            <p class="text-[11px] font-semibold uppercase tracking-[0.25em] text-white/60">Retrouv'Amis</p>
            <h1 class="text-xl md:text-2xl font-black uppercase tracking-wider text-white font-[Oswald]">
              {{ t('amis.page_publique.avis_de_recherche') }}
            </h1>
          </div>
          <span class="hidden sm:block h-px w-12 bg-white/30" />
        </div>
      </div>

      <!-- ═══════════════════════════════════════════════════════
           QUI RECHERCHE QUI : la zone principale
           ═══════════════════════════════════════════════════════ -->
      <div class="bg-linear-to-b from-af-chocolat/5 to-white px-6 py-8 md:px-10 md:py-10">
        <!-- Phrase narrative -->
        <p class="mb-6 text-center text-sm text-af-atone">
          <i18n-t keypath="amis.page_publique.phrase" scope="global">
            <template #auteur><span class="font-semibold text-af-chocolat">{{ auteurDisplay }}</span></template>
            <template #relation><span :class="{ 'text-af-corps': labelRelation }">{{ phraseRelation }}</span></template>
          </i18n-t>
          <span class="text-af-atone-2 mx-1">·</span>
          <span class="text-af-atone-2">{{ formaterDate(props.avis.created_at) }}</span>
        </p>

        <!-- Carte personne recherchee -->
        <div class="relative rounded-2xl bg-white p-6 md:p-8 shadow-md ring-1 ring-af-bordure/60">
          <!-- Badge "Personne recherchée" -->
          <div class="absolute -top-3 left-6 md:left-8">
            <span class="inline-flex items-center gap-1.5 rounded-full bg-af-chocolat px-4 py-1.5 text-xs font-bold uppercase tracking-wider text-white shadow-sm">
              <font-awesome-icon :icon="['fas', 'magnifying-glass']" class="text-[10px]" />
              {{ t('amis.page_publique.personne_recherchee') }}
            </span>
          </div>

          <div class="mt-3 flex flex-col sm:flex-row gap-6 items-start">
            <!-- Photo ou silhouette -->
            <div class="shrink-0 mx-auto sm:mx-0">
              <div v-if="photoComplete" class="h-40 w-40 md:h-48 md:w-48 overflow-hidden rounded-lg ring-2 ring-af-bordure shadow-lg">
                <img
                  :src="photoComplete"
                  :alt="t('amis.photo_de', { nom: props.avis.nom_recherche })"
                  class="h-full w-full object-cover"
                >
              </div>
              <div v-else class="relative flex h-40 w-40 md:h-48 md:w-48 flex-col items-center justify-center overflow-hidden rounded-lg bg-af-fond ring-2 ring-af-bordure">
                <!-- Silhouette tete + epaules -->
                <div class="relative mb-1">
                  <div class="h-14 w-14 md:h-16 md:w-16 rounded-full bg-af-bordure/60" />
                  <div class="absolute -bottom-3 left-1/2 -translate-x-1/2 h-9 w-20 md:h-10 md:w-24 rounded-t-full bg-af-bordure/60" />
                </div>
                <span class="mt-6 text-[10px] font-semibold uppercase tracking-wider text-af-atone-2">{{ t('amis.photo_indisponible') }}</span>
              </div>
            </div>

            <!-- Identite -->
            <div class="flex-1 text-center sm:text-start">
              <h2 class="text-2xl md:text-3xl font-bold text-af-encre mb-1">
                {{ props.avis.prenom_recherche }}
                <span class="uppercase">{{ props.avis.nom_recherche }}</span>
              </h2>
              <p v-if="props.avis.surnom" class="text-af-atone text-sm italic mb-3">
                {{ t('amis.page_publique.dit', { surnom: props.avis.surnom }) }}
              </p>

              <!-- Badges -->
              <div class="flex flex-wrap justify-center sm:justify-start gap-2 mb-4">
                <span
                  v-if="labelGenre"
                  class="inline-flex items-center gap-1.5 rounded-full bg-af-fond px-3 py-1 text-xs font-medium text-af-corps"
                >
                  <font-awesome-icon :icon="['fas', props.avis.genre_recherche === 'homme' ? 'mars' : 'venus']" class="text-[10px]" />
                  {{ labelGenre }}
                </span>
                <span
                  v-if="labelRelation"
                  class="inline-flex items-center gap-1.5 rounded-full bg-af-chocolat/10 px-3 py-1 text-xs font-semibold text-af-chocolat"
                >
                  <font-awesome-icon :icon="['fas', 'link']" class="text-[10px]" />
                  {{ labelRelation }}
                </span>
              </div>

              <!-- Description physique en apercu rapide -->
              <p v-if="props.avis.description_physique" class="text-sm text-af-corps leading-relaxed line-clamp-3">
                {{ props.avis.description_physique }}
              </p>
            </div>
          </div>
        </div>
      </div>

      <!-- ═══════════════════════════════════════════════════════
           DETAILS : ou et quand
           ═══════════════════════════════════════════════════════ -->
      <div class="px-6 md:px-10 pb-8 space-y-8">

        <!-- Grille infos cles -->
        <div v-if="lieuxRencontre.length > 0 || props.avis.jamais_rencontre || props.avis.ecole || props.avis.ville || props.avis.pays || props.avis.periode_debut || props.avis.periode_fin">
          <h2 class="mb-4 flex items-center gap-2 text-xs font-bold uppercase tracking-widest text-af-atone-2">
            <font-awesome-icon :icon="['fas', 'map-location-dot']" class="text-af-chocolat" />
            {{ t('amis.page_publique.ou_quand') }}
            <span class="h-px flex-1 bg-af-bordure" />
          </h2>

          <div v-if="props.avis.jamais_rencontre" class="mb-4 flex items-center gap-3 rounded-lg bg-af-chocolat/5 p-4 text-sm text-af-chocolat">
            <font-awesome-icon :icon="['fas', 'circle-info']" />
            <span class="italic">{{ t('amis.page_publique.jamais_rencontre') }}</span>
          </div>

          <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-4">
            <div
              v-for="lieu in lieuxRencontre"
              :key="lieu.label"
              class="flex items-center gap-3 rounded-lg bg-af-fond p-4 ring-1 ring-af-bordure"
            >
              <div class="flex h-10 w-10 shrink-0 items-center justify-center rounded-lg bg-af-chocolat/10 text-af-chocolat">
                <font-awesome-icon :icon="['fas', lieu.icone]" />
              </div>
              <div>
                <p class="text-[11px] font-semibold uppercase tracking-wider text-af-atone-2">{{ lieu.label }}</p>
                <p class="text-sm font-medium text-af-encre">{{ lieu.valeur }}</p>
              </div>
            </div>

            <div
              v-if="props.avis.ecole"
              class="flex items-center gap-3 rounded-lg bg-af-fond p-4 ring-1 ring-af-bordure"
            >
              <div class="flex h-10 w-10 shrink-0 items-center justify-center rounded-lg bg-af-chocolat/10 text-af-chocolat">
                <font-awesome-icon :icon="['fas', 'graduation-cap']" />
              </div>
              <div>
                <p class="text-[11px] font-semibold uppercase tracking-wider text-af-atone-2">{{ t('amis.page_publique.ecole') }}</p>
                <p class="text-sm font-medium text-af-encre">{{ props.avis.ecole }}</p>
              </div>
            </div>

            <div
              v-if="props.avis.ville || props.avis.pays"
              class="flex items-center gap-3 rounded-lg bg-af-fond p-4 ring-1 ring-af-bordure"
            >
              <div class="flex h-10 w-10 shrink-0 items-center justify-center rounded-lg bg-af-live/10 text-af-live">
                <font-awesome-icon :icon="['fas', 'location-dot']" />
              </div>
              <div>
                <p class="text-[11px] font-semibold uppercase tracking-wider text-af-atone-2">{{ t('commun.general.lieu') }}</p>
                <p class="text-sm font-medium text-af-encre">
                  <span v-if="props.avis.ville">{{ props.avis.ville }}</span>
                  <span v-if="props.avis.ville && props.avis.pays">, </span>
                  <span v-if="props.avis.pays">{{ props.avis.pays.nom }}</span>
                </p>
              </div>
            </div>

            <div
              v-if="props.avis.periode_debut || props.avis.periode_fin"
              class="flex items-center gap-3 rounded-lg bg-af-fond p-4 ring-1 ring-af-bordure"
            >
              <div class="flex h-10 w-10 shrink-0 items-center justify-center rounded-lg bg-af-chocolat/10 text-af-chocolat">
                <font-awesome-icon :icon="['fas', 'calendar']" />
              </div>
              <div>
                <p class="text-[11px] font-semibold uppercase tracking-wider text-af-atone-2">{{ t('amis.page_publique.periode') }}</p>
                <p class="text-sm font-medium text-af-encre">{{ periodeLabel }}</p>
              </div>
            </div>
          </div>
        </div>

        <!-- Comment connu -->
        <div v-if="props.avis.comment_connu">
          <h2 class="mb-4 flex items-center gap-2 text-xs font-bold uppercase tracking-widest text-af-atone-2">
            <font-awesome-icon :icon="['fas', 'comments']" class="text-af-chocolat" />
            {{ t('amis.page_publique.comment_connu') }}
            <span class="h-px flex-1 bg-af-bordure" />
          </h2>
          <div class="rounded-lg bg-af-chocolat/5 p-5 ring-1 ring-af-chocolat/10">
            <p class="text-sm leading-relaxed text-af-corps whitespace-pre-line">{{ props.avis.comment_connu }}</p>
          </div>
        </div>

        <!-- Description physique complete -->
        <div v-if="props.avis.description_physique">
          <h2 class="mb-4 flex items-center gap-2 text-xs font-bold uppercase tracking-widest text-af-atone-2">
            <font-awesome-icon :icon="['fas', 'id-card']" class="text-af-chocolat" />
            {{ t('amis.page_publique.description_physique') }}
            <span class="h-px flex-1 bg-af-bordure" />
          </h2>
          <div class="rounded-lg bg-af-fond p-5 ring-1 ring-af-bordure">
            <p class="text-sm leading-relaxed text-af-corps whitespace-pre-line">{{ props.avis.description_physique }}</p>
          </div>
        </div>

        <!-- Description generale / message de l'auteur -->
        <div v-if="props.avis.description">
          <h2 class="mb-4 flex items-center gap-2 text-xs font-bold uppercase tracking-widest text-af-atone-2">
            <font-awesome-icon :icon="['fas', 'pen-nib']" class="text-af-chocolat" />
            {{ t('amis.page_publique.message_auteur') }}
            <span class="h-px flex-1 bg-af-bordure" />
          </h2>
          <div class="rounded-lg border-s-4 border-af-chocolat bg-af-chocolat/5 p-5">
            <p class="text-sm leading-relaxed text-af-corps whitespace-pre-line italic">{{ props.avis.description }}</p>
            <p class="mt-3 text-xs text-af-atone-2">
              {{ auteurDisplay }}
            </p>
          </div>
        </div>

        <!-- Appel à l'action. Masqué pour l'AUTEUR de l'avis : « Vous
             reconnaissez cette personne ? » ne s'adresse pas à celui qui la
             cherche, et aucun formulaire de réponse ne lui est servi. -->
        <div v-if="peutRepondre" class="rounded-lg bg-linear-to-r from-af-vert/10 to-af-vert/5 p-5 ring-1 ring-af-vert/30 text-center">
          <p class="text-sm font-medium text-af-corps mb-1">
            <font-awesome-icon :icon="['fas', 'heart']" class="text-af-vert me-1" />
            {{ t('amis.page_publique.reconnaissez') }}
          </p>
          <p class="text-xs text-af-atone">
            {{ t('amis.page_publique.reconnaissez_texte') }}
          </p>
        </div>

        <!-- Footer partages + date -->
        <div class="flex items-center justify-between rounded-lg bg-af-fond px-5 py-4 ring-1 ring-af-bordure text-sm text-af-atone">
          <span class="flex items-center gap-2">
            <font-awesome-icon :icon="['fas', 'share-nodes']" class="text-af-chocolat" />
            <i18n-t keypath="amis.page_publique.partages" :plural="props.avis.compteur_partages" scope="global">
              <template #n><span class="font-semibold text-af-corps">{{ props.avis.compteur_partages }}</span></template>
            </i18n-t>
          </span>
          <span class="flex items-center gap-2">
            <font-awesome-icon :icon="['fas', 'clock']" class="text-af-atone-2" />
            {{ t('amis.page_publique.publie_le', { date: formaterDate(props.avis.created_at) }) }}
          </span>
        </div>
      </div>
    </div>
  </article>
</template>
