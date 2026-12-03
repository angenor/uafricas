<script setup lang="ts">
/**
 * La galerie permanente « Mémoire des familles » (feature 019, US2, FR-008) :
 * chaque édition du concours annuel, la plus récente d'abord. Une édition
 * terminée montre ses lauréats (prix du jury, prix du public) puis toutes ses
 * photos avec leur année, leur récit et leur auteur ; une édition en cours
 * renvoie vers la page du concours pour participer ou voter.
 *
 * Rendue côté serveur : la page est publique et faite pour durer.
 */
import {
  LIBELLES_PHASE_PUBLIQUE,
  type EditionMemoireAPI,
  type ParticipationClasseeAPI,
} from '~/composables/useConcours'

definePageMeta({ layout: false })

const TITRE = 'Mémoire des familles'
const INTRO = 'Photos anciennes et récits des familles africaines, conservés édition après édition.'

useSeoMeta({
  title: `${TITRE} | Activités | AfricanS`,
  description: INTRO,
  ogTitle: `${TITRE} | AfricanS`,
  ogDescription: INTRO,
})

const { memoireDesFamilles } = useConcours()
const { data: editions, error, status } = await useAsyncData('memoire-des-familles', () => memoireDesFamilles())

const terminee = (e: EditionMemoireAPI) => e.phase === 'resultats'

const prixJury = (e: EditionMemoireAPI) =>
  e.participations
    .filter(p => p.place_jury != null && p.place_jury >= 1 && p.place_jury <= 3)
    .sort((a, b) => (a.place_jury ?? 9) - (b.place_jury ?? 9))

const prixPublic = (e: EditionMemoireAPI) =>
  e.participations
    .filter(p => p.rang != null && p.rang >= 1 && p.rang <= 3 && !p.sous_seuil)
    .sort((a, b) => (a.rang ?? 9) - (b.rang ?? 9))

const ordinal = (n: number) => (n === 1 ? '1er' : `${n}e`)

const couleurMedaille = (n: number | null) =>
  n === 1 ? 'text-af-orange' : n === 2 ? 'text-af-atone' : 'text-af-chocolat'

const auteur = (p: ParticipationClasseeAPI) => `${p.auteur.prenom} ${p.auteur.nom}`.trim()

const appelAction = (e: EditionMemoireAPI) => {
  if (e.phase === 'appel') return { libelle: 'Déposer une photo de famille', icone: 'fa-solid fa-camera' }
  if (e.phase === 'vote' || e.phase === 'tableau') return { libelle: 'Voter', icone: 'fa-solid fa-circle-check' }
  return { libelle: 'Voir le concours', icone: 'fa-solid fa-arrow-right' }
}

const messagePhase = (e: EditionMemoireAPI) => {
  if (e.phase === 'appel') return 'Les dépôts sont ouverts : partagez une photo ancienne de votre famille et son histoire.'
  if (e.phase === 'vote' || e.phase === 'tableau') return 'Le vote est ouvert : départagez les photos, deux par deux, sans savoir qui les a déposées.'
  if (e.phase === 'deliberation') return 'Le jury délibère : les lauréats seront bientôt annoncés.'
  return ''
}

/** L'édition où l'on peut encore participer ou voter : l'appel de l'en-tête. */
const editionOuverte = computed(() => (editions.value ?? []).find(e => !terminee(e) && e.phase !== 'deliberation') ?? null)

const annee = (iso: string | null) => (iso ? new Date(iso).getFullYear() : null)
</script>

