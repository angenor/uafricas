<template>
  <NuxtLayout name="africans">
    <template #bandeau>
      <AfricansBandeauModule
        :titre="initiative?.titre ?? t('africantives.detail.initiative')"
        :sous-titre="initiative ? [nomTerritoire(initiative.pays), initiative.ville].filter(Boolean).join(' · ') : undefined"
        :image="initiative?.image_couverture_url ?? null"
      >
        <template v-if="libelleTheme" #action>
          <span class="rounded-lg bg-af-vert px-4 py-2 text-[14px]/[1.4] font-bold text-white">
            {{ libelleTheme }}
          </span>
        </template>
      </AfricansBandeauModule>
    </template>

    <template #fil-ariane>
      <AfricansFilAriane
        :segments="[
          { libelle: 'Africanphonie', vers: '/initiatives' },
          { libelle: 'Africans International', vers: '/africantives' },
          { libelle: initiative?.titre ?? t('africantives.detail.initiative') },
        ]"
      />
    </template>

    <!-- Loading -->
    <div
      v-if="loading"
      class="flex items-center justify-center py-24"
    >
      <div class="text-center">
        <div class="animate-spin rounded-full h-12 w-12 text-3xl text-af-chocolat mx-auto mb-4"></div>
        <p class="text-af-atone">{{ t('commun.etats.chargement') }}</p>
      </div>
    </div>

    <!-- Not found -->
    <div
      v-else-if="!initiative"
      class="flex items-center justify-center py-24"
    >
      <div class="text-center">
        <font-awesome-icon
          :icon="['fas', 'circle-exclamation']"
          class="w-20 h-20 text-af-atone-2 mx-auto mb-4"
        />
        <h1 class="text-2xl font-bold text-af-encre mb-2">{{ t('africantives.detail.introuvable_titre') }}</h1>
        <p class="text-af-atone mb-6">{{ t('africantives.detail.introuvable_texte') }}</p>
        <NuxtLink
          to="/africantives"
          class="inline-flex items-center gap-2 px-6 py-3 bg-af-degrade text-white font-bold rounded-lg hover:opacity-90 transition-colors"
        >
          <font-awesome-icon :icon="['fas', 'arrow-left']" class="w-4 h-4" />
          {{ t('africantives.detail.retour_initiatives') }}
        </NuxtLink>
      </div>
    </div>

    <!-- Contenu -->
    <template v-else>
      <!-- Contenu principal -->
      <div class="flex flex-col gap-6">
        <div class="bg-af-surface rounded-lg border border-af-bordure overflow-hidden">
          <!-- Header -->
          <div class="p-6 md:p-8 border-b border-af-bordure">
            <!-- Breadcrumb -->
            <CommonBreadcrumbNav class="mb-6" :custom-breadcrumbs="breadcrumbs" />

            <!-- Info bar -->
            <div class="flex flex-wrap items-center gap-4 text-sm text-af-atone mb-4">
              <div class="flex items-center gap-1.5">
                <font-awesome-icon :icon="['fas', 'location-dot']" class="w-4 h-4 text-af-vert" />
                <span>{{ initiative.pays ? nomTerritoire(initiative.pays) : t('africantives.carte.afrique') }}</span>
                <span v-if="initiative.ville"> - {{ initiative.ville }}</span>
              </div>
              <div class="flex items-center gap-1.5">
                <font-awesome-icon :icon="['fas', 'calendar-days']" class="w-4 h-4 text-af-atone-2" />
                <span>{{ t('africantives.detail.publie_le', { date: dateFormatee }) }}</span>
              </div>
              <div v-if="libelleTheme" class="flex items-center gap-1.5">
                <font-awesome-icon :icon="['fas', 'layer-group']" class="w-4 h-4 text-af-atone-2" />
                <span>{{ libelleTheme }}</span>
              </div>
            </div>

            <!-- Titre -->
            <h1 class="text-2xl md:text-3xl font-bold text-af-encre">
              {{ initiative.titre }}
            </h1>
            <CommonBoutonPartager class="mt-3" :texte="`${initiative.titre}, une initiative à suivre sur AfricanS`" />
          </div>

          <!-- Image -->
          <div v-if="initiative.image_couverture_url" class="p-6 md:p-8 border-b border-af-bordure">
            <div class="rounded-lg overflow-hidden border border-af-bordure">
              <img
                :src="initiative.image_couverture_url"
                :alt="initiative.titre"
                class="w-full max-h-[500px] object-cover bg-af-fond"
              />
            </div>
          </div>

          <!-- Vidéos, publiées aussi sur Africalive -->
          <div v-if="videos.length" class="flex flex-col gap-6 p-6 md:p-8 border-b border-af-bordure">
            <AfricaliveLecteur v-for="v in videos" :key="v.id" :url="v.video_url!" :titre="v.titre" :poster="v.vignette_url" />
          </div>

          <!-- Description -->
          <div class="p-6 md:p-8 border-b border-af-bordure">
            <h2 class="text-lg font-semibold text-af-encre mb-4 flex items-center gap-2">
              <font-awesome-icon :icon="['fas', 'align-left']" class="w-4 h-4 text-af-chocolat" />
              {{ t('africantives.detail.description') }}
            </h2>
            <p class="text-af-corps leading-relaxed whitespace-pre-line">
              {{ initiative.description }}
            </p>
          </div>

          <!-- Auteur -->
          <div class="p-6 md:p-8 border-b border-af-bordure">
            <h2 class="text-lg font-semibold text-af-encre mb-4 flex items-center gap-2">
              <font-awesome-icon :icon="['fas', 'user']" class="w-4 h-4 text-af-chocolat" />
              {{ t('africantives.detail.porteur') }}
            </h2>

            <div class="flex items-center gap-4">
              <div
                v-if="initiative.user.photo_url"
                class="w-12 h-12 rounded-full overflow-hidden"
              >
                <img :src="initiative.user.photo_url" :alt="initiative.user.prenom" class="w-full h-full object-cover" />
              </div>
              <div
                v-else
                class="w-12 h-12 bg-af-degrade rounded-full flex items-center justify-center text-white font-bold text-lg"
              >
                {{ initiative.user.prenom.charAt(0) }}{{ initiative.user.nom.charAt(0) }}
              </div>
              <div>
                <p class="font-medium text-af-encre">
                  {{ initiative.user.prenom }} {{ initiative.user.nom }}
                </p>
              </div>
            </div>
          </div>

          <!-- Liens -->
          <div
            v-if="initiative.site_web_url || initiative.lien_reseau_social"
            class="p-6 md:p-8 border-b border-af-bordure"
          >
            <h2 class="text-lg font-semibold text-af-encre mb-4 flex items-center gap-2">
              <font-awesome-icon :icon="['fas', 'link']" class="w-4 h-4 text-af-chocolat" />
              {{ t('africantives.detail.liens') }}
            </h2>
            <div class="flex flex-wrap gap-3">
              <a
                v-if="initiative.site_web_url"
                :href="initiative.site_web_url"
                target="_blank"
                rel="noopener noreferrer"
                class="inline-flex items-center gap-2 px-4 py-2 bg-af-fond text-af-corps rounded-lg hover:bg-af-bordure transition-colors text-sm"
              >
                <font-awesome-icon :icon="['fas', 'globe']" class="w-4 h-4 text-af-vert" />
                {{ t('africantives.detail.site_web') }}
                <font-awesome-icon :icon="['fas', 'arrow-up-right-from-square']" class="w-3 h-3 text-af-atone-2" />
              </a>
              <a
                v-if="initiative.lien_reseau_social"
                :href="initiative.lien_reseau_social"
                target="_blank"
                rel="noopener noreferrer"
                class="inline-flex items-center gap-2 px-4 py-2 bg-af-fond text-af-corps rounded-lg hover:bg-af-bordure transition-colors text-sm"
              >
                <font-awesome-icon :icon="['fas', 'share-nodes']" class="w-4 h-4 text-af-vert" />
                {{ t('africantives.detail.reseau_social') }}
                <font-awesome-icon :icon="['fas', 'arrow-up-right-from-square']" class="w-3 h-3 text-af-atone-2" />
              </a>
            </div>
          </div>

          <!-- Contacts de l'initiateur -->
          <div
            v-if="aContacts"
            class="p-6 md:p-8 border-b border-af-bordure"
          >
            <h2 class="text-lg font-semibold text-af-encre mb-4 flex items-center gap-2">
              <font-awesome-icon :icon="['fas', 'address-book']" class="w-4 h-4 text-af-chocolat" />
              {{ t('africantives.detail.contacts') }}
            </h2>
            <div class="grid grid-cols-1 sm:grid-cols-2 gap-4">
              <div
                v-for="(contact, idx) in contacts"
                :key="idx"
                class="bg-af-fond rounded-lg p-4 space-y-2"
              >
                <p class="text-sm font-medium text-af-atone">{{ t('africantives.detail.contact_n', { n: idx + 1 }) }}</p>
                <a
                  v-if="contact.courriel"
                  :href="`mailto:${contact.courriel}`"
                  class="flex items-center gap-2 text-sm text-af-corps hover:text-af-chocolat transition-colors break-all"
                >
                  <font-awesome-icon :icon="['fas', 'envelope']" class="w-4 h-4 text-af-atone-2 shrink-0" />
                  {{ contact.courriel }}
                </a>
                <a
                  v-if="contact.telephone"
                  :href="`tel:${contact.telephone}`"
                  class="flex items-center gap-2 text-sm text-af-corps hover:text-af-chocolat transition-colors"
                >
                  <font-awesome-icon :icon="['fas', 'phone']" class="w-4 h-4 text-af-atone-2 shrink-0" />
                  {{ contact.telephone }}
                </a>
                <p
                  v-if="contact.adresse"
                  class="flex items-center gap-2 text-sm text-af-corps"
                >
                  <font-awesome-icon :icon="['fas', 'location-dot']" class="w-4 h-4 text-af-atone-2 shrink-0" />
                  {{ contact.adresse }}
                </p>
              </div>
            </div>
          </div>

          <!-- Actions -->
          <div class="p-6 md:p-8">
            <div v-if="isAuthenticated" class="space-y-4">
              <button
                @click="contacterPorteur"
                :disabled="contactEnvoye"
                class="w-full py-4 font-semibold rounded-lg transition-all flex items-center justify-center gap-3"
                :class="contactEnvoye
                  ? 'bg-af-fond text-af-atone cursor-not-allowed'
                  : 'bg-af-degrade text-white transition hover:opacity-90'"
              >
                <font-awesome-icon
                  :icon="contactEnvoye ? ['fas', 'check-circle'] : ['fas', 'envelope']"
                  class="w-5 h-5"
                />
                {{ contactEnvoye ? t('africantives.detail.contact_envoye') : t('africantives.detail.contacter') }}
              </button>
            </div>

            <div
              v-else
              class="bg-af-chocolat/5 border border-af-chocolat/20 rounded-lg p-6 text-center"
            >
              <font-awesome-icon
                :icon="['fas', 'lock']"
                class="w-8 h-8 text-af-chocolat mx-auto mb-3"
              />
              <p class="text-af-chocolat font-medium mb-4">
                {{ t('africantives.detail.connexion_texte') }}
              </p>
              <NuxtLink
                to="/login"
                class="inline-flex items-center gap-2 px-6 py-3 bg-af-chocolat text-white font-medium rounded-lg hover:bg-af-chocolat/90 transition-colors"
              >
                <font-awesome-icon :icon="['fas', 'right-to-bracket']" class="w-4 h-4" />
                {{ t('commun.actions.se_connecter') }}
              </NuxtLink>
            </div>
          </div>
        </div>

        <!-- Retour -->
        <div class="mt-8 text-center">
          <NuxtLink
            to="/africantives"
            class="inline-flex items-center gap-2 text-af-corps hover:text-af-chocolat transition-colors"
          >
            <font-awesome-icon :icon="['fas', 'arrow-left']" class="w-4 h-4" />
            {{ t('africantives.detail.retour_liste') }}
          </NuxtLink>
        </div>
      </div>
    </template>
  </NuxtLayout>
