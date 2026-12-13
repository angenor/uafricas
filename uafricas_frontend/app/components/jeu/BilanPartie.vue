<template>
  <!-- Étape du Tour d'Afrique (feature 020) : l'écran de fin ludique. -->
  <JeuLudiqueEcranFin
    v-if="partie.cadre === 'etape' && partie.etape"
    :titre="partie.etape.etoiles > 0 ? `Étape réussie : ${partie.etape.nom}` : `Étape à retenter : ${partie.etape.nom}`"
    :score="partie.score_gagne"
    :etoiles="partie.etape.etoiles"
    :phrase="phraseEtape"
    :celebrer="celebrer"
  >
    <!-- Tampon du passeport (feature 025) : posé à la première réussite. -->
    <div v-if="partie.etape.tampon_at" class="flex flex-col items-center gap-1">
      <JeuVoyageTamponPays
        :nom="partie.etape.nom"
        :date="partie.etape.tampon_at"
        :etoiles="partie.etape.meilleures_etoiles"
        grand
        :class="partie.etape.premier_tampon ? 'motion-safe:animate-[tampon-pose_0.5s_ease-out]' : ''"
      />
      <p v-if="partie.etape.premier_tampon" class="text-[13px] font-bold text-af-chocolat">Passeport tamponné !</p>
    </div>

    <!-- Souvenirs déballés : un par étoile nouvelle (R1, R2). -->
    <section v-if="partie.etape.souvenirs_gagnes?.length" class="flex w-full max-w-md flex-col gap-2" aria-labelledby="titre-souvenirs">
      <h3 id="titre-souvenirs" class="text-[15px] font-bold text-af-encre">
        Vous rapportez {{ partie.etape.souvenirs_gagnes.length }} souvenir{{ partie.etape.souvenirs_gagnes.length > 1 ? 's' : '' }}
      </h3>
      <ul class="flex flex-wrap justify-center gap-3" role="list">
        <li
          v-for="(s, i) in partie.etape.souvenirs_gagnes"
          :key="s.rang"
          class="flex w-28 flex-col items-center gap-1.5 text-center motion-safe:animate-[griot-entree_0.4s_ease-out_both]"
          :style="{ animationDelay: `${i * 0.25}s` }"
        >
          <img :src="s.image_url" :alt="s.alternative" class="size-24 rounded-lg object-cover shadow-md ring-2 ring-af-or/60">
          <span class="text-[13px] font-bold text-af-encre">{{ s.nom }}</span>
          <span class="text-[10.5px]/[1.3] text-af-atone">{{ s.credit }}</span>
        </li>
      </ul>
    </section>

    <p v-if="partie.etape.salut_langue" class="text-[14px] text-af-corps">
      <font-awesome-icon icon="fa-solid fa-comment-dots" class="text-af-chocolat" />
      Le salut de votre arrivée était en <strong class="text-af-encre">{{ partie.etape.salut_langue }}</strong>.
    </p>

    <p class="text-[14px]/[1.5] text-af-corps">
      {{ partie.bonnes }} bonne{{ partie.bonnes > 1 ? 's' : '' }} réponse{{ partie.bonnes > 1 ? 's' : '' }} sur {{ partie.nombre_epreuves }}.
      Meilleure note gardée :
      <strong class="text-af-encre">{{ partie.etape.meilleures_etoiles }} étoile{{ partie.etape.meilleures_etoiles > 1 ? 's' : '' }}</strong>.
    </p>
    <p v-if="partie.etape.prime > 0" class="text-[14px]/[1.5] font-semibold text-af-vert">
      Prime d'étoiles nouvelles : +{{ partie.etape.prime }} au score de jeu (comprise ci-dessus).
    </p>
    <p
      v-if="partie.etape.pays_ouverts.length"
      class="max-w-md rounded-lg bg-af-chocolat/10 px-4 py-2 text-[14px]/[1.5] font-semibold text-af-chocolat"
    >
      <font-awesome-icon icon="fa-solid fa-route" class="mr-1.5" />
      Nouveau{{ partie.etape.pays_ouverts.length > 1 ? 'x' : '' }} pays ouvert{{ partie.etape.pays_ouverts.length > 1 ? 's' : '' }} :
      {{ partie.etape.pays_ouverts.map(nomPays).join(', ') }}
    </p>
    <ol
      v-if="partie.reponses?.length"
      class="flex flex-wrap justify-center gap-2"
      aria-label="Détail des réponses"
    >
      <li
        v-for="reponse in partie.reponses"
        :key="reponse.rang"
        class="grid size-8 place-items-center rounded-full text-[13px] font-bold"
        :class="classesIssue[reponse.issue]"
        :title="libellesIssue[reponse.issue]"
      >
        {{ reponse.rang }}
        <span class="sr-only">: {{ libellesIssue[reponse.issue] }}</span>
      </li>
    </ol>

    <template #actions>
      <JeuBoutonJeu icone="fa-solid fa-map" :vers="lienPlateau">
        Retour à la carte
      </JeuBoutonJeu>
      <JeuBoutonJeu variante="contour" icone="fa-solid fa-rotate-right" @click="$emit('rejouerEtape')">
        {{ partie.etape.etoiles > 0 ? 'Rejouer l\'étape' : 'Réessayer' }}
      </JeuBoutonJeu>
    </template>
  </JeuLudiqueEcranFin>

  <section v-else class="rounded-lg border border-af-bordure bg-af-surface p-8 text-center">
    <font-awesome-icon icon="fa-solid fa-trophy" class="text-4xl text-af-chocolat" />
    <h2 class="mt-4 text-[24px]/[1.3] font-bold text-af-encre">
      <template v-if="partie.cadre === 'defi'">{{ t('jeu.bilan.defi_termine') }}</template>
      <template v-else-if="partie.cadre === 'duel'">{{ t('jeu.bilan.duel_joue') }}</template>
      <template v-else>{{ partie.etat === 'close' ? t('jeu.bilan.interrompue') : t('jeu.bilan.terminee') }}</template>
    </h2>

    <p v-if="partie.cadre === 'defi'" class="mt-2 text-[14px]/[1.5] text-af-atone">
      {{ t('jeu.bilan.prime_defi') }}
    </p>

    <p v-if="partie.cadre === 'duel'" class="mt-2 text-[14px]/[1.5] text-af-atone">
      {{ t('jeu.bilan.duel_rien') }}
    </p>

    <p v-if="partie.cadre === 'entrainement'" class="mt-2 text-[14px]/[1.5] text-af-atone">
      {{ t('jeu.bilan.entrainement') }}
    </p>

    <dl class="mx-auto mt-6 grid max-w-md gap-4" :class="partie.cadre === 'duel' ? 'max-w-[10rem] grid-cols-1' : 'grid-cols-3'">
      <div class="rounded-lg bg-af-fond p-4">
        <dt class="text-[13px]/[1.4] text-af-atone">{{ t('jeu.bilan.bonnes_reponses') }}</dt>
        <dd class="mt-1 text-[22px]/[1.2] font-bold text-af-encre">
          {{ partie.bonnes }}<span class="text-[14px] font-normal text-af-atone"> / {{ partie.nombre_epreuves }}</span>
        </dd>
      </div>
      <div v-if="partie.cadre !== 'duel'" class="rounded-lg bg-af-fond p-4">
        <dt class="text-[13px]/[1.4] text-af-atone">{{ t('jeu.bilan.score_gagne') }}</dt>
        <dd class="mt-1 text-[22px]/[1.2] font-bold text-af-vert">+{{ formaterNombre(partie.score_gagne) }}</dd>
      </div>
      <div v-if="partie.cadre !== 'duel'" class="rounded-lg bg-af-fond p-4">
        <dt class="text-[13px]/[1.4] text-af-atone">{{ t('jeu.resume_joueur.score_total') }}</dt>
        <dd class="mt-1 text-[22px]/[1.2] font-bold text-af-encre">{{ formaterNombre(partie.score_total ?? 0) }}</dd>
      </div>
    </dl>

    <p v-if="partie.rang_saison" class="mt-4 text-[14px]/[1.5] text-af-corps">
      <i18n-t scope="global" keypath="jeu.bilan.rang_championship" tag="span">
        <template #rang><strong class="text-af-chocolat">{{ partie.rang_saison }}<sup>{{ partie.rang_saison === 1 ? t('jeu.bilan.suffixe_premier') : suffixeRang(partie.rang_saison) }}</sup></strong></template>
      </i18n-t>
      <NuxtLink to="/activites/championship" class="font-bold text-af-chocolat underline-offset-2 hover:underline">
        {{ t('jeu.carte_defi.voir_classement') }}
      </NuxtLink>
    </p>

    <!-- Le fil des réponses, dans l'ordre : il dit où la partie s'est jouée. -->
    <ol
      v-if="partie.reponses?.length"
      class="mt-6 flex flex-wrap justify-center gap-2"
      :aria-label="t('jeu.bilan.detail_reponses')"
    >
      <li
        v-for="reponse in partie.reponses"
        :key="reponse.rang"
        class="grid size-8 place-items-center rounded-full text-[13px] font-bold"
        :class="classesIssue[reponse.issue]"
        :title="t(libellesIssue[reponse.issue])"
      >
        {{ reponse.rang }}
        <span class="sr-only">: {{ t(libellesIssue[reponse.issue]) }}</span>
      </li>
    </ol>

    <!-- Un défi n'a qu'un essai : pas de « Rejouer », mais un classement. -->
    <div v-if="partie.cadre === 'defi'" class="mt-8 flex flex-wrap justify-center gap-4">
      <AfricansBouton icone="fa-solid fa-ranking-star" :vers="`/activites/defis/${partie.defi_id}`">
        {{ t('jeu.bilan.classement_defi') }}
      </AfricansBouton>
      <AfricansBouton variante="secondaire" vers="/activites">
        {{ t('jeu.bilan.retour_activites') }}
      </AfricansBouton>
    </div>
    <div v-else-if="partie.cadre === 'duel'" class="mt-8 flex flex-wrap justify-center gap-4">
      <AfricansBouton icone="fa-solid fa-hand-fist" :vers="`/activites/duels/${partie.duel_id}`">
        {{ t('jeu.bilan.voir_duel') }}
      </AfricansBouton>
      <AfricansBouton variante="secondaire" vers="/activites/duels">{{ t('jeu.bilan.mes_duels') }}</AfricansBouton>
    </div>
    <div v-else class="mt-8 flex flex-wrap justify-center gap-4">
      <AfricansBouton v-if="partie.module" icone="fa-solid fa-rotate-right" @click="$emit('rejouer')">
        {{ t('jeu.bilan.rejouer') }}
      </AfricansBouton>
      <AfricansBouton variante="secondaire" :vers="partie.module ? `/activites/${partie.module}` : '/activites'">
        {{ partie.module ? t('jeu.bilan.retour_module') : t('jeu.bilan.retour_activites') }}
      </AfricansBouton>
    </div>
  </section>
