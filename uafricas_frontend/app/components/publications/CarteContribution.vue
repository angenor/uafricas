<template>
  <AfricansCartePublication
    :auteur="auteur"
    :categorie="STYLES[contribution.type].label"
    :titre="billet ? undefined : contribution.titre"
    :texte="billet ? undefined : contribution.description || undefined"
    :etiquettes="contribution.tags?.slice(0, 3).map(t => `#${t}`)"
    :actions="[]"
    :quand="quand"
  >
    <template #sous-media>
      <!-- FactCheck dans le fil (maquette) : l'idée reçue sur un billet, le
           tampon « Faux », puis ce qu'il en est. Le préjugé ne circule jamais seul. -->
      <div v-if="billet" class="flex flex-col gap-3 px-[18px] pb-2">
        <div class="relative rounded border border-af-bordure bg-af-fond px-4 pt-6 pb-4">
          <span class="absolute start-3 -top-1 font-af-titre text-[48px]/[1] text-af-chocolat" aria-hidden="true">“</span>
          <p class="pe-20 text-[18px]/[1.4] font-bold text-af-encre">{{ contribution.factcheck!.prejuge.titre }}</p>
          <span class="absolute end-3 top-1/2 -translate-y-1/2 -rotate-6 rounded-sm border-2 border-af-faux px-2 py-0.5 text-[14px] font-bold tracking-wide text-af-faux uppercase">
            {{ t('publications.contribution.faux') }}
          </span>
        </div>
        <div class="flex gap-3">
          <span class="grid size-8 shrink-0 place-items-center rounded-full bg-af-vert text-af-surface" aria-hidden="true">
            <svg viewBox="0 0 24 24" class="size-4 fill-none stroke-current" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"><path d="M5 12.5l4.5 4.5L19 7.5" /></svg>
          </span>
          <div class="min-w-0">
            <p class="text-[16px]/[1.4] font-bold text-af-encre">{{ contribution.factcheck!.contrePrejuge.titre }}</p>
            <p v-if="contribution.description && ![contribution.factcheck!.contrePrejuge.titre, contribution.factcheck!.prejuge.titre].includes(contribution.description)" class="mt-1 text-[15px]/[1.5] text-af-corps">{{ contribution.description }}</p>
          </div>
        </div>
      </div>
      <div v-else class="flex flex-col gap-3 pb-1" :class="tete ? 'px-[18px]' : 'px-4'">
        <!-- Le préjugé et sa réfutation vont PAR PAIRE : montrer l'un sans
             l'autre ferait circuler le préjugé tout seul. -->
        <div v-if="contribution.type === 'factcheck' && contribution.factcheck" class="grid gap-3 sm:grid-cols-2">
          <div class="rounded border-s-4 border-af-live bg-af-live/[0.06] px-3 py-2">
            <p class="text-[12px]/[1.4] font-bold text-af-live">{{ $t('publications.contribution.prejuge') }}</p>
            <p class="mt-1 line-clamp-2 text-[14px]/[1.4] text-af-corps">{{ contribution.factcheck.prejuge.titre }}</p>
          </div>
          <div class="rounded bg-af-fond px-3 py-2">
            <p class="text-[12px]/[1.4] font-bold text-af-vert">{{ $t('publications.contribution.realite') }}</p>
            <p class="mt-1 line-clamp-2 text-[14px]/[1.4] text-af-corps">{{ contribution.factcheck.contrePrejuge.titre }}</p>
          </div>
        </div>

        <div
          v-if="contribution.type === 'ideaforces' && contribution.proposition"
          class="rounded bg-af-fond px-3 py-2"
        >
          <p class="flex items-center gap-2 text-[12px]/[1.4] font-bold text-af-chocolat">
            <font-awesome-icon icon="fa-solid fa-lightbulb" />
            {{ $t('publications.contribution.objectif') }}
          </p>
          <p class="mt-1 line-clamp-2 text-[14px]/[1.4] text-af-corps">{{ contribution.proposition.objectifCle ? t(contribution.proposition.objectifCle) : contribution.proposition.objectif }}</p>
        </div>

        <div
          v-if="contribution.type === 'goodhabits' && contribution.bonnePratique"
          class="rounded border-s-4 border-af-vert bg-af-vert/[0.06] px-3 py-2"
        >
          <p class="flex items-center gap-2 text-[12px]/[1.4] font-bold text-af-vert">
            <font-awesome-icon icon="fa-solid fa-thumbs-up" />
            {{ contribution.bonnePratique.categorieCle ? t(contribution.bonnePratique.categorieCle) : contribution.bonnePratique.categorie }}
          </p>
          <p v-if="contribution.bonnePratique.impact" class="mt-1 text-[14px]/[1.4] text-af-corps">
            {{ t('universite.gouvernance.goodhabits.impact_niveau', { niveau: t(`universite.gouvernance.niveaux.impact.${contribution.bonnePratique.impact}`) }) }}
          </p>
        </div>

        <div class="flex flex-wrap gap-2">
          <AfricansEtiquette v-if="contribution.verified" ton="vert">{{ $t('commun.etats.verifie') }}</AfricansEtiquette>
        </div>
      </div>
    </template>

    <!-- Compteurs en LECTURE SEULE : cette page n'a pas d'endpoint pour réagir
         à une contribution, des boutons cliquables n'y mèneraient nulle part. -->
    <template #actions>
      <template v-if="!tete">
      <span class="flex items-center gap-2 text-af-atone">
        <font-awesome-icon icon="fa-solid fa-eye" />
        {{ formaterNombreCompact(contribution.stats.vues) }}
      </span>
      <span class="flex items-center gap-2 text-af-atone">
        <font-awesome-icon icon="fa-solid fa-thumbs-up" />
        {{ formaterNombreCompact(contribution.stats.likes) }}
      </span>
      <span class="flex items-center gap-2 text-af-atone">
        <font-awesome-icon icon="fa-solid fa-comment" />
        {{ formaterNombreCompact(contribution.stats.commentaires) }}
      </span>
      </template>
      <NuxtLink
        :to="contribution.type === 'ideaforces' ? `${STYLES.ideaforces!.vers}/idee/${contribution.id}` : STYLES[contribution.type].vers"
        class="flex items-center gap-2 text-af-chocolat transition hover:opacity-70"
      >
        <font-awesome-icon icon="fa-solid fa-arrow-right" />
        {{ STYLES[contribution.type].label }}
      </NuxtLink>
    </template>
  </AfricansCartePublication>
