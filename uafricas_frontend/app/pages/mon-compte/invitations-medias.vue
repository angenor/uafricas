<template>
  <NuxtLayout name="africans">
    <template #fil-ariane>
      <AfricansFilAriane
        :segments="[{ libelle: t('media.nav.mon_compte'), vers: '/mon-compte/profil' }, { libelle: t('media.page_invitations.fil') }]"
      />
    </template>

    <div class="flex flex-col gap-6">
      <header>
        <h1 class="text-[24px]/[1.3] font-bold text-af-encre">{{ t('media.page_invitations.titre') }}</h1>
        <p class="mt-1 text-[14px]/[1.5] text-af-corps">{{ t('media.page_invitations.sous_titre') }}</p>
      </header>
      <div v-if="acceptationReussie" class="mb-6 rounded-lg bg-af-vert/5 border border-af-vert/30 px-4 py-3 text-sm text-af-vert">
        {{ t('media.page_invitations.acceptee') }}
        <NuxtLink to="/mon-compte/mes-supports" class="font-semibold underline hover:no-underline">
          {{ t('media.page_invitations.voir_supports') }}
        </NuxtLink>
      </div>

      <div v-if="erreur" class="mb-6 rounded-lg bg-af-live/5 border border-af-live/30 px-4 py-3 text-sm text-af-live">
        {{ erreur }}
      </div>

      <div v-if="chargement" class="flex justify-center py-16">
        <div class="animate-spin rounded-full h-8 w-8 border-b-2 border-af-chocolat"></div>
      </div>

      <div v-else-if="invitations.length === 0" class="text-center py-16">
        <font-awesome-icon :icon="['fas', 'envelope-open']" class="w-12 h-12 text-af-atone-2 mb-4" />
        <p class="text-af-corps mb-1">{{ t('media.page_invitations.vide') }}</p>
        <p class="text-sm text-af-atone-2">
          {{ t('media.page_invitations.vide_aide') }}
        </p>
      </div>

      <ul v-else class="space-y-4">
        <li
          v-for="invitation in invitations"
          :key="invitation.id"
          class="bg-af-surface rounded-lg shadow-sm border border-af-bordure p-5"
          :class="{ 'opacity-60': invitation.expiree }"
        >
          <div class="flex items-start justify-between gap-4 flex-wrap mb-2">
            <div class="min-w-0">
              <h2 class="font-semibold text-af-encre">
                {{ invitation.support_nom || lib('type_objet', invitation.type_support) }}
              </h2>
              <p class="text-xs text-af-atone-2 mt-0.5">
                {{ lib('type_objet', invitation.type_support) }} ·
                {{ t('media.page_invitations.invitation_du', { date: dateFormatee(invitation.created_at) }) }}
              </p>
            </div>
            <span
              class="shrink-0 rounded-full px-3 py-1 text-xs font-bold uppercase tracking-wide"
              :class="styleStatut(invitation)"
            >
              {{ libelleStatut(invitation) }}
            </span>
          </div>

          <i18n-t keypath="media.page_invitations.propose_role" tag="p" scope="global" class="text-sm text-af-corps">
            <template #invitant><span class="font-medium text-af-encre">{{ invitant(invitation) }}</span></template>
            <template #role><span class="font-medium text-af-encre">{{ lib('role_detenteur', invitation.role) }}</span></template>
          </i18n-t>
          <p class="mt-1 text-xs text-af-atone">
            {{ lib('role_detenteur_description', invitation.role) }}
          </p>

          <!-- Expirée : on l'annonce plutôt que de laisser des boutons que le
               serveur rejetterait de toute façon. -->
          <p v-if="invitation.expiree && invitation.statut === 'en_attente'" class="mt-3 text-sm text-af-atone">
            <font-awesome-icon :icon="['fas', 'clock']" class="w-3.5 h-3.5 me-1" />
            {{ t('media.page_invitations.expiree', { date: dateFormatee(invitation.expire_at) }) }}
          </p>

          <div v-else-if="estActionnable(invitation)" class="mt-4 flex flex-wrap items-center gap-3">
            <button
              type="button"
              class="cursor-pointer rounded-full bg-af-vert px-5 py-1.5 text-sm font-medium text-white transition-colors hover:bg-af-vert/90 disabled:cursor-not-allowed disabled:opacity-50"
              :disabled="enCours === invitation.id"
              @click="repondre(invitation, 'accepter')"
            >
              {{ t('media.demandes_engagement.accepter') }}
            </button>
            <button
              type="button"
              class="cursor-pointer rounded-full border border-af-bordure bg-af-surface px-5 py-1.5 text-sm font-medium text-af-corps transition-colors hover:bg-af-fond disabled:cursor-not-allowed disabled:opacity-50"
              :disabled="enCours === invitation.id"
              @click="repondre(invitation, 'refuser')"
            >
              {{ t('media.demandes_engagement.refuser') }}
            </button>
            <span class="text-xs text-af-atone-2">
              {{ t('media.page_invitations.repondre_avant', { date: dateFormatee(invitation.expire_at) }) }}
            </span>
          </div>

          <p v-else-if="invitation.statut === 'acceptee'" class="mt-3 text-sm">
            <NuxtLink to="/mon-compte/mes-supports" class="text-af-chocolat font-medium hover:underline">
              {{ t('media.page_invitations.retrouver') }}
            </NuxtLink>
          </p>
        </li>
      </ul>
    </div>

    <template #rail>
      <ComptePanneauNavigation />
    </template>
  </NuxtLayout>
