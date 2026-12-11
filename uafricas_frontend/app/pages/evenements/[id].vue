<template>
  <NuxtLayout name="africans">
    <template #bandeau>
      <AfricansBandeauModule
        :titre="evenement?.titre ?? t('evenements.detail.evenement')"
        :sous-titre="evenement ? [evenement.ville, nomTerritoire(evenement.pays)].filter(Boolean).join(', ') || undefined : undefined"
        :image="evenement?.couverture_url ? resoudreUrlImage(evenement.couverture_url) : null"
      >
        <template v-if="evenement" #action>
          <div class="flex items-center gap-2">
            <AfricansEtiquette v-if="evenement.thematique">{{ libelleThematique(evenement.thematique) }}</AfricansEtiquette>
            <span class="rounded-lg bg-af-vert px-4 py-2 text-[14px]/[1.4] font-bold text-white">
              {{ labelStatut }}
            </span>
          </div>
        </template>
      </AfricansBandeauModule>
    </template>

    <template #fil-ariane>
      <AfricansFilAriane
        :segments="[
          { libelle: 'Africalive', vers: '/evenements' },
          { libelle: t('evenements.forums.fil_evenements'), vers: '/evenements/liste' },
          { libelle: evenement?.titre ?? t('evenements.detail.evenement') }]"
      />
    </template>

    <div v-if="chargement && !evenement" class="flex flex-col gap-5">
      <div v-for="n in 3" :key="n" class="h-40 animate-pulse rounded-[10px] bg-af-bordure" />
    </div>

    <div v-else-if="!evenement" class="rounded-[10px] border border-af-bordure bg-white p-12 text-center">
      <font-awesome-icon icon="fa-solid fa-calendar-xmark" class="text-4xl text-af-atone-2" />
      <p class="mt-4 text-[16px]/[1.4] font-bold">{{ t('evenements.detail.introuvable') }}</p>
      <p class="mt-2 text-[14px]/[1.4] text-af-corps">{{ erreur || t('evenements.detail.introuvable_aide') }}</p>
      <AfricansBouton class="mt-6" variante="secondaire" icone="fa-solid fa-arrow-left" vers="/evenements/liste">
        {{ t('evenements.detail.retour_evenements') }}
      </AfricansBouton>
    </div>

    <div v-else class="flex flex-col gap-5">
      <!-- Le direct passe AVANT tout le reste : quand il est ouvert, c'est la
           seule chose que le visiteur cherche. -->
      <div
        v-if="etatDirect && etatDirect.statut_direct === 'en_direct'"
        class="flex flex-wrap items-center gap-4 rounded-[10px] border border-af-live/40 bg-af-live/5 p-5"
      >
        <span class="flex items-center gap-2 text-[14px]/[1.4] font-bold text-af-live">
          <span class="size-2.5 animate-pulse rounded-full bg-af-live" />
          {{ t('commun.etats.en_direct') }}
        </span>
        <span class="text-[14px]/[1.4] text-af-corps">
          {{ t('evenements.detail.participants_connectes', etatDirect.nombre_participants) }}
        </span>
        <AfricansBouton
          v-if="etatDirect.peut_rejoindre"
          class="ms-auto"
          icone="fa-solid fa-video"
          @click="rejoindreLeDirect"
        >
          {{ etatDirect.est_organisateur ? t('evenements.detail.rejoindre_mon_direct') : t('evenements.detail.rejoindre_direct') }}
        </AfricansBouton>
        <AfricansBouton
          v-else-if="!isAuthenticated"
          class="ms-auto"
          icone="fa-solid fa-right-to-bracket"
          :vers="`/login?redirect=/evenements/${evenementId}`"
        >
          {{ t('evenements.detail.connectez_rejoindre') }}
        </AfricansBouton>
        <span v-else-if="!etatDirect.est_inscrit" class="ms-auto text-[14px]/[1.4] font-bold text-af-live">
          {{ t('evenements.detail.inscrivez_rejoindre') }}
        </span>
        <span v-else class="ms-auto text-[14px]/[1.4] font-bold text-af-live">
          {{ t('evenements.detail.capacite_atteinte') }}
        </span>
      </div>

      <div
        v-else-if="etatDirect && etatDirect.statut_direct === 'en_attente' && etatDirect.peut_ouvrir"
        class="flex flex-wrap items-center gap-4 rounded-[10px] border border-af-chocolat/30 bg-af-chocolat/5 p-5"
      >
        <span class="text-[14px]/[1.4] text-af-corps">{{ t('evenements.detail.direct_pas_ouvert') }}</span>
        <AfricansBouton class="ms-auto" icone="fa-solid fa-video" @click="rejoindreLeDirect">
          {{ t('evenements.detail.ouvrir_direct') }}
        </AfricansBouton>
      </div>

      <p
        v-else-if="etatDirect && etatDirect.statut_direct === 'termine'"
        class="rounded-[10px] border border-af-bordure bg-white p-5 text-[14px]/[1.4] text-af-corps"
      >
        {{ t('evenements.detail.direct_termine') }}
      </p>

      <AfricansAccordeon :titre="t('evenements.detail.infos_pratiques')" icone="fa-solid fa-circle-info" fond="blanc" par-defaut-ouvert>
        <dl class="grid gap-5 sm:grid-cols-2">
          <div class="flex items-start gap-3">
            <font-awesome-icon icon="fa-solid fa-calendar-days" class="mt-0.5 size-5 shrink-0 text-af-chocolat" />
            <div class="min-w-0">
              <dt class="text-[12px]/[1.4] text-af-atone">{{ t('commun.general.date') }}</dt>
              <dd class="text-[14px]/[1.4] font-bold text-af-encre">
                {{ formaterDate(evenement.date_heure_debut) }}
                <template v-if="evenement.date_heure_fin">, {{ formaterDate(evenement.date_heure_fin) }}</template>
              </dd>
            </div>
          </div>

          <div class="flex items-start gap-3">
            <font-awesome-icon icon="fa-solid fa-clock" class="mt-0.5 size-5 shrink-0 text-af-chocolat" />
            <div class="min-w-0">
              <dt class="text-[12px]/[1.4] text-af-atone">{{ t('evenements.detail.horaire') }}</dt>
              <dd class="text-[14px]/[1.4] font-bold text-af-encre">
                {{ formaterHeure(evenement.date_heure_debut) }}
                <template v-if="evenement.date_heure_fin">, {{ formaterHeure(evenement.date_heure_fin) }}</template>
              </dd>
            </div>
          </div>

          <div class="flex items-start gap-3">
            <font-awesome-icon :icon="formatIcon" class="mt-0.5 size-5 shrink-0 text-af-chocolat" />
            <div class="min-w-0">
              <dt class="text-[12px]/[1.4] text-af-atone">{{ t('evenements.detail.format') }}</dt>
              <dd class="text-[14px]/[1.4] font-bold text-af-encre">{{ libelleFormat(evenement.type) }}</dd>
            </div>
          </div>

          <div v-if="evenement.ville || evenement.pays" class="flex items-start gap-3">
            <font-awesome-icon icon="fa-solid fa-location-dot" class="mt-0.5 size-5 shrink-0 text-af-chocolat" />
            <div class="min-w-0">
              <dt class="text-[12px]/[1.4] text-af-atone">{{ t('commun.general.lieu') }}</dt>
              <dd class="text-[14px]/[1.4] font-bold text-af-encre">
                {{ [evenement.ville, nomTerritoire(evenement.pays)].filter(Boolean).join(', ') }}
              </dd>
            </div>
          </div>

          <div v-if="evenement.adresse" class="flex items-start gap-3 sm:col-span-2">
            <font-awesome-icon icon="fa-solid fa-map-pin" class="mt-0.5 size-5 shrink-0 text-af-chocolat" />
            <div class="min-w-0">
              <dt class="text-[12px]/[1.4] text-af-atone">{{ t('evenements.detail.adresse') }}</dt>
              <dd class="text-[14px]/[1.4] text-af-encre">{{ evenement.adresse }}</dd>
            </div>
          </div>

          <div v-if="evenement.lien_en_ligne" class="flex items-start gap-3 sm:col-span-2">
            <font-awesome-icon icon="fa-solid fa-link" class="mt-0.5 size-5 shrink-0 text-af-chocolat" />
            <div class="min-w-0">
              <dt class="text-[12px]/[1.4] text-af-atone">{{ t('evenements.detail.lien_participation') }}</dt>
              <dd>
                <a
                  :href="evenement.lien_en_ligne"
                  target="_blank"
                  rel="noopener noreferrer"
                  class="text-[14px]/[1.4] font-bold text-af-chocolat transition hover:opacity-70"
                >
                  {{ evenement.lien_en_ligne }}
                </a>
              </dd>
            </div>
          </div>
        </dl>
      </AfricansAccordeon>

      <AfricansAccordeon v-if="evenement.description" :titre="t('commun.general.description')" icone="fa-solid fa-align-left" par-defaut-ouvert>
        <!-- eslint-disable-next-line vue/no-v-html -->
        <div class="text-[14px]/[1.6] text-af-corps" v-html="sanitiserHtml(evenement.description)" />
      </AfricansAccordeon>

      <AfricansAccordeon v-if="estTermine && enregistrementUrl" :titre="t('evenements.detail.rediffusion')" icone="fa-solid fa-play" par-defaut-ouvert>
        <div v-if="enregistrementEmbed" class="aspect-video w-full overflow-hidden rounded-[10px]">
          <iframe
            :src="enregistrementEmbed"
            class="size-full"
            :title="t('evenements.detail.rediffusion_iframe')"
            allow="accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture"
            allowfullscreen
          />
        </div>
        <!-- Repli : l'URL n'est pas une vidéo YouTube reconnue. -->
        <a
          v-else
          :href="enregistrementUrl"
          target="_blank"
          rel="noopener noreferrer"
          class="inline-flex items-center gap-2 text-[14px]/[1.4] font-bold text-af-chocolat transition hover:opacity-70"
        >
          <font-awesome-icon icon="fa-solid fa-arrow-up-right-from-square" />
          {{ t('evenements.detail.voir_rediffusion') }}
        </a>
      </AfricansAccordeon>

      <AfricansBouton variante="secondaire" icone="fa-solid fa-arrow-left" vers="/evenements/liste" class="self-start">
        {{ t('evenements.detail.retour_evenements') }}
      </AfricansBouton>
    </div>

    <template #rail>
      <template v-if="evenement">
        <AfricansPanneau :titre="t('evenements.detail.inscription')" icone="fa-solid fa-user-plus">
          <div class="flex flex-col gap-3">
            <p class="text-[14px]/[1.4] text-af-corps">
              <span class="text-[20px]/[1.4] font-bold text-af-chocolat">{{ formaterNombre(evenement.nombre_inscrits) }}</span>
              {{ t('evenements.mes.inscrits_suffixe', evenement.nombre_inscrits) }}
              <template v-if="evenement.nombre_places">
                {{ t('evenements.detail.sur_places', evenement.nombre_places) }}
              </template>
            </p>

            <template v-if="isAuthenticated">
              <p v-if="isInscrit" class="flex items-center gap-2 text-[14px]/[1.4] font-bold text-af-vert">
                <font-awesome-icon icon="fa-solid fa-circle-check" />
                {{ t('evenements.detail.inscription_confirmee') }}
              </p>
              <AfricansBouton v-else pleine-largeur icone="fa-solid fa-user-plus" @click="handleInscription">
                {{ t('evenements.detail.s_inscrire') }}
              </AfricansBouton>
            </template>

            <template v-else>
              <p class="text-[14px]/[1.4] text-af-corps">{{ t('evenements.detail.connectez_inscrire') }}</p>
              <AfricansBouton pleine-largeur icone="fa-solid fa-right-to-bracket" :vers="`/login?redirect=/evenements/${evenementId}`">
                {{ t('commun.actions.se_connecter') }}
              </AfricansBouton>
            </template>
          </div>
        </AfricansPanneau>

        <AfricansPanneau v-if="evenement.user" :titre="t('evenements.direct.roles.organisateur')" icone="fa-solid fa-user-tie">
          <div class="flex flex-col gap-4">
            <div class="flex items-center gap-3">
              <img
                v-if="urlMedia(evenement.user.photo_url)"
                :src="urlMedia(evenement.user.photo_url)!"
                :alt="`${evenement.user.prenom} ${evenement.user.nom}`"
                class="size-12 shrink-0 rounded-full object-cover"
              />
              <span v-else class="grid size-12 shrink-0 place-items-center rounded-full bg-af-chocolat/15 text-[17px]/[1.4] font-bold text-af-chocolat">
                {{ evenement.user.prenom?.charAt(0) }}{{ evenement.user.nom?.charAt(0) }}
              </span>
              <div class="min-w-0">
                <p class="text-[14px]/[1.4] font-bold text-af-encre">
                  {{ evenement.user.prenom }} {{ evenement.user.nom }}
                </p>
                <p
                  v-if="evenement.type_organisateur === 'organisation' && evenement.contact_nom"
                  class="mt-1 flex items-center gap-1.5 text-[12px]/[1.4] font-bold text-af-chocolat"
                >
                  <font-awesome-icon icon="fa-solid fa-building" class="shrink-0" />
                  <span class="min-w-0 truncate">{{ t('evenements.detail.au_nom_de', { nom: evenement.contact_nom }) }}</span>
                </p>
                <p v-else class="mt-1 flex items-center gap-1.5 text-[12px]/[1.4] text-af-atone">
                  <font-awesome-icon icon="fa-solid fa-user" class="shrink-0" />
                  {{ t('evenements.detail.nom_propre') }}
                </p>
              </div>
            </div>

            <ul v-if="aContact" class="flex flex-col gap-2 border-t border-af-bordure pt-4">
              <li v-if="evenement.contact_email" class="flex items-center gap-3 text-[14px]/[1.4]">
                <font-awesome-icon icon="fa-solid fa-envelope" class="w-4 shrink-0 text-af-atone" />
                <a :href="`mailto:${evenement.contact_email}`" class="min-w-0 truncate text-af-corps transition hover:text-af-chocolat">
                  {{ evenement.contact_email }}
                </a>
              </li>
              <li v-if="evenement.contact_telephone" class="flex items-center gap-3 text-[14px]/[1.4]">
                <font-awesome-icon icon="fa-solid fa-phone" class="w-4 shrink-0 text-af-atone" />
                <a :href="`tel:${evenement.contact_telephone}`" class="text-af-corps transition hover:text-af-chocolat">
                  {{ evenement.contact_telephone }}
                </a>
              </li>
              <li v-if="evenement.contact_site_web" class="flex items-center gap-3 text-[14px]/[1.4]">
                <font-awesome-icon icon="fa-solid fa-globe" class="w-4 shrink-0 text-af-atone" />
                <a
                  :href="evenement.contact_site_web"
                  target="_blank"
                  rel="noopener noreferrer"
                  class="min-w-0 truncate text-af-corps transition hover:text-af-chocolat"
                >
                  {{ evenement.contact_site_web }}
                </a>
              </li>
            </ul>
          </div>
        </AfricansPanneau>

        <AfricansPanneau :titre="t('commun.actions.partager')" icone="fa-solid fa-share-nodes">
          <EvenementsEvenementPartage
            :path="`/evenements/${evenementId}`"
            :evenement-id="evenementId"
            :titre="evenement.titre"
          />
        </AfricansPanneau>
      </template>
    </template>
  </NuxtLayout>
