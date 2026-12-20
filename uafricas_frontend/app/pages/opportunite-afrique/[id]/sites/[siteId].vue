<template>
  <NuxtLayout name="africans">
    <template #fil-ariane>
      <AfricansFilAriane :segments="filAriane" />
    </template>

    <!-- Enfant DIRECT du gabarit : imbriqué dans la branche `v-else`,
         ce ne serait plus un slot. Il ne rend rien tant que l'élément
         n'est pas chargé. -->
    <template #bandeau>
      <OpportuniteAfriqueDetailHero
        v-if="site"
        :titre="site.nom"
        :sous-titre="localisation"
        :image="galerie.length ? resoudreUrlImage(galerie[0]!) : null"
        :credit="site.credit_photo"
        :source-credit="site.source_photo_url"
      >
        <template #badges>
          <span v-if="libelleSousType" class="inline-flex items-center gap-1.5 rounded-full bg-af-chocolat px-3 py-1 text-sm font-bold text-white">
            <font-awesome-icon :icon="['fas', 'location-dot']" class="w-3.5 h-3.5" />
            {{ libelleSousType }}
          </span>
          <span
            v-if="site.verifie"
            class="inline-flex items-center gap-1.5 rounded-full bg-af-vert px-3 py-1 text-sm font-bold text-white"
          >
            <font-awesome-icon :icon="['fas', 'circle-check']" class="w-3.5 h-3.5" />
            {{ t('commun.etats.verifie') }}
          </span>
          <span
            v-if="site.nombre_avis > 0 && site.note_moyenne !== null"
            class="inline-flex items-center gap-1.5 rounded-full bg-white/90 px-3 py-1 text-sm font-semibold text-af-encre"
          >
            <font-awesome-icon :icon="['fas', 'star']" class="w-3.5 h-3.5 text-af-chocolat" />
            {{ site.note_moyenne.toFixed(1) }}
            <span class="font-normal text-af-atone">({{ site.nombre_avis }})</span>
          </span>
        </template>
        <template #sous-titre-icon>
          <font-awesome-icon :icon="['fas', 'location-dot']" class="w-4 h-4 text-af-chocolat" />
        </template>
      </OpportuniteAfriqueDetailHero>
    </template>

    <!-- Panneaux secondaires dans le rail du gabarit : contacts, partage
         et navigation ne disputent plus leur largeur au texte. -->
    <template #rail>
      <template v-if="site">
        <!-- Visite guidée du site (feature 023, FR-023) -->
        <NuxtLink
          v-if="slugVisite"
          :to="`/activites/visites/${slugVisite}`"
          class="group flex items-center gap-4 rounded-lg border-2 border-af-chocolat/30 p-5 transition hover:border-af-chocolat bg-af-chocolat/10"
        >
          <span class="grid size-12 shrink-0 place-items-center rounded-full bg-af-chocolat text-[20px] text-white motion-safe:transition motion-safe:">
            <font-awesome-icon icon="fa-solid fa-compass" />
          </span>
          <span>
            <span class="block text-[16px]/[1.3] font-bold text-af-encre">Visiter ce site avec le griot</span>
            <span class="mt-0.5 block text-[13px]/[1.45] text-af-corps">Visite guidée arrêt par arrêt, dans Activités.</span>
          </span>
        </NuxtLink>
        <!-- Informations pratiques -->
        <section
          v-if="localisation || site.gestionnaire || aGps || site.site_web_url"
          class="rounded-lg border border-af-bordure bg-af-surface p-6"
        >
          <h2 class="mb-4 text-xs font-semibold uppercase tracking-wide text-af-atone">{{ t('opportunite.site.infos_pratiques') }}</h2>
          <div class="space-y-3 text-sm">
            <div v-if="localisation" class="flex items-start gap-3">
              <span class="flex h-9 w-9 shrink-0 items-center justify-center rounded-lg bg-af-chocolat/10 text-af-chocolat">
                <font-awesome-icon :icon="['fas', 'location-dot']" class="w-4 h-4" />
              </span>
              <div>
                <p class="text-xs text-af-atone">{{ t('opportunite.site.localisation') }}</p>
                <p class="font-medium text-af-encre">{{ localisation }}</p>
              </div>
            </div>
            <div v-if="site.gestionnaire" class="flex items-start gap-3">
              <span class="flex h-9 w-9 shrink-0 items-center justify-center rounded-lg bg-af-chocolat/10 text-af-chocolat">
                <font-awesome-icon :icon="['fas', 'user']" class="w-4 h-4" />
              </span>
              <div>
                <p class="text-xs text-af-atone">{{ t('opportunite.site.gestionnaire') }}</p>
                <p class="font-medium text-af-encre">{{ site.gestionnaire }}</p>
              </div>
            </div>
            <div v-if="aGps" class="flex items-start gap-3">
              <span class="flex h-9 w-9 shrink-0 items-center justify-center rounded-lg bg-af-chocolat/10 text-af-chocolat">
                <font-awesome-icon :icon="['fas', 'map-pin']" class="w-4 h-4" />
              </span>
              <div>
                <p class="text-xs text-af-atone">{{ t('opportunite.site.gps') }}</p>
                <p class="font-medium text-af-encre">{{ site.latitude!.toFixed(4) }}, {{ site.longitude!.toFixed(4) }}</p>
              </div>
            </div>
          </div>

          <a
            v-if="site.site_web_url"
            :href="site.site_web_url"
            target="_blank"
            rel="noopener noreferrer"
            class="mt-4 inline-flex w-full items-center justify-center gap-2 rounded-lg bg-af-chocolat px-4 py-2.5 text-sm font-medium text-white transition hover:bg-af-chocolat/90"
          >
            <font-awesome-icon :icon="['fas', 'arrow-up-right-from-square']" class="w-3.5 h-3.5" />
            {{ t('opportunite.detail.visiter_site') }}
          </a>
        </section>

        <!-- Contacts -->
        <section v-if="aContact" class="rounded-lg border border-af-bordure bg-af-surface p-6">
          <h2 class="mb-4 text-xs font-semibold uppercase tracking-wide text-af-atone">{{ t('opportunite.detail.contacts') }}</h2>
          <div class="space-y-3 text-sm">
            <a v-if="site.contact_telephone" :href="`tel:${site.contact_telephone}`" class="flex items-center gap-3 text-af-corps hover:text-af-vert">
              <span class="flex h-9 w-9 shrink-0 items-center justify-center rounded-lg bg-af-vert/10 text-af-vert">
                <font-awesome-icon :icon="['fas', 'phone']" class="w-4 h-4" />
              </span>
              {{ site.contact_telephone }}
            </a>
            <a v-if="site.contact_courriel" :href="`mailto:${site.contact_courriel}`" class="flex items-center gap-3 break-all text-af-corps hover:text-af-vert">
              <span class="flex h-9 w-9 shrink-0 items-center justify-center rounded-lg bg-af-vert/10 text-af-vert">
                <font-awesome-icon :icon="['fas', 'envelope']" class="w-4 h-4" />
              </span>
              {{ site.contact_courriel }}
            </a>
            <div v-if="site.contact_adresse" class="flex items-center gap-3 text-af-corps">
              <span class="flex h-9 w-9 shrink-0 items-center justify-center rounded-lg bg-af-vert/10 text-af-vert">
                <font-awesome-icon :icon="['fas', 'location-dot']" class="w-4 h-4" />
              </span>
              {{ site.contact_adresse }}
            </div>
          </div>
        </section>

        <!-- Constitution légale -->
        <section v-if="aConstitution" class="rounded-lg border border-af-bordure bg-af-surface p-6 text-sm text-af-corps">
          <h2 class="mb-3 text-xs font-semibold uppercase tracking-wide text-af-atone">{{ t('opportunite.site.constitution') }}</h2>
          <p v-if="site.constitution_statut_juridique">{{ t('opportunite.site.statut', { statut: site.constitution_statut_juridique }) }}</p>
          <p v-if="site.constitution_numero">{{ t('opportunite.site.numero', { numero: site.constitution_numero }) }}</p>
          <a
            v-if="site.constitution_document_url"
            :href="resoudreUrlImage(site.constitution_document_url)"
            target="_blank"
            rel="noopener noreferrer"
            class="mt-2 inline-flex items-center gap-1.5 text-xs font-medium text-af-chocolat hover:underline"
          >
            <font-awesome-icon :icon="['fas', 'file-lines']" class="w-3.5 h-3.5" />
            {{ t('opportunite.site.voir_document') }}
          </a>
        </section>

        <!-- Réactions & partage -->
        <section class="rounded-lg border border-af-bordure bg-af-surface p-6">
          <h2 class="mb-4 text-xs font-semibold uppercase tracking-wide text-af-atone">{{ t('opportunite.site.vous_plait') }}</h2>
          <OpportuniteAfriqueReactionsBar
            type-objet="site_touristique"
            :objet-id="site.id"
            :nombre-likes="site.nombre_likes"
            :nombre-dislikes="site.nombre_dislikes"
            :ma-reaction="site.ma_reaction"
            :est-authentifie="userStore.isAuthenticated"
            @require-login="redirigerVersConnexion()"
          />
          <button
            type="button"
            class="mt-3 flex w-full items-center justify-center gap-2 rounded-lg bg-af-chocolat px-4 py-2.5 text-sm font-medium text-white transition hover:bg-af-chocolat/90 cursor-pointer"
            @click="showPartage = true"
          >
            <font-awesome-icon :icon="['fas', 'share-nodes']" class="w-4 h-4" />
            {{ t('commun.actions.partager') }}
          </button>
        </section>

        <!-- Actions -->
        <section class="rounded-lg border border-af-bordure bg-af-surface p-6">
          <NuxtLink
            :to="`/opportunite-afrique/${ficheId}`"
            class="flex w-full items-center justify-center gap-2 rounded-lg border border-af-bordure px-4 py-2.5 text-sm font-medium text-af-corps transition hover:bg-af-fond"
          >
            <font-awesome-icon :icon="['fas', 'arrow-left']" class="w-3.5 h-3.5" />
            {{ t('opportunite.detail.retour_territoire') }}
          </NuxtLink>
          <div class="mt-3 flex justify-center">
            <OpportuniteAfriqueContributionSignalerBouton
              type-objet="site_touristique"
              :objet-id="site.id"
              :libelle="site.nom"
              :a-signale="site.a_signale"
              :est-authentifie="userStore.isAuthenticated"
              @require-login="redirigerVersConnexion()"
              @suspendu="site.suspendu = true"
            />
          </div>
        </section>
      </template>
    </template>

    <div v-if="chargement" class="flex items-center justify-center py-24">
      <div class="animate-spin rounded-full h-12 w-12 border-b-2 border-af-chocolat"></div>
    </div>

    <div v-else-if="!site" class="flex flex-col items-center justify-center py-24 px-4 text-center">
      <font-awesome-icon :icon="['fas', 'location-dot']" class="w-14 h-14 text-af-atone-2 mb-4" />
      <h1 class="text-2xl font-bold text-af-corps mb-2">{{ t('opportunite.site.introuvable') }}</h1>
      <p class="text-af-atone mb-4">{{ t('opportunite.site.introuvable_texte') }}</p>
      <NuxtLink :to="`/opportunite-afrique/${ficheId}`" class="text-af-chocolat hover:underline">
        &#8592; {{ t('opportunite.detail.retour_territoire') }}
      </NuxtLink>
    </div>

    <template v-else>

      <div class="flex flex-col gap-6">
        <!-- Bandeau de suspension -->
        <div
          v-if="site.suspendu"
          class="flex items-start gap-2 rounded-lg border border-af-chocolat/20 bg-af-chocolat/5 px-4 py-3 text-sm text-af-chocolat"
        >
          <font-awesome-icon :icon="['fas', 'triangle-exclamation']" class="w-4 h-4 mt-0.5 shrink-0" />
          <span>{{ t('opportunite.signalement.suspendue_moderation') }}</span>
        </div>

        <!-- Galerie -->
        <section v-if="imageCourante" class="overflow-hidden rounded-lg border border-af-bordure bg-af-surface">
          <div class="relative aspect-video bg-af-fond">
            <img :src="resoudreUrlImage(imageCourante)" :alt="site.nom" class="h-full w-full object-contain" />
            <button
              v-if="galerie.length > 1"
              type="button"
              class="absolute left-2 top-1/2 -translate-y-1/2 rounded-full bg-black/45 p-2 text-white hover:bg-black/65"
              :aria-label="t('opportunite.detail.image_precedente')"
              @click="naviguer(-1)"
            >
              <font-awesome-icon :icon="['fas', 'chevron-left']" class="w-4 h-4" />
            </button>
            <button
              v-if="galerie.length > 1"
              type="button"
              class="absolute right-2 top-1/2 -translate-y-1/2 rounded-full bg-black/45 p-2 text-white hover:bg-black/65"
              :aria-label="t('opportunite.detail.image_suivante')"
              @click="naviguer(1)"
            >
              <font-awesome-icon :icon="['fas', 'chevron-right']" class="w-4 h-4" />
            </button>
            <span
              v-if="galerie.length > 1"
              class="absolute bottom-2 right-2 rounded bg-black/55 px-2 py-0.5 text-xs font-medium text-white"
            >
              {{ indexCourant + 1 }} / {{ galerie.length }}
            </span>
          </div>

          <!-- Miniatures -->
          <div v-if="galerie.length > 1" class="flex flex-wrap gap-1.5 p-3">
            <button
              v-for="(url, i) in galerie"
              :key="url"
              type="button"
              class="h-14 w-20 overflow-hidden rounded border transition-opacity"
              :class="i === indexCourant ? 'border-af-chocolat opacity-100' : 'border-af-bordure opacity-70 hover:opacity-100'"
              @click="indexCourant = i"
            >
              <img :src="resoudreUrlImage(url)" :alt="`${site.nom} ${i + 1}`" class="h-full w-full object-cover" />
            </button>
          </div>
        </section>

        <!-- Description -->
        <section v-if="site.info_pertinente || site.description" class="rounded-lg border border-af-bordure bg-af-surface p-6 sm:p-8">
          <h2 class="mb-4 flex items-center gap-2 font-oswald text-xl font-bold text-af-encre">
            <span class="flex h-8 w-8 items-center justify-center rounded-lg bg-af-chocolat/10 text-af-chocolat">
              <font-awesome-icon :icon="['fas', 'circle-info']" class="w-4 h-4" />
            </span>
            {{ t('opportunite.site.a_propos') }}
          </h2>
          <div class="space-y-3 leading-relaxed text-af-corps">
            <p v-if="site.info_pertinente">{{ site.info_pertinente }}</p>
            <p v-if="site.description" class="text-af-corps">{{ site.description }}</p>
          </div>
        </section>

        <!-- Avis -->
        <section class="rounded-lg border border-af-bordure bg-af-surface p-6 sm:p-8">
          <OpportuniteAfriqueSiteAvisListe :site-id="site.id" :est-authentifie="userStore.isAuthenticated" />
        </section>
      </div>

      <!-- Modal partage (réseaux sociaux + mur communautaire) -->
      <OpportuniteAfriquePartagerElementModal
        :is-open="showPartage"
        :titre="site.nom"
        :type-label="t('opportunite.site.type_label')"
        type-objet="site_touristique"
        :objet-id="site.id"
        :est-connecte="userStore.isAuthenticated"
        @close="showPartage = false"
      />
    </template>
  </NuxtLayout>