</template>

<script setup lang="ts">
/**
 * Les invitations à co-détenir un support média, US5.
 *
 * Un propriétaire de chaîne ou de station invite par courriel ; l'invité
 * accepte ou refuse ici. Une acceptation le fait entrer dans l'équipe du
 * support, visible depuis « Mes supports ».
 */
import {
  useMediaDetention,
  type InvitationDetenteurAPI,
} from '~/composables/useMediaDetention'

definePageMeta({ middleware: 'auth', layout: false })

const { t } = useI18n()
const lib = useLibelleMedia()
const { formaterDate } = useFormatLocale()

useHead({ title: () => t('media.page_invitations.meta_titre') })

const { mesInvitations, repondreInvitation, chargement, erreur } = useMediaDetention()

const invitations = ref<InvitationDetenteurAPI[]>([])

/** Invitation en cours de traitement : évite le double clic sur Accepter/Refuser. */
const enCours = ref<string | null>(null)

/** Affiché après une acceptation, pour orienter vers le support fraîchement rejoint. */
const acceptationReussie = ref(false)

const charger = async () => {
  invitations.value = await mesInvitations()
}

onMounted(charger)

/**
 * Une invitation expirée n'est jamais basculée en base : aucune tâche de fond
 * ne périme les invitations, c'est la lecture qui tranche via le champ
 * `expiree` calculé par le serveur. Le statut peut donc valoir encore
 * `en_attente` alors que l'invitation n'est plus actionnable, `expiree` prime.
 */
const estActionnable = (invitation: InvitationDetenteurAPI): boolean =>
  invitation.statut === 'en_attente' && !invitation.expiree

const libelleStatut = (invitation: InvitationDetenteurAPI): string =>
  invitation.expiree && invitation.statut === 'en_attente'
    ? lib('statut_invitation', 'expiree')
    : lib('statut_invitation', invitation.statut)

const STYLES_STATUT: Record<string, string> = {
  en_attente: 'bg-af-chocolat/10 text-af-chocolat',
  acceptee: 'bg-af-vert/10 text-af-vert',
  refusee: 'bg-af-live/10 text-af-live',
  expiree: 'bg-af-fond text-af-corps',
}

const styleStatut = (invitation: InvitationDetenteurAPI): string =>
  invitation.expiree && invitation.statut === 'en_attente'
    ? STYLES_STATUT.expiree!
    : STYLES_STATUT[invitation.statut]!


const invitant = (invitation: InvitationDetenteurAPI): string => {
  const nom = [invitation.invite_par_prenom, invitation.invite_par_nom].filter(Boolean).join(' ')
  return nom || t('media.page_invitations.un_detenteur')
}

const repondre = async (invitation: InvitationDetenteurAPI, reponse: 'accepter' | 'refuser') => {
  enCours.value = invitation.id
  const ok = await repondreInvitation(invitation.id, reponse)
  enCours.value = null
  if (!ok) return
  if (reponse === 'accepter') acceptationReussie.value = true
  // La liste est rechargée : le serveur est seul juge du statut résultant.
  await charger()
}

const dateFormatee = (iso: string) =>
  formaterDate(iso, { day: 'numeric', month: 'long', year: 'numeric' })


</script>