</template>

<script setup lang="ts">

definePageMeta({ layout: false })
import { ref, computed, onMounted } from 'vue'
import { useRoute } from 'vue-router'
import {
  useAfricantives,
  type AfricantiveDetailAPI,
} from '~/composables/useAfricantives'
import { useUserStore } from '~/stores/user'
import type { VideoAfricaliveAPI } from '~/composables/useVideosAfricalive'

const { t } = useI18n()
const { formaterDate } = useFormatLocale()

const route = useRoute()
const userStore = useUserStore()
const { obtenirAfricantive } = useAfricantives()

// State
const loading = ref(true)
const initiative = ref<AfricantiveDetailAPI | null>(null)
const contactEnvoye = ref(false)

// Computed
const { libelleInitiative } = useThemesAfricalive()
const libelleTheme = computed(() => libelleInitiative(initiative.value?.theme, initiative.value?.domaine))

const { lister: listerVideos } = useVideosAfricalive()
const videos = ref<VideoAfricaliveAPI[]>([])
onMounted(async () => {
  videos.value = (await listerVideos({ africantive: route.params.id as string }).catch(() => null))?.data ?? []
})
const isAuthenticated = computed(() => userStore.isAuthenticated)

const breadcrumbs = computed(() => [
  { label: 'Africanphonie', to: '/initiatives' },
  { label: 'Africans International', to: '/africantives' },
  { label: initiative.value?.titre || t('africantives.detail.detail'), to: undefined },
])

