<script setup lang="ts">
/**
 * Les concours de la plateforme (feature 014) : ceux qui sont ouverts, puis
 * ceux qui sont terminés. Un concours à venir n'est pas annoncé.
 */
import { messageErreurJeu } from '~/composables/useJeu'
import type { ConcoursPublicAPI } from '~/composables/useConcours'

definePageMeta({ layout: false })
const { t } = useI18n()
useHead({ title: () => t('jeu.titre_page', { titre: t('jeu.concours_liste.titre') }) })

const { lister } = useConcours()

const enCours = ref<ConcoursPublicAPI[]>([])
const termines = ref<ConcoursPublicAPI[]>([])
const chargement = ref(true)
const erreur = ref('')

onMounted(async () => {
  try {
    const [a, b] = await Promise.all([
      lister({ phase: 'en_cours', taille: 50 }),
      lister({ phase: 'termines', taille: 24 }),
    ])
    enCours.value = a?.elements ?? []
    termines.value = b?.elements ?? []
  }
  catch (e) {
    erreur.value = messageErreurJeu(e, t('jeu.concours_liste.echec'))
  }
  finally {
    chargement.value = false
  }
})
</script>

<template>
  <NuxtLayout name="africans">
    <template #fil-ariane>
      <AfricansFilAriane :segments="[{ libelle: t('jeu.activites'), vers: '/activites' }, { libelle: t('jeu.concours_liste.titre') }]" />
    </template>

    <template #rail>
      <JeuRailAffrontements
        actuel="/activites/concours"
        :astuces="['Déposez une photo ou une vidéo : elle est relue avant publication.', 'Votez à l\'aveugle, deux par deux : jamais votre photo, jamais l\'auteur.', 'Le podium sort des votes de la communauté.']"
      />
    </template>

    <div class="flex flex-col gap-10 pb-24">
      <JeuEnTeteJeu
        sur-titre="Concours de la communauté"
        :titre="t('jeu.concours_liste.titre')"
        accroche="Votre plus belle photo contre celles des autres : la communauté désigne le podium."
        :images="['/medias-jeu/culture/kente.jpg', '/medias-jeu/culture/marche-poisson-soumbedioune.jpg']"
        :regles="['Déposer', 'Voter à l\'aveugle', 'Monter sur le podium']"
        :stats="[{ valeur: enCours.length, libelle: enCours.length > 1 ? 'concours ouverts' : 'concours ouvert' }]"
      />

      <NuxtLink
        to="/activites/memoire-des-familles"
        class="group relative flex items-center gap-4 overflow-hidden rounded-lg border-2 border-af-encre/10 bg-af-surface p-4 transition active:translate-y-1 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-af-chocolat"
      >
        <span class="grid size-14 shrink-0 place-items-center rounded-lg bg-af-chocolat text-[22px] text-white" aria-hidden="true">
          <font-awesome-icon icon="fa-solid fa-book-open" />
        </span>
        <span class="min-w-0 flex-1">
          <span class="block text-[17px]/[1.3] font-bold text-af-encre group-hover:text-af-chocolat">Mémoire des familles</span>
          <span class="block text-[13.5px]/[1.45] text-af-corps">Les photos anciennes et les récits des familles, édition après édition.</span>
        </span>
        <font-awesome-icon icon="fa-solid fa-arrow-right" class="shrink-0 text-af-chocolat transition group-hover:translate-x-0.5" />
      </NuxtLink>

      <p v-if="erreur" class="text-[14px]/[1.4] text-af-live" role="alert">{{ erreur }}</p>
      <div v-if="chargement" class="grid gap-4 sm:grid-cols-2">
        <div v-for="i in 2" :key="i" class="h-72 animate-pulse rounded-lg bg-af-bordure" />
      </div>

      <template v-else>
        <section class="flex flex-col gap-4">
          <h2 class="flex items-center gap-2 text-[20px]/[1.3] font-bold text-af-encre">
            <span v-if="enCours.length" class="size-2.5 rounded-full bg-af-live" aria-hidden="true" />
            {{ t('jeu.concours_liste.en_cours') }}
          </h2>
          <JeuEtatVide v-if="!enCours.length" titre="Aucun concours ouvert pour l'instant." texte="Le prochain arrive bientôt. Revoyez les podiums en attendant.">
            <JeuBoutonJeu variante="contour" icone="fa-solid fa-gamepad" vers="/activites">Autres jeux</JeuBoutonJeu>
          </JeuEtatVide>
          <div v-else class="grid gap-4 sm:grid-cols-2">
            <JeuCarteConcours v-for="c in enCours" :key="c.id" :concours="c" />
          </div>
        </section>

        <section v-if="termines.length" class="flex flex-col gap-4">
          <h2 class="flex items-center gap-2 text-[20px]/[1.3] font-bold text-af-encre">
            <font-awesome-icon icon="fa-solid fa-trophy" class="text-af-or" /> {{ t('jeu.concours_liste.termines') }}
          </h2>
          <div class="grid gap-4 sm:grid-cols-2">
            <JeuCarteConcours v-for="c in termines" :key="c.id" :concours="c" />
          </div>
        </section>
      </template>
    </div>
  </NuxtLayout>
</template>
