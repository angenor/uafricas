<template>
  <NuxtLayout name="africans">
    <template #bandeau>
      <AfricansBandeauModule
        :titre="annonce?.titre ?? t('marche.detail.annonce')"
        :sous-titre="annonce ? `${annonce.categorie}${annonce.ville ? ' · ' + annonce.ville : ''}` : undefined"
        :image="annonce?.photo_url ?? null"
      >
        <template v-if="annonce" #action>
          <div class="flex flex-wrap items-center justify-end gap-2">
            <CommonBoutonPartager sombre :texte="`${annonce.titre}, sur AfroZmarket`" />
            <span
              v-if="annonce.sens === 'demande'"
              class="rounded border border-af-encre bg-af-surface px-4 py-2 text-[14px]/[1.4] font-bold text-af-encre"
            >
              {{ t('marche.sens.je_cherche') }}
            </span>
            <span
              v-else
              class="rounded-lg px-4 py-2 text-[14px]/[1.4] font-bold"
              :class="classeTypeEchange(annonce.type_echange)"
            >
              {{ libelleTypeEchange(annonce.type_echange) }}
            </span>
          </div>
        </template>
      </AfricansBandeauModule>
    </template>

    <template #fil-ariane>
      <AfricansFilAriane
        :segments="[{ libelle: 'AfroZmarket', vers: '/marche-africain' }, { libelle: t('marche.bandeau.annonces_titre'), vers: '/marche-africain/annonces' }, { libelle: annonce?.titre ?? t('marche.detail.annonce') }]"
      />
    </template>

    <div v-if="loading" class="flex flex-col gap-5">
      <div v-for="n in 3" :key="n" class="h-40 animate-pulse rounded-lg bg-af-bordure" />
    </div>

    <div v-else-if="!annonce" class="rounded-lg border border-af-bordure bg-af-surface p-12 text-center">
      <font-awesome-icon icon="fa-solid fa-store" class="text-4xl text-af-atone-2" />
      <p class="mt-4 text-[16px]/[1.4] font-bold">{{ t('marche.detail.introuvable') }}</p>
      <p class="mt-2 text-[14px]/[1.4] text-af-corps">{{ t('marche.detail.introuvable_texte') }}</p>
      <AfricansBouton class="mt-6" variante="secondaire" icone="fa-solid fa-arrow-left" vers="/marche-africain/annonces">
        {{ t('marche.detail.retour') }}
      </AfricansBouton>
    </div>

    <div v-else class="flex flex-col gap-5">
      <!-- Prix et métadonnées -->
      <div class="flex flex-col gap-4 rounded-lg border border-af-bordure bg-af-surface p-6">
        <p class="text-[32px]/[1.2] font-bold text-af-chocolat">{{ prixFormate }}</p>

        <p class="flex flex-wrap items-center gap-x-5 gap-y-2 text-[12px]/[1.4] text-af-atone">
          <span class="flex items-center gap-1.5">
            <font-awesome-icon icon="fa-solid fa-location-dot" />
            {{ paysAffiche }}<template v-if="annonce.ville"> · {{ annonce.ville }}</template>
          </span>
          <span class="flex items-center gap-1.5">
            <font-awesome-icon icon="fa-solid fa-calendar-days" />
            {{ t('marche.detail.publie_le', { date: dateFormatee }) }}
          </span>
          <span class="flex items-center gap-1.5">
            <font-awesome-icon icon="fa-solid fa-tag" />
            {{ annonce.categorie }}
          </span>
          <NuxtLink
            v-if="annonce.filiere"
            :to="{ path: '/marche-africain', query: { filiere: annonce.filiere.slug } }"
            class="flex items-center gap-1.5 text-af-chocolat hover:underline"
          >
            <font-awesome-icon icon="fa-solid fa-seedling" />
            {{ annonce.filiere.nom }}
          </NuxtLink>
          <span v-if="annonce.secteur" class="flex items-center gap-1.5">
            <font-awesome-icon icon="fa-solid fa-briefcase" />
            {{ annonce.secteur }}
          </span>
        </p>

        <p v-if="annonce.vendeur_verifie" class="flex items-center gap-1.5 text-[14px]/[1.4] font-semibold text-af-vert">
          <font-awesome-icon icon="fa-solid fa-circle-check" />
          {{ annonce.sens === 'demande' ? t('marche.carte.acheteur_verifie') : t('marche.carte.vendeur_verifie') }}
          <span class="font-normal text-af-atone">· {{ t('marche.carte.verifie_aide') }}</span>
        </p>

        <AfricansEtiquette v-if="annonce.quantite && annonce.quantite > 1" class="self-start">
          <font-awesome-icon icon="fa-solid fa-boxes-stacked" class="me-1.5" />
          {{ t('marche.detail.quantite_min', { n: annonce.quantite }) }}
        </AfricansEtiquette>
      </div>

      <img
        v-if="annonce.photo_url"
        :src="annonce.photo_url"
        :alt="annonce.titre"
        class="w-full rounded-lg border border-af-bordure object-cover"
      />

      <AfricansAccordeon :titre="t('commun.general.description')" icone="fa-solid fa-align-left" fond="blanc" par-defaut-ouvert>
        <p class="text-[14px]/[1.4] whitespace-pre-line text-af-corps">{{ annonce.description }}</p>
      </AfricansAccordeon>

      <AfricansAccordeon
        v-if="annonce.type_annonceur === 'entreprise' && (annonce.nom_entreprise || annonce.contact_telephone || annonce.contact_email || annonce.contact_adresse)"
        :titre="t('marche.detail.coordonnees')"
        icone="fa-solid fa-building"
      >
        <ul class="flex flex-col gap-3">
          <li v-if="annonce.nom_entreprise" class="flex items-center gap-3 text-[14px]/[1.4] font-bold text-af-encre">
            <font-awesome-icon icon="fa-solid fa-building" class="w-4 text-af-atone" />
            {{ annonce.nom_entreprise }}
          </li>
          <li v-if="annonce.contact_telephone" class="flex items-center gap-3 text-[14px]/[1.4] text-af-corps">
            <font-awesome-icon icon="fa-solid fa-phone" class="w-4 text-af-atone" />
            <a :href="`tel:${annonce.contact_telephone}`" class="transition hover:text-af-chocolat">{{ annonce.contact_telephone }}</a>
          </li>
          <li v-if="annonce.contact_email" class="flex items-center gap-3 text-[14px]/[1.4] text-af-corps">
            <font-awesome-icon icon="fa-solid fa-envelope" class="w-4 text-af-atone" />
            <a :href="`mailto:${annonce.contact_email}`" class="transition hover:text-af-chocolat">{{ annonce.contact_email }}</a>
          </li>
          <li v-if="annonce.contact_adresse" class="flex items-center gap-3 text-[14px]/[1.4] text-af-corps">
            <font-awesome-icon icon="fa-solid fa-location-dot" class="w-4 text-af-atone" />
            {{ annonce.contact_adresse }}
          </li>
          <li v-if="annonce.site_web_url">
            <a
              :href="annonce.site_web_url"
              target="_blank"
              rel="noopener noreferrer"
              class="flex items-center gap-3 text-[14px]/[1.4] font-bold text-af-chocolat transition hover:opacity-70"
            >
              <font-awesome-icon icon="fa-solid fa-arrow-up-right-from-square" class="w-4" />
              {{ t('marche.detail.site_web') }}
            </a>
          </li>
        </ul>
      </AfricansAccordeon>
    </div>

    <template #rail>
      <template v-if="annonce">
        <AfricansPanneau :titre="t('marche.detail.annonceur')" icone="fa-solid fa-user">
          <div class="flex flex-col gap-4">
            <div class="flex items-center gap-3">
              <span class="grid size-12 shrink-0 place-items-center rounded-full bg-af-chocolat/15 text-[17px]/[1.4] font-bold text-af-chocolat">
                {{ annonce.user.prenom.charAt(0) }}{{ annonce.user.nom.charAt(0) }}
              </span>
              <p class="text-[14px]/[1.4] font-bold text-af-encre">
                {{ annonce.user.prenom }} {{ annonce.user.nom }} <AfricansPointIdentification :membre="annonce.user.uid" />
              </p>
            </div>

            <!-- Chaque badge dit ce qui est vérifié ET ce qui ne l'est pas :
                 masquer les non-vérifiés laisserait croire à un profil complet. -->
            <ul class="flex flex-col gap-2">
              <li
                v-for="badge in badgesCredibilite"
                :key="badge.cle"
                class="flex items-center gap-2 text-[12px]/[1.4]"
                :class="badge.valide ? 'text-af-vert' : 'text-af-atone'"
                :title="badge.valide ? badge.libelleValide : badge.libelleInvalide"
              >
                <font-awesome-icon :icon="badge.valide ? 'fa-solid fa-circle-check' : 'fa-solid fa-circle-xmark'" />
                {{ badge.libelle }}
              </li>
            </ul>
          </div>
        </AfricansPanneau>

        <AfricansPanneau :titre="t('marche.detail.actions')" icone="fa-solid fa-hand-point-up">
          <div v-if="estProprietaire" class="flex flex-col gap-3">
            <p class="text-[14px]/[1.4] text-af-corps">{{ t('marche.detail.votre_annonce') }}</p>
            <AfricansBouton pleine-largeur icone="fa-solid fa-sliders" vers="/marche-africain/mes-annonces">
              {{ t('marche.detail.gerer') }}
            </AfricansBouton>
          </div>

          <div v-else-if="isAuthenticated" class="flex flex-col gap-3">
            <AfricansBouton pleine-largeur icone="fa-solid fa-envelope" @click="ouvrirContact">
              {{ t('marche.detail.contacter_auteur') }}
            </AfricansBouton>
            <MarcheFavoriBouton :annonce-id="annonce.id" avec-libelle variante="detail" class="w-full" />
          </div>

          <div v-else class="flex flex-col gap-3">
            <p class="text-[14px]/[1.4] text-af-corps">
              {{ t('marche.detail.connexion_requise') }}
            </p>
            <AfricansBouton pleine-largeur icone="fa-solid fa-right-to-bracket" :vers="`/login?redirect=/marche-africain/${annonce.id}`">
              {{ t('commun.actions.se_connecter') }}
            </AfricansBouton>
          </div>
        </AfricansPanneau>
      </template>
    </template>

    <!-- Contact : la conversation s'ouvre ensuite dans la messagerie ancrée. -->
    <AfricansModale
      v-model="showContactModal"
      :titre="t('marche.detail.contacter_annonceur')"
      :sous-titre="annonce?.titre"
    >
      <div class="flex flex-col gap-4">
        <AfricansChamp
          v-model="messageContact"
          :libelle="t('marche.detail.votre_message')"
          type="textarea"
          :placeholder="t('marche.detail.message_placeholder')"
          obligatoire
        />
        <p v-if="erreurContact" role="alert" class="flex items-start gap-2 text-[12px]/[1.4] text-af-live">
          <font-awesome-icon icon="fa-solid fa-circle-exclamation" class="mt-0.5" />
          {{ erreurContact }}
        </p>
      </div>

      <template #actions>
        <button
          type="button"
          class="text-base font-bold text-af-corps transition hover:opacity-70"
          @click="showContactModal = false"
        >
          {{ t('commun.actions.annuler') }}
        </button>
        <AfricansBouton
          :desactive="contactEnCours"
          :tourne="contactEnCours"
          :icone="contactEnCours ? 'fa-solid fa-spinner' : 'fa-solid fa-paper-plane'"
          @click="envoyerContact"
        >
          {{ contactEnCours ? t('commun.etats.envoi') : t('commun.actions.envoyer') }}
        </AfricansBouton>
      </template>
    </AfricansModale>
  </NuxtLayout>