const dateFormatee = computed(() => {
  if (!initiative.value) return ''
  return formaterDate(initiative.value.created_at)
})

// Contacts de l'initiateur (filtrer ceux entierement vides)
const contacts = computed(() => {
  const i = initiative.value
  if (!i) return []
  return [
    { courriel: i.contact1_courriel, telephone: i.contact1_telephone, adresse: i.contact1_adresse },
    { courriel: i.contact2_courriel, telephone: i.contact2_telephone, adresse: i.contact2_adresse },
  ].filter(c => c.courriel || c.telephone || c.adresse)
})

const aContacts = computed(() => contacts.value.length > 0)

// Methods
const contacterPorteur = () => {
  contactEnvoye.value = true
  alert(t('africantives.detail.alerte_contact'))
}

// Lifecycle
// Aperçu sur les réseaux : chargé au rendu serveur, seul HTML que lisent leurs
// robots (le contenu de la page, lui, se charge dans le navigateur).
const { data: apercu } = await useAsyncData(`apercu-africantive-${route.params.id}`, () => obtenirAfricantive(route.params.id as string))
useApercuSocial(() => apercu.value && { titre: apercu.value.titre, description: apercu.value.description, image: apercu.value.image_couverture_url })

onMounted(async () => {
  const id = route.params.id as string
  const resultat = await obtenirAfricantive(id)
  initiative.value = resultat

  if (initiative.value) {
    const titreInitiative = initiative.value.titre
    useHead({
      title: () => t('africantives.detail.meta_titre', { titre: titreInitiative }),
      meta: [
        {
          name: 'description',
          content: initiative.value.description.substring(0, 160),
        },
      ],
    })
  }

  loading.value = false
})

// Nom de territoire affiché dans la langue courante (la donnée reste le nom fr).
const nomTerritoire = useNomTerritoire()
</script>
