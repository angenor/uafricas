<template>
  <section class="rounded-[10px] border border-af-bordure bg-af-surface p-8 text-center">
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

defineProps<{ partie: PartieAPI }>()
defineEmits<{ rejouer: [] }>()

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
