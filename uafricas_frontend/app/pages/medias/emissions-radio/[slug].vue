<script setup lang="ts">

definePageMeta({ layout: false })
/**
 * Page d'un **programme** de radio (feature 009, US1 §3 et US5).
 *
 * Elle existe pour deux raisons : donner une adresse propre à une série, un
 * aperçu social sur un épisode ne dit rien du programme, et porter la vie
 * communautaire du programme lui-même. Ses compteurs sont ceux du **programme
 * seul**, jamais la somme de ceux de ses épisodes (FR-048) : additionner les
 * deux ferait passer 40 commentaires d'épisodes pour un débat sur la série.
 *
 * `useAsyncData` au niveau racine ⇒ rendu côté serveur, donc lisible par les
 * robots des réseaux sociaux.
 *
 * Tailwind v4 pur : page publique, aucune classe daisyUI (principe VI).
 */

const route = useRoute()
const slug = route.params.slug as string

const { obtenirEmission } = useMediaEmissions()
const { redirigerVersConnexion } = useAuth()
const { t } = useI18n()
const libelle = useLibelleMedia()

const { data: emission, pending: chargement } = await useAsyncData(
  `emission-radio-${slug}`,
  () => obtenirEmission('station_radio', slug),
)

const showPartage = ref(false)
const nombreCommentaires = ref(0)

const lienChaine = computed(() =>
  emission.value?.support?.slug ? `/medias/stations/${emission.value.support.slug}` : null,
)

const filAriane = computed(() => [
  { libelle: t('media.nav.medias'), vers: '/medias' },
  { libelle: t('media.nav.radio'), vers: '/medias/radios' },
  { libelle: emission.value?.titre || t('media.bandeau_diffusion.programme') },
])

// ── SEO / Open Graph ──────────────────────────────────────────────
const requete = useRequestURL()
const urlCanonique = `${requete.protocol}//${requete.host}/medias/emissions-radio/${slug}`
const imageOg = computed(() => emission.value?.image_couverture_url || '')
const descriptionOg = computed(() =>
  (emission.value?.description || t('media.page_emission.description_defaut', { titre: emission.value?.titre ?? '' })).slice(0, 200),
)

useHead(() => {
  if (!emission.value) return {}
  const titre = t('media.page_emission.meta_titre', { titre: emission.value.titre, famille: t('media.nav.radio') })
  return {
    title: titre,
    meta: [
      { name: 'description', content: descriptionOg.value },
      { property: 'og:type', content: 'music.radio_station' },
      { property: 'og:title', content: titre },
      { property: 'og:description', content: descriptionOg.value },
      { property: 'og:url', content: urlCanonique },
      { property: 'og:site_name', content: 'UAfricas' },
      ...(imageOg.value ? [{ property: 'og:image', content: imageOg.value }] : []),
      { name: 'twitter:card', content: imageOg.value ? 'summary_large_image' : 'summary' },
      { name: 'twitter:title', content: titre },
      { name: 'twitter:description', content: descriptionOg.value },
    ],
    link: [{ rel: 'canonical', href: urlCanonique }],
  }
})
</script>