</template>

<script setup lang="ts">
import { ref, computed, onMounted } from 'vue'
import { useRoute } from 'vue-router'
import {
  useMarcheAfricain,
  useLibellesMarche,
  classeTypeEchange,
  type AnnonceDetailAPI,
} from '~/composables/useMarcheAfricain'
import { useMessagerie } from '~/composables/useMessagerie'
import { useUserStore } from '~/stores/user'
import { navigateTo } from '#app'

definePageMeta({ layout: false })

const { t } = useI18n()
const { formaterDate } = useFormatLocale()
const { libelleTypeEchange, prixLocal } = useLibellesMarche()
const route = useRoute()
const userStore = useUserStore()
const { obtenirAnnonce, contacterAuteur, erreur } = useMarcheAfricain()
const { listerConversations, demanderOuverture } = useMessagerie()
const { redirigerVersConnexion } = useAuth()

// State
const loading = ref(true)
const annonce = ref<AnnonceDetailAPI | null>(null)
const showContactModal = ref(false)
const messageContact = ref('')
const contactEnCours = ref(false)
const erreurContact = ref<string | null>(null)

// Computed
const isAuthenticated = computed(() => userStore.isAuthenticated)
const estProprietaire = computed(
  () => isAuthenticated.value && annonce.value?.user.uid === userStore.user?.id,
)