<template>
  <NuxtLayout name="africans">
    <template #fil-ariane>
      <AfricansFilAriane
        :segments="[
          { libelle: 'Activités', vers: '/activites' },
          { libelle: 'Concours', vers: '/activites/concours' },
          { libelle: TITRE },
        ]"
      />
    </template>

    <!-- Rail : l'idée en deux lignes et la règle, hors du chemin de la galerie. -->
    <template #rail>
      <section class="flex flex-col gap-3 rounded-lg border border-af-bordure bg-af-surface p-4" aria-labelledby="titre-idee">
        <h2 id="titre-idee" class="flex items-center gap-2 text-[15px]/[1.4] font-bold text-af-encre">
          <font-awesome-icon icon="fa-solid fa-book-open" class="text-af-chocolat" /> L'idée
        </h2>
        <p class="text-[13px]/[1.55] text-af-corps">
          Une photo jaunie, un portrait d'aïeul, un mariage au village : une fois par an, chaque famille partage une image, son année et son histoire.
        </p>
      </section>
      <JeuRailAffrontements
        actuel="/activites/concours"
        :astuces="['Déposez une photo ancienne de votre famille, avec son année et son récit.', 'Un jury et le public désignent chacun leurs lauréats.', 'Toutes les photos publiées restent ici, édition après édition.']"
      />
    </template>

    <div class="flex flex-col gap-10 pb-24">
      <JeuEnTeteJeu
        sur-titre="Concours annuel · galerie permanente"
        :titre="TITRE"
        accroche="Les photos anciennes et les récits des familles africaines, gardés pour ne pas se perdre."
        :images="['/medias-jeu/visites/sn-goree-ruelle.jpg', '/medias-jeu/culture/bogolan.jpg']"
        :regles="['Une photo de famille', 'Son année, son récit', 'Jury et public']"
        :stats="editions?.length ? [{ valeur: editions.length, libelle: editions.length > 1 ? 'éditions' : 'édition' }] : []"
      >
        <template v-if="editionOuverte" #action>
          <JeuBoutonJeu :icone="appelAction(editionOuverte).icone" :vers="`/activites/concours/${editionOuverte.id}`">
            {{ appelAction(editionOuverte).libelle }}
          </JeuBoutonJeu>
        </template>
      </JeuEnTeteJeu>

      <div v-if="status === 'pending'" class="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
        <div v-for="i in 3" :key="i" class="h-72 animate-pulse rounded-lg bg-af-bordure" />
      </div>

      <p v-else-if="error" class="text-[14px]/[1.4] text-af-live" role="alert">
        La galerie n'a pas pu être chargée. Réessayez dans un instant.
      </p>

      <JeuEtatVide
        v-else-if="!editions?.length"
        humeur="accueil"
        titre="La première édition arrive bientôt."
        texte="Ouvrez vos albums dès maintenant : une photo ancienne, son année, et l'histoire que votre famille en raconte."
      >
        <JeuBoutonJeu variante="contour" icone="fa-solid fa-camera" vers="/activites/concours">Les autres concours</JeuBoutonJeu>
      </JeuEtatVide>

      <template v-else>
        <section
          v-for="e in editions ?? []"
          :key="e.id"
          class="flex flex-col gap-6 border-t border-af-bordure pt-8 first-of-type:border-t-0 first-of-type:pt-0"
          :aria-labelledby="`edition-${e.id}`"
        >
          <div class="flex flex-col gap-2">
            <div class="flex flex-wrap items-center gap-3">
              <h2 :id="`edition-${e.id}`" class="text-[22px]/[1.3] font-bold text-af-encre">{{ e.titre }}</h2>
              <AfricansEtiquette :ton="terminee(e) ? 'gris' : 'vert'">
                {{ terminee(e) ? `Résultats${annee(e.resultats_at) ? ' ' + annee(e.resultats_at) : ''}` : LIBELLES_PHASE_PUBLIQUE[e.phase] }}
              </AfricansEtiquette>
            </div>
            <p class="max-w-3xl text-[15px]/[1.6] text-af-corps">{{ e.theme }}</p>
          </div>

          <!-- Édition en cours : on y participe ou on y vote sur la page du concours. -->
          <div
            v-if="!terminee(e)"
            class="flex flex-col items-start gap-3 rounded-lg border-2 border-af-encre/10 bg-af-surface p-5 sm:flex-row sm:items-center sm:justify-between"
          >
            <p class="text-[15px]/[1.5] font-semibold text-af-encre">{{ messagePhase(e) }}</p>
            <JeuBoutonJeu :vers="`/activites/concours/${e.id}`" :icone="appelAction(e).icone" class="shrink-0">
              {{ appelAction(e).libelle }}
            </JeuBoutonJeu>
          </div>

          <template v-else>
            <!-- Lauréats -->
            <div class="grid gap-6 lg:grid-cols-2">
              <div v-if="e.jury && prixJury(e).length" class="flex flex-col gap-3">
                <h3 class="flex items-center gap-2 text-[17px]/[1.4] font-bold text-af-encre">
                  <font-awesome-icon icon="fa-solid fa-scale-balanced" class="text-af-chocolat" />
                  Prix du jury
                </h3>
                <ol class="flex flex-col gap-3" role="list">
                  <li v-for="p in prixJury(e)" :key="`j-${p.id}`" class="flex gap-3 rounded-lg border border-af-bordure bg-af-surface p-3">
                    <JeuMediaParticipation :participation="p" :alt="p.legende ?? `Photo lauréate du jury, ${ordinal(p.place_jury!)} prix`" classe-cadre="size-24 shrink-0 rounded-lg" />
                    <div class="flex min-w-0 flex-col gap-1">
                      <p class="flex items-center gap-1.5 text-[14px]/[1.4] font-bold text-af-encre">
                        <font-awesome-icon icon="fa-solid fa-medal" :class="couleurMedaille(p.place_jury)" />
                        {{ ordinal(p.place_jury!) }} prix du jury
                      </p>
                      <p class="text-[13px]/[1.4] text-af-corps">{{ auteur(p) }}<template v-if="p.annee"> · vers {{ p.annee }}</template></p>
                      <p v-if="p.recit" class="line-clamp-2 text-[13px]/[1.5] text-af-corps">{{ p.recit }}</p>
                    </div>
                  </li>
                </ol>
              </div>

              <div v-if="prixPublic(e).length" class="flex flex-col gap-3">
                <h3 class="flex items-center gap-2 text-[17px]/[1.4] font-bold text-af-encre">
                  <font-awesome-icon icon="fa-solid fa-users" class="text-af-chocolat" />
                  Prix du public
                </h3>
                <ol class="flex flex-col gap-3" role="list">
                  <li v-for="p in prixPublic(e)" :key="`p-${p.id}`" class="flex gap-3 rounded-lg border border-af-bordure bg-af-surface p-3">
                    <JeuMediaParticipation :participation="p" :alt="p.legende ?? `Photo lauréate du public, ${ordinal(p.rang!)} prix`" classe-cadre="size-24 shrink-0 rounded-lg" />
                    <div class="flex min-w-0 flex-col gap-1">
                      <p class="flex items-center gap-1.5 text-[14px]/[1.4] font-bold text-af-encre">
                        <font-awesome-icon icon="fa-solid fa-medal" :class="couleurMedaille(p.rang)" />
                        {{ ordinal(p.rang!) }} prix du public
                      </p>
                      <p class="text-[13px]/[1.4] text-af-corps">
                        {{ auteur(p) }}<template v-if="p.annee"> · vers {{ p.annee }}</template><template v-if="p.taux != null"> · {{ p.taux }} % des duels gagnés</template>
                      </p>
                      <p v-if="p.recit" class="line-clamp-2 text-[13px]/[1.5] text-af-corps">{{ p.recit }}</p>
                    </div>
                  </li>
                </ol>
              </div>
            </div>

            <!-- Toutes les photos de l'édition -->
            <div class="flex flex-col gap-3">
              <h3 class="text-[17px]/[1.4] font-bold text-af-encre">
                Toutes les photos <span class="font-normal text-af-atone">({{ e.participations.length }})</span>
              </h3>
              <p v-if="!e.participations.length" class="text-[14px]/[1.5] text-af-corps">Aucune photo publiée pour cette édition.</p>
              <ul v-else class="grid gap-4 sm:grid-cols-2 lg:grid-cols-3" role="list">
                <li v-for="p in e.participations" :key="p.id">
                  <figure class="flex h-full flex-col overflow-hidden rounded-lg border border-af-bordure bg-af-surface">
                    <JeuMediaParticipation
                      :participation="p"
                      :alt="p.legende ?? `Photo de famille partagée par ${auteur(p)}`"
                      classe-cadre="aspect-[4/3] w-full bg-af-fond"
                      :recadrer="false"
                    />
                    <figcaption class="flex flex-1 flex-col gap-2 p-4">
                      <p v-if="p.legende" class="text-[15px]/[1.4] font-bold text-af-encre">{{ p.legende }}</p>
                      <JeuRecitParticipation :recit="p.recit" :annee="p.annee" />
                      <p class="mt-auto flex items-center gap-2 pt-1 text-[13px]/[1.4] font-bold text-af-corps">
                        <AfricansAvatar :src="urlMedia(p.auteur.photo_url)" :nom="auteur(p)" :taille="24" />
                        {{ auteur(p) }}
                      </p>
                    </figcaption>
                  </figure>
                </li>
              </ul>
            </div>
          </template>
        </section>
      </template>
    </div>
  </NuxtLayout>
</template>