</template>

<script setup lang="ts">

definePageMeta({ layout: false })
import { useOpportuniteAfrique, cleSousType, type SiteTouristiqueAPI } from '~/composables/useOpportuniteAfrique'
import { useUserStore } from '~/stores/user'

const { t } = useI18n()
const route = useRoute()
const userStore = useUserStore()
const { redirigerVersConnexion } = useAuth()
const { obtenirSiteTouristique, resoudreUrlImage } = useOpportuniteAfrique()

const showPartage = ref(false)

const ficheId = route.params.id as string
const siteId = route.params.siteId as string

const { data: siteCharge, pending: chargement } = await useAsyncData(
  `site-${ficheId}-${siteId}`,
  () => obtenirSiteTouristique(ficheId, siteId),
)
const site = ref<SiteTouristiqueAPI | null>(siteCharge.value)

const galerie = computed<string[]>(() => {
  if (!site.value) return []
  if (site.value.images && site.value.images.length) return site.value.images
  return site.value.image_url ? [site.value.image_url] : []
})
const indexCourant = ref(0)
const imageCourante = computed(() => galerie.value[indexCourant.value] ?? null)
const naviguer = (delta: number) => {
  const n = galerie.value.length
  if (n > 0) indexCourant.value = (indexCourant.value + delta + n) % n
}

