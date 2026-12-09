<script setup lang="ts">
/**
 * Barre d'entrée dans le catalogue Télé.
 *
 * Chaque pastille mène à sa page dédiée, où la sélection se fait en pleine
 * page plutôt que dans un panneau posé sur la vidéo :
 *   • Africans Télé International → `/medias/tele/international` : chaînes de
 *     la plateforme (09o), affinées par leurs 44 lignes éditoriales (09u) ;
 *   • Africans Thématique → `/medias/tele/thematiques` : les 22 genres de
 *     grille (09s), toutes origines confondues ;
 *   • Territoires → `/medias/tele/territoires` : territoire COUVERT par la
 *     chaîne (`support_territoire`, 09v), continentales comprises ;
 *   • En direct → `/medias/tele/direct` : chaînes à l'antenne.
 *
 * Montée en pied de vedette sur la vitrine, et en tête des pages dédiées, où
 * la pastille de la page courante est allumée : on passe d'une famille à
 * l'autre sans revenir à la vitrine.
 */
import type { FamilleTele } from '~/utils/media'

defineProps<{
  /** Famille de la page courante ; absente sur la vitrine. */
  actif?: FamilleTele
  /** Alignée à gauche, sans conteneur centré : en tête des pages dédiées,
   *  sous un titre lui-même aligné à gauche. */
  enTete?: boolean
}>()

const { t } = useI18n()

// Les deux premiers libellés sont des marques : jamais traduits.
const familles = computed<{ cle: FamilleTele, libelle: string, icone: string }[]>(() => [
  { cle: 'international', libelle: 'Africans Télé International', icone: 'fa-solid fa-globe' },
  { cle: 'thematiques', libelle: 'Africans Thématique', icone: 'fa-solid fa-tags' },
  { cle: 'territoires', libelle: t('media.nav.territoires'), icone: 'fa-solid fa-earth-africa' },
  { cle: 'direct', libelle: t('commun.etats.en_direct'), icone: '' },
])

const classePastille = (actif: boolean) => [
  'inline-flex shrink-0 items-center gap-2 rounded-full px-4 py-2 text-sm font-semibold whitespace-nowrap transition-colors',
  'focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-af-orange',
  actif
    ? 'bg-af-orange text-black'
    : 'bg-white/10 text-white ring-1 ring-white/25 backdrop-blur-xs hover:bg-white/20',
]
</script>

<template>
  <!-- Le chocolat de la charte plutôt qu'un gris neutre : la barre se lit comme
       un élément de la page, non comme un voile posé sur la vidéo. Défilement
       horizontal sous `sm` : la barre tient sur une ligne et ne mange pas la
       vedette sur les petits écrans. -->
  <nav :aria-label="t('media.barre_filtres_tele.aria')"
 :class="enTete ? '' : 'max-w-6xl mx-auto px-4'">
    <div
      class="flex flex-nowrap sm:flex-wrap items-center justify-start gap-2 sm:gap-3 overflow-x-auto rounded-2xl bg-linear-to-r from-black/85 via-af-chocolat/45 to-black/85 ring-1 ring-af-orange/35 backdrop-blur-md shadow-lg shadow-black/50 px-3 py-2.5"
      :class="enTete ? 'w-fit max-w-full' : 'sm:justify-center'"
    >
      <NuxtLink
        v-for="f in familles"
        :key="f.cle"
        :to="`/medias/tele/${f.cle}`"
        :class="classePastille(actif === f.cle)"
        :aria-current="actif === f.cle ? 'page' : undefined"
      >
        <span
          v-if="f.cle === 'direct'"
          class="w-2 h-2 rounded-full bg-af-live"
          :class="actif === f.cle ? '' : 'animate-pulse'"
        />
        <font-awesome-icon v-else :icon="f.icone" class="w-4 h-4" />
        {{ f.libelle }}
        <font-awesome-icon v-if="f.cle !== 'direct'" icon="fa-solid fa-chevron-right" class="w-2.5 h-2.5 opacity-60" />
      </NuxtLink>
    </div>
  </nav>
</template>
