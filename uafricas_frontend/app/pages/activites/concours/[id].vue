<script setup lang="ts">
/**
 * La page d'un concours (feature 014), qui change avec sa phase :
 *   appel     → règlement, dépôt, état de ma photo, galerie anonyme
 *   vote      → confrontations à l'aveugle, galerie anonyme
 *   résultats → podium et galerie classée, auteurs révélés
 *   annulé    → motif, galerie
 *
 * Rendue côté serveur pour le partage (titre, Open Graph). Le bloc `moi` n'y
 * est pas : le jeton vit dans le navigateur, il est relu au montage.
 */
import { messageErreurJeu } from '~/composables/useJeu'
import {
  LIBELLES_MA_PARTICIPATION,
  LIBELLES_PHASE_PUBLIQUE,
  type ConcoursPublicAPI,
  type MaParticipationAPI,
  type ParticipationAnonymeAPI,
  type ParticipationClasseeAPI,
} from '~/composables/useConcours'
import { libelleModulePlateforme } from '~/utils/modulesPlateforme'

definePageMeta({ layout: false })

const { t } = useI18n()
const { formaterDate } = useFormatLocale()
const route = useRoute()
const id = computed(() => String(route.params.id))
const userStore = useUserStore()
const { obtenir, galerie, retirer } = useConcours()

const erreur = ref('')
const { data: concours, error } = await useAsyncData(`concours-${id.value}`, () => obtenir(id.value))

/** Relecture côté navigateur : `refresh()` est ignoré pendant l'hydratation. */
const relire = async () => {
  try {
    concours.value = await obtenir(id.value)
  }
  catch (e) {
    erreur.value = messageErreurJeu(e, t('jeu.concours_page.echec_relecture'))
  }
}
const photos = ref<Array<ParticipationAnonymeAPI | ParticipationClasseeAPI>>([])
const remplacee = ref<MaParticipationAPI | null>(null)

// `urlMedia` lit la configuration : appelé dans un getter de `useSeoMeta`, il
// l'est hors du contexte du composant au rendu serveur (erreur 500 au
// chargement direct). La base est donc lue ici, une fois, dans `setup`.
const apiBase = useRuntimeConfig().public.apiBaseUrl as string
const imageOg = computed(() => {
  const chemin = concours.value?.image_url
  if (!chemin) return undefined
  return /^https?:\/\//.test(chemin) ? chemin : `${apiBase}${chemin}`
})

useSeoMeta({
  title: () => concours.value
    ? t('jeu.concours_page.titre_page', { titre: concours.value.titre })
    : t('jeu.concours_page.titre_page_defaut'),
})
useApercuSocial(() => concours.value && { titre: concours.value.titre, description: concours.value.theme, image: imageOg.value })

const chargerGalerie = async () => {
  try {
    photos.value = (await galerie(id.value)) ?? []
  }
  catch {
    photos.value = []
  }
}

const recharger = async () => {
  await relire()
  await chargerGalerie()
}

onMounted(async () => {
  // Le rendu serveur n'a pas de jeton : on relit pour obtenir le bloc `moi`.
  // Après un rechargement, le jeton d'accès (gardé en mémoire) est restauré
  // APRÈS le montage : on relit donc dès qu'il apparaît, pas seulement s'il
  // est déjà là.
  watch(() => userStore.accessToken, (jeton) => { if (jeton) relire() }, { immediate: true })
  await chargerGalerie()
})

const moi = computed(() => concours.value?.moi ?? null)
const photosClassees = computed(() =>
  photos.value.filter((p): p is ParticipationClasseeAPI => 'auteur' in p))
// Les plus récentes d'abord : c'est la dernière photo déposée qu'on cherche.
const mesActives = computed(() =>
  (moi.value?.participations ?? []).filter(p => p.etat !== 'retiree').slice().reverse())
/**
 * Une photo refusée ne se remplace que s'il reste de la place : la remettre en
 * attente la rend active, et le plafond du concours compte (le serveur refuse).
 */