const libelleSousType = computed(() =>
  site.value?.sous_type ? t(cleSousType(site.value.sous_type)) : null,
)
const aContact = computed(() =>
  !!(site.value?.contact_telephone || site.value?.contact_courriel || site.value?.contact_adresse),
)
const aConstitution = computed(() =>
  !!(site.value?.constitution_statut_juridique || site.value?.constitution_numero || site.value?.constitution_document_url),
)
const aGps = computed(() => site.value?.latitude !== null && site.value?.longitude !== null && site.value != null)
const localisation = computed(() =>
  site.value ? [site.value.ville, site.value.village].filter(Boolean).join(', ') || null : null,
)

// Visite guidée rattachée au site, s'il y en a une publiée (feature 023).
const { visiteDuSite } = useVisites()
const slugVisite = ref<string | null>(null)
onMounted(() => {
  visiteDuSite(siteId).then((s) => { slugVisite.value = s ?? null }).catch(() => { slugVisite.value = null })
})

const onCle = (e: KeyboardEvent) => {
  if (e.key === 'ArrowRight') naviguer(1)
  else if (e.key === 'ArrowLeft') naviguer(-1)
}
onMounted(() => window.addEventListener('keydown', onCle))
onBeforeUnmount(() => window.removeEventListener('keydown', onCle))