</template>

<script setup lang="ts">

definePageMeta({ layout: false })
import { useEvenements, useLibellesEvenement, type EvenementDetailAPI, type EtatDirect } from '~/composables/useEvenements'
import { youtubeEmbedUrl } from '~/utils/media'
import { useUserStore } from '~/stores/user'

const { t } = useI18n()
const { formaterDate, formaterHeure, formaterNombre } = useFormatLocale()
const { libelleFormat, libelleThematique } = useLibellesEvenement()
const route = useRoute()
const evenementId = route.params.id as string
const userStore = useUserStore()

const { obtenirEvenement, inscrireEvenement, obtenirEtatDirect, signalStream, chargement, erreur } = useEvenements()

// Chargement SSR : indispensable pour que les balises Open Graph soient présentes
// dans le HTML lu par les robots des réseaux sociaux (aperçu lors du partage).
const { data: evenementCharge } = await useAsyncData(
  `evenement-${evenementId}`,
  () => obtenirEvenement(evenementId),
)
const evenement = ref<EvenementDetailAPI | null>(evenementCharge.value)
const isInscrit = ref(evenementCharge.value?.est_inscrit ?? false)
const isAuthenticated = computed(() => !!userStore.accessToken)

// État du direct (feature 001-evenements-streaming), rafraîchi via SSE.
const etatDirect = ref<EtatDirect | null>(null)
const chargerEtatDirect = async (): Promise<void> => {
  etatDirect.value = await obtenirEtatDirect(evenementId)
}
const rejoindreLeDirect = (): Promise<unknown> => navigateTo(`/evenements/${evenementId}/direct`)

