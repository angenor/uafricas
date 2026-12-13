<template>
  <div>
    <p v-if="!elements.length" class="rounded-lg border border-af-bordure bg-af-surface px-5 py-8 text-center text-[15px]/[1.5] text-af-corps">
      {{ t('jeu.galerie.aucune') }}
    </p>
    <ul v-else class="grid grid-cols-2 gap-3 sm:grid-cols-3 lg:grid-cols-4" role="list">
      <li v-for="p in elements" :key="p.id">
        <figure class="overflow-hidden rounded-lg border border-af-bordure bg-af-surface">
          <div class="relative">
            <JeuMediaParticipation :participation="p" :alt="p.legende ?? t('jeu.galerie.photo_alt')" />
            <!-- Mode classé (après les résultats) : rang sur la photo. -->
            <span
              v-if="classee(p) && p.rang && !p.sous_seuil"
              class="absolute left-2 top-2 grid size-8 place-items-center rounded-full text-[14px] font-bold"
              :class="p.rang <= 3 ? 'bg-af-orange text-white' : 'bg-af-surface/90 text-af-encre'"
            >
              {{ p.rang }}
            </span>
          </div>
          <figcaption class="flex flex-col gap-1 p-2.5">
            <span v-if="p.legende" class="line-clamp-2 text-[13px]/[1.4] text-af-encre">{{ p.legende }}</span>
            <JeuRecitParticipation :recit="p.recit" :annee="p.annee" :lignes="3" class="text-[13px]/[1.5]" />
            <JeuSignalerParticipation v-if="concoursId && connecte" :concours-id="concoursId" :participation-id="p.id" />
            <template v-if="classee(p)">
              <span class="text-[12px]/[1.3] font-bold text-af-corps">{{ p.auteur.prenom }} {{ p.auteur.nom }}</span>
              <span v-if="p.taux != null" class="text-[12px]/[1.3] text-af-atone">
                {{ p.sous_seuil ? t('jeu.galerie.hors_classement') : t('jeu.mes_participations.taux', { taux: p.taux }) }} · {{ t('jeu.galerie.duels', p.duels ?? 0) }}
              </span>
            </template>
          </figcaption>
        </figure>
      </li>
    </ul>
  </div>
</template>

<script setup lang="ts">
import type { ParticipationAnonymeAPI, ParticipationClasseeAPI } from '~/composables/useConcours'

/**
 * Galerie d'un concours (feature 014), photos ou vidéos (spec 015) ; une vidéo
 * ne se lit qu'au clic. Récit et année affichés quand il y en a (019). Pendant l'appel et le vote, les photos
 * arrivent sans auteur et dans un ordre tiré par le serveur : ce composant
 * n'a rien à cacher, il n'a rien reçu. Après les résultats, elles arrivent
 * classées, auteurs révélés.
 */
defineProps<{
  elements: Array<ParticipationAnonymeAPI | ParticipationClasseeAPI>
  /** Permet le signalement (membres connectés). */
  concoursId?: string
}>()

const { t } = useI18n()
const userStore = useUserStore()
const connecte = computed(() => !!userStore.accessToken)

const classee = (p: ParticipationAnonymeAPI | ParticipationClasseeAPI): p is ParticipationClasseeAPI =>
  'auteur' in p
</script>