const filAriane = computed(() => [
  { libelle: 'Opafrica', vers: '/actions' },
  { libelle: 'Afripulse', vers: '/opportunite-afrique' },
  { libelle: t('commun.general.territoire'), vers: `/opportunite-afrique/${ficheId}` },
  { libelle: site.value?.nom || t('opportunite.site.site') },
])

// ── SEO / Open Graph (aperçu lors du partage sur les réseaux sociaux) ──
const requete = useRequestURL()
const urlCanonique = `${requete.protocol}//${requete.host}/opportunite-afrique/${ficheId}/sites/${siteId}`
const imageOg = computed(() => (galerie.value.length ? resoudreUrlImage(galerie.value[0]!) : ''))
const descriptionOg = computed(() =>
  (site.value?.info_pertinente || site.value?.description || t('opportunite.site.og_description', { nom: site.value?.nom ?? '' })).slice(0, 200),
)

useHead(() => {
  if (!site.value) return {}
  const titre = t('opportunite.site.titre_page', { nom: site.value.nom })
  return {
    title: titre,
    meta: [
      { name: 'description', content: descriptionOg.value },
      { property: 'og:type', content: 'article' },
      { property: 'og:title', content: titre },
      { property: 'og:description', content: descriptionOg.value },
      { property: 'og:url', content: urlCanonique },
      { property: 'og:site_name', content: 'AfricanS' },
      ...(imageOg.value ? [{ property: 'og:image', content: imageOg.value }] : []),
      { name: 'twitter:card', content: imageOg.value ? 'summary_large_image' : 'summary' },
      { name: 'twitter:title', content: titre },
      { name: 'twitter:description', content: descriptionOg.value },
      ...(imageOg.value ? [{ name: 'twitter:image', content: imageOg.value }] : []),
    ],
    link: [{ rel: 'canonical', href: urlCanonique }],
  }
})
</script>