// Rafraîchit l'état du direct quand un évènement SSE concerne cet événement.
watch(signalStream, (s) => {
  if (s && s.evenement_id === evenementId) void chargerEtatDirect()
})

onMounted(async () => {
  // Rechargement authentifié côté client : le rendu SSR est anonyme, on récupère
  // ici l'état d'inscription réel de l'utilisateur connecté.
  const data = await obtenirEvenement(evenementId)
  if (data) {
    evenement.value = data
    isInscrit.value = data.est_inscrit
  }
  await chargerEtatDirect()
})

const breadcrumbs = computed(() => [
  { label: t('evenements.forums.fil_evenements'), to: '/evenements' },
  { label: evenement.value?.titre || t('evenements.forums.detail'), to: undefined }
])

// ── SEO / Open Graph (aperçu lors du partage sur les réseaux sociaux) ──
const config = useRuntimeConfig()
const apiBase = config.public.apiBaseUrl as string
const requete = useRequestURL()
const origineSite = `${requete.protocol}//${requete.host}`
const urlCanonique = `${origineSite}/evenements/${evenementId}`

const resoudreUrlImage = (url: string | null | undefined): string => {
  if (!url) return ''
  if (url.startsWith('http://') || url.startsWith('https://')) return url
  return `${apiBase}${url}`
}