<template>
  <NuxtLayout name="africans">
    <template #fil-ariane>
      <AfricansFilAriane :segments="filAriane" />
    </template>

    <div v-if="chargement" class="flex items-center justify-center py-24">
      <div class="animate-spin rounded-full h-12 w-12 text-3xl text-af-chocolat" />
    </div>

    <!-- Un programme retiré est indiscernable d'un programme inexistant. -->
    <div
      v-else-if="!emission"
      class="flex flex-col items-center justify-center py-24 px-4 text-center"
    >
      <font-awesome-icon :icon="['fas', 'microphone']" class="w-14 h-14 text-af-atone-2 mb-4" />
      <h1 class="text-2xl font-bold text-af-encre mb-2">{{ t('media.page_emission.introuvable') }}</h1>
      <p class="text-af-corps mb-4">
        {{ t('media.page_emission.introuvable_texte') }}
      </p>
      <NuxtLink to="/medias/radios" class="font-bold text-af-chocolat hover:underline">
        &#8592; {{ t('media.page_station.retour') }}
      </NuxtLink>
    </div>

    <div v-else class="flex flex-col gap-6">
      <!-- Fil d'Ariane. `CommonFilAriane` était monté ici alors que ce composant
           N'EXISTE PAS : le fil était donc mort sur cette page. Remplacé par le
           <nav> écrit à la main qu'emploient les autres pages médias (D8). -->

      <!-- Identité du programme -->
      <header class="flex flex-col sm:flex-row gap-6 mb-10">
        <div class="w-full sm:w-72 shrink-0 aspect-video rounded-xl overflow-hidden bg-af-fond">
          <img
            v-if="emission.image_couverture_url"
            :src="emission.image_couverture_url"
            :alt="emission.titre"
            class="w-full h-full object-cover"
          >
          <span v-else class="w-full h-full flex items-center justify-center">
            <font-awesome-icon :icon="['fas', 'layer-group']" class="text-4xl text-af-atone-2" />
          </span>
        </div>

        <div class="min-w-0 flex flex-col justify-center">
          <h1 class="font-oswald text-3xl sm:text-4xl font-bold text-af-encre mb-2">
            {{ emission.titre }}
          </h1>
          <p class="text-af-corps text-sm flex flex-wrap items-center gap-x-3 gap-y-1 mb-4">
            <NuxtLink v-if="lienChaine" :to="lienChaine" class="hover:text-af-chocolat">
              {{ emission.support?.nom }}
            </NuxtLink>
            <span v-else-if="emission.support">{{ emission.support.nom }}</span>
            <span>· {{ t('media.enregistrements', emission.nombre_episodes) }}</span>
            <!-- La périodicité n'est PLUS masquée quand elle vaut « ponctuelle » :
                 « Non périodique » est une information sur le rythme, pas une
                 absence d'information (FR-044, US5-3). -->
            <span>· {{ libelle('cadence', emission.cadence) }}</span>
            <span v-if="emission.theme_phare">· {{ emission.theme_phare.nom }}</span>
          </p>
          <CommonTexteRepliable
            v-if="emission.description"
            :texte="emission.description"
            :lignes="4"
            sombre
            class="text-af-corps text-sm"
          />
          <!-- La ligne héritée « Animation : … · Production : … » est RETIRÉE
               (FR-034) : conservée à côté du bloc d'équipe, elle offrirait deux
               sources concurrentes pour la même information, l'une structurée et
               l'autre non. Les deux champs restent en base et lisibles en
               back-office, sous un libellé « hérité ». -->
        </div>
      </header>

      <!-- Équipe éditoriale DU PROGRAMME (FR-032) : jamais celle de son support
           en repli, ce qui attribuerait à ce programme des personnes qui n'y
           travaillent pas. Aucun cadre s'il n'en déclare pas (FR-007). -->
      <MediaEquipeMedia
        :membres="emission.equipe ?? []"
        :seuil="8"
        sombre
        class="mb-10"
      />

      <!--
        Interactions du PROGRAMME. Le libellé le dit explicitement : sans lui, un
        visiteur croirait ces compteurs cumulés avec ceux des épisodes, alors
        qu'ils ne le sont jamais (FR-048).
      -->
      <div class="mb-4">
        <p class="text-xs uppercase tracking-wide text-af-atone mb-2">
          {{ t('media.page_emission.reactions') }}
        </p>
        <MediaReactionsBar
          type-media="emission_radio"
          :media-id="emission.id"
          :nombre-likes="emission.interactions?.nombre_likes ?? 0"
          :nombre-dislikes="emission.interactions?.nombre_dislikes ?? 0"
          :ma-reaction="emission.interactions?.ma_reaction ?? null"
          :nombre-commentaires="nombreCommentaires || (emission.interactions?.nombre_commentaires ?? 0)"
          :nombre-partages="emission.interactions?.nombre_partages ?? 0"
          @require-login="redirigerVersConnexion()"
          @partager="showPartage = true"
        />
        <div class="mt-3">
          <MediaSignalerBouton
            type-media="emission_radio"
            :media-id="emission.id"
            :titre="emission.titre"
            variante="pilule"
          />
        </div>
      </div>

      <!-- Cadeaux reçus par ce programme -->
      <div class="mb-10">
        <EngagementCadeauxRecus sombre type-objet="emission_radio" :objet-id="emission.id" />
      </div>

      <!-- Les épisodes, paginés (SC-009) : leurs compteurs sont les leurs.
           Un programme sans aucun épisode publié RESTE consultable (FR-033) et
           le dit explicitement : il renvoyait un 404 avant la feature 010. -->
      <p v-if="!emission.nombre_episodes" class="mb-12 text-sm text-af-atone">
        {{ t('media.page_emission.vide_enregistrements') }}

      </p>
      <div v-else class="mb-12">
        <MediaListeEpisodes
          type-support="station_radio"
          :emission-id="emission.id"
          :initiaux="emission.episodes_apercu ?? []"
          :total="emission.nombre_episodes"
        />
      </div>

      <MediaCommentaires
        sombre
        type-media="emission_radio"
        :media-id="emission.id"
        @require-login="redirigerVersConnexion()"
        @total="nombreCommentaires = $event"
      />

      <MediaPartagerModal
        :is-open="showPartage"
        :titre="emission.titre"
        type-media="emission_radio"
        :media-id="emission.id"
        :url-detail="`/medias/emissions-radio/${slug}`"
        @close="showPartage = false"
      />
    </div>
  </NuxtLayout>
</template>