const prixFormate = computed(() => {
  if (!annonce.value) return ''
  // Pour une demande d'achat, le prix est un budget ; son absence n'est pas un don.
  if (annonce.value.sens === 'demande') {
    return annonce.value.prix > 0
      ? t('marche.carte.budget', { prix: prixLocal(annonce.value.prix, annonce.value.devise) })
      : t('marche.sens.sur_devis')
  }
  return prixLocal(annonce.value.prix, annonce.value.devise)
})

const dateFormatee = computed(() => {
  if (!annonce.value) return ''
  return formaterDate(annonce.value.created_at)
})

const breadcrumbs = computed(() => [
  { label: t('marche.presentation.titre'), to: '/marche-africain/annonces' },
  { label: annonce.value?.titre || t('commun.general.details'), to: undefined },
])

// Badges de credibilite de l'annonceur (vert = verifie, rouge = non verifie)
const badgesCredibilite = computed(() => {
  const u = annonce.value?.user
  return [
    {
      cle: 'telephone',
      icone: 'phone',
      libelle: t('marche.detail.badges.telephone'),
      valide: !!u?.telephone_verifie,
      libelleValide: t('marche.detail.badges.telephone_valide'),
      libelleInvalide: t('marche.detail.badges.telephone_invalide'),
    },
    {
      cle: 'identite',
      icone: 'id-card',
      libelle: t('marche.detail.badges.identite'),
      valide: !!u?.documents_verifie,
      libelleValide: t('marche.detail.badges.identite_valide'),
      libelleInvalide: t('marche.detail.badges.identite_invalide'),
    },
    {
      cle: 'compte',
      icone: 'user-shield',
      libelle: t('marche.detail.badges.compte'),
      valide: !!u?.compte_valide,
      libelleValide: t('marche.detail.badges.compte_valide'),
      libelleInvalide: t('marche.detail.badges.compte_invalide'),
    },
  ]
})