const imageOg = computed(() => resoudreUrlImage(evenement.value?.couverture_url))
const descriptionOg = computed(() => {
  const e = evenement.value
  if (!e) return t('evenements.detail.og_defaut')
  const lieu = [e.ville, e.pays].filter(Boolean).join(', ')
  const brut = (e.description || '').replace(/<[^>]*>/g, ' ').replace(/\s+/g, ' ').trim()
  const resume = brut.length > 160 ? `${brut.slice(0, 157)}…` : brut
  return resume || (lieu
    ? t('evenements.detail.og_rejoignez_lieu', { titre: e.titre, lieu })
    : t('evenements.detail.og_rejoignez', { titre: e.titre }))
})

useHead(() => {
  const titre = evenement.value ? `${evenement.value.titre} | AfricanS` : t('evenements.detail.titre_page_defaut')
  const img = imageOg.value
  return {
    title: titre,
    meta: [
      { name: 'description', content: descriptionOg.value },
      // Open Graph
      { property: 'og:type', content: 'article' },
      { property: 'og:title', content: titre },
      { property: 'og:description', content: descriptionOg.value },
      { property: 'og:url', content: urlCanonique },
      { property: 'og:site_name', content: 'AfricanS' }, ...(img ? [{ property: 'og:image', content: img }] : []),
      // Twitter Card
      { name: 'twitter:card', content: img ? 'summary_large_image' : 'summary' },
      { name: 'twitter:title', content: titre },
      { name: 'twitter:description', content: descriptionOg.value }, ...(img ? [{ name: 'twitter:image', content: img }] : [])],
    link: [{ rel: 'canonical', href: urlCanonique }],
  }
})

