<script setup lang="ts">
/**
 * Page Télé : vitrine éditorialisée (US1).
 *
 * Une vedette occupe tout l'écran à l'ouverture, puis le défilement révèle une
 * section par chaîne, chargée par pages successives.
 *
 * La barre posée au pied de la vedette ne filtre plus sur place : chacune de
 * ses pastilles mène à sa page dédiée (`/medias/tele/{international,
 * thematiques,territoires,direct}`), où la sélection se fait en pleine page.
 * La vitrine reste donc le catalogue complet, sans état de filtre.
 */
import type { ProgrammeVedette } from '~/composables/useTelevision'

definePageMeta({ layout: false })

const { obtenirVedette, chargement } = useTelevision()
const { t } = useI18n()

useHead({
  title: () => t('media.page_tele.meta_titre'),
  meta: [
    {
      name: 'description',
      content: () => t('media.page_tele.meta_description'),
    },
  ],
})

const vedette = ref<ProgrammeVedette | null>(null)

const presentationOuverte = ref(false)
const reglesOuvertes = ref(false)
const propositionOuverte = ref(false)

onMounted(async () => {
  vedette.value = await obtenirVedette()
})
</script>

<template>
  <NuxtLayout name="africans-cinema">
    <!-- La vedette occupe le slot BANDEAU, pleine largeur : c'est ce qui garde
         l'écran d'accueil cinématographique de FR-002 sans sortir du gabarit.
         La barre de navigation vers les pages dédiées en est le pied. -->
    <template #bandeau>
      <MediaVedettePleinEcran
        :programme="vedette"
        :chargement="chargement && !vedette"
      >
        <template #filtres>
          <MediaBarreFiltresTele />
        </template>
      </MediaVedettePleinEcran>
    </template>

    <template #fil-ariane>
      <AfricansFilAriane :segments="[{ libelle: 'Africamood', vers: '/medias' }, { libelle: t('media.nav.tele') }]">
        <template #action>
          <AfricansBouton icone="fa-solid fa-plus" @click="propositionOuverte = true">
            {{ t('media.page_tele.proposer_contenu') }}
          </AfricansBouton>
        </template>
      </AfricansFilAriane>
    </template>

    <div class="flex flex-col gap-10">
      <div>
        <h2 class="text-[24px]/[1.3] font-bold text-af-encre">{{ t('media.page_tele.titre') }}</h2>
        <p class="mt-1 text-[14px]/[1.5] text-af-corps">
          {{ t('media.page_tele.sous_titre') }}
        </p>
      </div>

      <!-- Actions secondaires : le bouton de proposition principal vit dans le
           fil d'Ariane, comme sur les autres modules. Ne restent ici que ce qui
           explique et ce qui encadre. -->
      <div class="flex flex-wrap gap-3">
        <AfricansBouton variante="secondaire" icone="fa-solid fa-circle-question" @click="presentationOuverte = true">
          {{ t('media.page_tele.c_est_quoi') }}
        </AfricansBouton>
        <AfricansBouton variante="secondaire" icone="fa-solid fa-shield-halved" @click="reglesOuvertes = true">
          {{ t('media.nav.regles_contenu') }}

        </AfricansBouton>
      </div>

      <MediaTeleDecouverteModale v-model="presentationOuverte" />

      <!-- Contenus interdits et conséquences d'un signalement (FR-048). -->
      <MediaReglesContenuModal
        :open="reglesOuvertes"
        @close="reglesOuvertes = false"
      />

      <!-- Toute proposition part en attente de validation (FR-031). -->
      <MediaProposerMediaModal
        :is-open="propositionOuverte"
        :types-offerts="['chaine_tv', 'emission_tele']"
        @close="propositionOuverte = false"
      />

      <MediaCatalogueChainesTele />
    </div>
  </NuxtLayout>
</template>