const nomTerritoire = useNomTerritoire()
const paysAffiche = computed(() => {
  if (!annonce.value) return ''
  if (annonce.value.pays.length > 0) {
    return annonce.value.pays.map(p => nomTerritoire(p)).join(', ')
  }
  return t('marche.detail.non_specifie')
})

const ouvrirContact = () => {
  if (!isAuthenticated.value) {
    redirigerVersConnexion()
    return
  }
  erreurContact.value = null
  showContactModal.value = true
}

const envoyerContact = async () => {
  if (!annonce.value) return
  if (messageContact.value.trim().length === 0) {
    erreurContact.value = t('marche.detail.message_requis')
    return
  }
  contactEnCours.value = true
  erreurContact.value = null
  try {
    const resultat = await contacterAuteur(annonce.value.id, messageContact.value.trim())
    if (resultat) {
      showContactModal.value = false
      messageContact.value = ''
      // Ouvre la fenêtre de messagerie sur la conversation avec l'auteur
      await listerConversations()
      demanderOuverture({
        id: resultat.ami_id,
        nom: annonce.value.user.nom,
        prenom: annonce.value.user.prenom,
        slug: null,
        photoUrl: null,
        fonction: null,
        pays: null,
      })
    } else {
      erreurContact.value = erreur.value || t('marche.detail.erreur_contact')
    }
  } finally {
    contactEnCours.value = false
  }
}

// Aperçu sur les réseaux : chargé au rendu serveur, seul HTML que lisent leurs
// robots (le contenu de la page, lui, se charge dans le navigateur).
const { data: apercu } = await useAsyncData(`apercu-annonce-${route.params.id}`, () => obtenirAnnonce(route.params.id as string))
useApercuSocial(() => apercu.value && { titre: apercu.value.titre, description: apercu.value.description, image: apercu.value.photo_url })

// Lifecycle
onMounted(async () => {
  const id = route.params.id as string
  const resultat = await obtenirAnnonce(id)
  annonce.value = resultat

  if (annonce.value) {
    useHead({
      title: () => t('marche.detail.titre_page', { titre: annonce.value?.titre ?? '' }),
      meta: [
        {
          name: 'description',
          content: annonce.value.description.substring(0, 160),
        },
      ],
    })
  }

  loading.value = false
})
</script>