// --- Computed pour les badges ---

const badgeFormatClasses = computed(() => {
  const type = evenement.value?.type || ''
  if (type.includes('ligne')) return 'bg-blue-600'
  if (type.includes('Hybride') || type.includes('hybride')) return 'bg-purple-600'
  return 'bg-custom-chocolat'
})

const formatIcon = computed(() => {
  const type = evenement.value?.type || ''
  if (type.includes('ligne')) return 'fa-solid fa-video'
  if (type.includes('Hybride') || type.includes('hybride')) return 'fa-solid fa-shuffle'
  return 'fa-solid fa-map-marker-alt'
})

const badgeStatutClasses = computed(() => {
  switch (evenement.value?.statut) {
    case 'a_venir': return 'bg-green-100 text-green-700'
    case 'en_cours': return 'bg-blue-100 text-blue-700'
    case 'termine': return 'bg-gray-200 text-gray-600'
    case 'annule': return 'bg-red-100 text-red-700'
    default: return 'bg-gray-200 text-gray-600'
  }
})

const labelStatut = computed(() => {
  switch (evenement.value?.statut) {
    case 'a_venir': return t('evenements.statuts.a_venir')
    case 'en_cours': return t('evenements.statuts.en_cours')
    case 'termine': return t('evenements.etats.termine')
    case 'annule': return t('evenements.etats.annule')
    default: return evenement.value?.statut || ''
  }
})

const aContact = computed(() => {
  const e = evenement.value
  return !!(e?.contact_email || e?.contact_telephone || e?.contact_site_web)
})

// Enregistrement vidéo : affiché une fois l'événement terminé.
const estTermine = computed(() => evenement.value?.statut === 'termine')
const enregistrementUrl = computed(() => evenement.value?.enregistrement_url || null)
const enregistrementEmbed = computed(() => youtubeEmbedUrl(enregistrementUrl.value))

const handleInscription = async () => {
  const success = await inscrireEvenement(evenementId)
  if (success) {
    isInscrit.value = true
  }
}

// Nom de territoire affiché dans la langue courante (la donnée reste le nom fr).
const nomTerritoire = useNomTerritoire()
</script>