</template>

<script setup lang="ts">
import type { ContributionCitoyenne } from '~/types/gouvernance'
import { CLE_TETE_FIL } from '~/utils/teteFil'

/**
 * Contribution citoyenne (FactCheck, IdeaForces, Goodways) dans le fil.
 * Elle n'a pas de page de détail propre : le lien renvoie vers le module, et
 * les compteurs sont affichés sans être actionnables.
 */
const props = defineProps<{ contribution: ContributionCitoyenne }>()
const tete = inject(CLE_TETE_FIL, null)?.value ?? null
/** Le billet de FactCheck, dans le fil seulement. */
const billet = computed(() => !!tete && props.contribution.type === 'factcheck' && !!props.contribution.factcheck)
const { t } = useI18n()
const { formaterDate, formaterNombreCompact } = useFormatLocale()

const STYLES: Record<string, { label: string, vers: string }> = {
  factcheck: { label: 'Afrofactcheck', vers: '/universite/gouvernance/factcheck' },
  ideaforces: { label: 'IdeaForces', vers: '/universite/gouvernance/ideaforces' },
  goodhabits: { label: 'Goodways', vers: '/universite/gouvernance/goodways' },
}

const auteur = computed(() => ({
  nom: `${props.contribution.auteur.prenom} ${props.contribution.auteur.nom}`.trim() || t('publications.anonyme'),
  // « Inconnu » est le repli du serveur, pas un lieu.
  lieu: props.contribution.localisation?.pays && props.contribution.localisation.pays !== 'Inconnu' ? props.contribution.localisation.pays : undefined,
  id: props.contribution.auteur.id,
}))

const quand = computed(() => {
  const d = props.contribution.dateCreation instanceof Date
    ? props.contribution.dateCreation
    : new Date(props.contribution.dateCreation)
  return formaterDate(d, { day: 'numeric', month: 'short', year: 'numeric' })
})
</script>