</template>

<script setup lang="ts">
import type { IssueReponse, PartieAPI } from '~/composables/useJeu'
import { NOMS_PAYS_FR } from '~/utils/carteAfrique'

const props = withDefaults(defineProps<{
  partie: PartieAPI
  /** La partie vient de se terminer ici : l'écran de fin d'étape célèbre (sons, animations). */
  celebrer?: boolean
}>(), { celebrer: true })
defineEmits<{ rejouer: [], rejouerEtape: [] }>()

// `NOMS_PAYS_FR` est écrit sans accents (clés de recherche) : le nom affiché
// vient d'abord du navigateur, qui connaît « Guinée » et « Guinée-Bissau ».
const nomsRegions = import.meta.client && typeof Intl.DisplayNames === 'function'
  ? new Intl.DisplayNames(['fr'], { type: 'region' })
  : null
const nomPays = (iso: string) => {
  try {
    const nom = nomsRegions?.of(iso.toUpperCase())
    if (nom && nom !== iso.toUpperCase()) return nom
  }
  catch { /* code inconnu : repli ci-dessous */ }
  return NOMS_PAYS_FR[iso.toLowerCase()] ?? iso.toUpperCase()
}

/** Le plateau, avec les pays que l'étape vient d'ouvrir pour les faire pulser. */
const lienPlateau = computed(() => {
  // `arrivee` : le pion revient sur le pays joué, réussi ou non (feature 025, R3).
  const q = new URLSearchParams()
  const iso = props.partie.etape?.iso ?? props.partie.pays_etape?.iso
  if (iso) q.set('arrivee', iso.toLowerCase())
  const ouverts = props.partie.etape?.pays_ouverts ?? []
  if (ouverts.length) q.set('ouverts', ouverts.join(','))
  const chaine = q.toString()
  return chaine ? `/activites/tour-afrique?${chaine}` : '/activites/tour-afrique'
})

const phraseEtape = computed(() => {
  const e = props.partie.etape
  if (!e) return null
  if (e.etoiles === 0) return `${e.nom} vous résiste encore. Une autre tentative ?`
  if (e.etoiles === 3) return `Trois étoiles ! ${e.nom} n'a plus de secret pour vous.`
  return 'Belle étape ! Rejouez pour viser les trois étoiles.'
})

const { t } = useI18n()
const { formaterNombre } = useFormatLocale()
const suffixeRang = useSuffixeRang()

const classesIssue: Record<IssueReponse, string> = {
  bonne: 'bg-af-vert text-white',
  mauvaise: 'bg-af-live text-white',
  sans_reponse: 'bg-af-bordure text-af-corps',
  injouable: 'border border-dashed border-af-bordure text-af-atone',
}

const libellesIssue: Record<IssueReponse, string> = {
  bonne: 'jeu.bilan.issue.bonne',
  mauvaise: 'jeu.bilan.issue.mauvaise',
  sans_reponse: 'jeu.bilan.issue.sans_reponse',
  injouable: 'jeu.bilan.issue.injouable',
}
</script>