const remplacable = (p: MaParticipationAPI) =>
  p.etat === 'en_attente' || (p.etat === 'rejetee' && !!moi.value?.peut_participer)
const phase = computed(() => concours.value?.phase)
const estVideo = computed(() => concours.value?.format === 'video')
const memoire = computed(() => concours.value?.collection === 'memoire_familles')
/** « photo » ou « vidéo », pour les libellés. */
const media = computed(() => estVideo.value ? 'vidéo' : 'photo')
const medias = computed(() => estVideo.value ? 'vidéos' : 'photos')
const typeConcours = computed(() => {
  const c = concours.value
  if (!c) return ''
  if (memoire.value) return 'Mémoire des familles'
  if (c.mode === 'tournoi') return `Tournoi de ${medias.value} · tableau de ${c.taille_tableau}`
  return estVideo.value ? 'Défi vidéo' : t('jeu.carte_concours.bataille')
})

const dateCourte = (iso: string) =>
  formaterDate(iso, { day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit' })

const classeEtat = (etat: MaParticipationAPI['etat']) => ({
  en_attente: 'bg-af-orange/15 text-af-chocolat',
  publiee: 'bg-af-vert/15 text-af-vert',
  rejetee: 'bg-af-live/10 text-af-live',
  retiree: 'bg-af-bordure text-af-corps',
  suspendue: 'bg-af-live/10 text-af-live',
}[etat])

const retirerMaPhoto = async (p: MaParticipationAPI) => {
  if (!confirm(estVideo.value ? 'Retirer votre vidéo de ce concours ?' : t('jeu.concours_page.confirmer_retrait'))) return
  erreur.value = ''
  try {
    await retirer(id.value, p.id)
    await recharger()
  }
  catch (e) {
    erreur.value = messageErreurJeu(e, t('commun.etats.erreur_generique'))
  }
}

const apresDepot = async () => {
  remplacee.value = null
  await recharger()
}

const versConnexion = () => navigateTo({ path: '/login', query: { redirect: route.fullPath } })
</script>

<template>
  <NuxtLayout name="africans">
    <template #fil-ariane>
      <AfricansFilAriane
        :segments="[
          { libelle: t('jeu.activites'), vers: '/activites' },
          { libelle: t('jeu.concours_liste.titre'), vers: '/activites/concours' },
          { libelle: concours?.titre ?? t('jeu.concours_liste.titre') },
        ]"
      />
    </template>

    <!-- Rail : le règlement et les règles du vote, hors du chemin du jeu. -->
    <template v-if="concours" #rail>
      <section class="flex flex-col gap-3 rounded-lg border border-af-bordure bg-af-surface p-4" aria-labelledby="titre-reglement">
        <h2 id="titre-reglement" class="flex items-center gap-2 text-[15px]/[1.4] font-bold text-af-encre">
          <font-awesome-icon icon="fa-solid fa-scale-balanced" class="text-af-chocolat" /> {{ t('jeu.concours_page.reglement') }}
        </h2>
        <p class="text-[13px]/[1.55] whitespace-pre-line text-af-corps">{{ concours.reglement }}</p>
        <JeuReglesVote />
      </section>
      <JeuRailAffrontements actuel="/activites/concours" />
    </template>

    <div class="flex flex-col gap-8 pb-24">
      <p v-if="error || !concours" class="rounded-lg border border-af-bordure bg-af-surface px-5 py-8 text-center text-af-corps">
        {{ t('jeu.concours_page.introuvable') }}
      </p>

      <template v-else>
        <JeuEnTeteJeu
          :sur-titre="`${typeConcours}${concours.rattachement ? ' · ' + libelleModulePlateforme(concours.rattachement) : ''}`"
          :titre="concours.titre"
          :accroche="concours.theme"
          :images="urlMedia(concours.image_url) ? [urlMedia(concours.image_url)!] : ['/medias-jeu/culture/kente.jpg']"
          :regles="phase === 'appel' ? [`Une ${media}`, 'Relue avant publication', 'Vote à l\'aveugle'] : phase === 'vote' ? [`Deux ${medias}`, 'Une préférence', 'Sans nom d\'auteur'] : []"
          :stats="[
            { valeur: t(LIBELLES_PHASE_PUBLIQUE[concours.phase]), libelle: 'étape' },
            ...(phase === 'appel' ? [{ valeur: dateCourte(concours.vote_debut), libelle: 'fin des dépôts' }] : []),
            ...(phase === 'vote' ? [{ valeur: dateCourte(concours.vote_fin), libelle: 'fin du vote' }] : []),
            { valeur: concours.participations_publiees, libelle: `${concours.participations_publiees > 1 ? medias : media} en lice` },
          ]"
        >
          <template #action>
            <JeuBoutonJeu v-if="phase === 'appel'" icone="fa-solid fa-upload" vers="#deposer">Déposer ma {{ media }}</JeuBoutonJeu>
            <JeuBoutonJeu v-else-if="phase === 'vote'" icone="fa-solid fa-heart" vers="#voter">Voter</JeuBoutonJeu>
            <NuxtLink v-if="memoire" to="/activites/memoire-des-familles" class="text-[13px] font-bold text-white/85 underline-offset-4 hover:underline">
              <font-awesome-icon icon="fa-solid fa-book-open" class="me-1.5" />La galerie, édition par édition
            </NuxtLink>
            <CommonBoutonPartager sombre :texte="`Concours « ${concours.titre} » sur AfricanS`" />
          </template>
        </JeuEnTeteJeu>

        <p v-if="phase === 'annule'" class="rounded-lg border border-af-bordure bg-af-surface px-5 py-4 text-[15px]/[1.5] text-af-encre">
          <template v-if="concours.motif_annulation">{{ t('jeu.concours_page.annule_motif', { motif: concours.motif_annulation }) }}</template>
          <template v-else>{{ t('jeu.concours_page.annule') }}</template>
          {{ estVideo ? 'Les vidéos publiées ont reçu leur récompense de participation.' : t('jeu.concours_page.recompense') }}
        </p>

        <p v-if="erreur" class="text-[14px]/[1.4] text-af-live" role="alert">{{ erreur }}</p>

        <!-- Appel à participation : mes photos et le dépôt -->
        <section v-if="phase === 'appel'" id="deposer" class="scroll-mt-24">
          <div class="flex flex-col gap-4">
            <template v-if="moi">
              <article
                v-for="p in mesActives"
                :key="p.id"
                class="flex gap-4 rounded-lg border border-af-bordure bg-af-surface p-4"
              >
                <JeuMediaParticipation :participation="p" :alt="estVideo ? 'Ma vidéo' : t('jeu.concours_page.ma_photo')" classe-cadre="size-24 shrink-0 rounded-lg" />
                <div class="flex min-w-0 flex-1 flex-col gap-1.5">
                  <span class="w-fit rounded-full px-2.5 py-0.5 text-[12px] font-bold" :class="classeEtat(p.etat)">{{ t(LIBELLES_MA_PARTICIPATION[p.etat]) }}</span>
                  <p v-if="p.legende" class="text-[14px]/[1.4] text-af-encre">{{ p.legende }}</p>
                  <JeuRecitParticipation :recit="p.recit" :annee="p.annee" :lignes="2" />
                  <p v-if="p.motif_rejet" class="text-[13px]/[1.4] text-af-live">{{ t('jeu.concours_page.motif', { motif: p.motif_rejet }) }}</p>
                  <div class="mt-auto flex flex-wrap gap-x-4 gap-y-1 text-[13px] font-bold">
                    <button v-if="remplacable(p)" type="button" class="text-af-chocolat hover:underline" @click="remplacee = p">
                      <font-awesome-icon icon="fa-solid fa-pen" class="me-1" />{{ t('jeu.concours_page.remplacer') }}
                    </button>
                    <button type="button" class="text-af-corps hover:underline" @click="retirerMaPhoto(p)">
                      <font-awesome-icon icon="fa-solid fa-trash" class="me-1" />{{ t('commun.actions.retirer') }}
                    </button>
                  </div>
                </div>
              </article>

              <JeuDeposerParticipation
                v-if="remplacee"
                :key="remplacee.id"
                :concours-id="concours.id"
                :format="concours.format"
                :collection="concours.collection"
                :recit-requis="concours.recit_requis"
                :remplace="remplacee"
                @depose="apresDepot"
                @annuler="remplacee = null"
              />
              <JeuDeposerParticipation
                v-else-if="moi.peut_participer"
                :concours-id="concours.id"
                :format="concours.format"
                :collection="concours.collection"
                :recit-requis="concours.recit_requis"
                @depose="apresDepot"
              />
              <p v-else-if="!mesActives.length" class="text-[14px]/[1.5] text-af-corps">{{ estVideo ? 'Vous ne pouvez plus déposer de vidéo dans ce concours.' : t('jeu.concours_page.plus_de_depot') }}</p>
            </template>
            <div v-else class="flex flex-col items-start gap-3 rounded-lg border border-af-bordure bg-af-surface p-5">
              <p class="text-[15px]/[1.5] text-af-encre">{{ estVideo ? 'Connectez-vous pour déposer votre vidéo.' : t('jeu.concours_page.connexion_depot') }}</p>
              <AfricansBouton icone="fa-solid fa-right-to-bracket" @click="versConnexion">{{ t('commun.actions.se_connecter') }}</AfricansBouton>
            </div>
          </div>

        </section>

        <!-- Vote à l'aveugle -->
        <section v-else-if="phase === 'vote'" id="voter" class="flex scroll-mt-24 flex-col gap-4">
          <JeuConfrontation v-if="moi" :concours-id="concours.id" />
          <div v-else class="flex flex-col items-start gap-3 rounded-lg border border-af-bordure bg-af-surface p-5">
            <p class="text-[15px]/[1.5] text-af-encre">{{ estVideo ? 'Le vote est ouvert : connectez-vous pour départager les vidéos.' : t('jeu.concours_page.connexion_vote') }}</p>
            <AfricansBouton icone="fa-solid fa-right-to-bracket" @click="versConnexion">{{ t('jeu.concours_page.se_connecter_voter') }}</AfricansBouton>
          </div>
        </section>

        <!-- Tournoi (feature 017) : le tableau, pendant les tours puis après -->
        <section v-if="concours.mode === 'tournoi' && ['tableau', 'deliberation', 'resultats'].includes(phase)" class="flex flex-col gap-3">
          <h2 class="text-[18px]/[1.4] font-bold text-af-encre">Le tableau</h2>
          <p class="text-[13px]/[1.4] text-af-atone">
            La {{ media }} qui a le plus de voix passe au tour suivant ; à égalité, la meilleure tête de série.
            Les auteurs restent anonymes jusqu'aux résultats.
          </p>
          <JeuTableauTournoi :concours-id="concours.id" />
        </section>

        <!-- Résultats : le podium, puis toute la galerie classée -->
        <JeuPodiumConcours v-if="phase === 'resultats'" :elements="photosClassees" />

        <section class="flex flex-col gap-3">
          <h2 class="text-[18px]/[1.4] font-bold text-af-encre">
            {{ phase === 'resultats' ? t('jeu.concours_page.classement') : estVideo ? 'Les vidéos' : t('jeu.concours_page.les_photos') }}
          </h2>
          <p v-if="phase === 'appel' || phase === 'vote'" class="text-[13px]/[1.4] text-af-atone">
            {{ t('jeu.concours_page.anonymes') }}
          </p>
          <JeuGalerieConcours :elements="photos" :concours-id="phase === 'appel' || phase === 'vote' ? concours.id : undefined" />
        </section>
      </template>
    </div>
  </NuxtLayout>
</template>
