<script setup lang="ts">
/**
 * Offrir un cadeau virtuel : Tailwind v4 pur (Principe VI, jamais daisyUI côté
 * membre). Reprend la coque des modales de partage de la plateforme.
 *
 * Trois étapes, dans cet ordre : choisir le cadeau et le mode → payer → issue.
 * Le parcours de paiement propose **explicitement** l'aboutissement ET l'échec :
 * un simulateur qui ne saurait qu'aboutir rendrait invérifiable la garantie
 * « échec = 0 point, 0 répartition ».
 */
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import {
  useCadeaux, formaterMontant,
  type Cadeau, type Catalogue, type IntentionPaiement, type ModeCadeau,
} from '~/composables/useCadeaux'
import { useUserStore } from '~/stores/user'

const props = defineProps<{
  isOpen: boolean
  /** Famille du contenu, ou `'profil'` pour un cadeau offert depuis un profil. */
  typeObjet: string
  /** Identifiant du contenu, ou du membre si `typeObjet === 'profil'`. */
  objetId: string
  /** Nom du destinataire, affiché à titre indicatif avant résolution serveur. */
  destinataire?: string
}>()

const emit = defineEmits<{
  (e: 'close'): void
  (e: 'offert', points: number): void
}>()

const { t } = useI18n()
const { localeIntl, formaterNombre } = useFormatLocale()
const { obtenirCatalogue, envoyerCadeau, confirmerPaiement } = useCadeaux()

/** Montant formaté dans la langue courante. */
const montant = (valeur: number) => formaterMontant(valeur, devise.value, localeIntl.value)
const userStore = useUserStore()

type Etape = 'choix' | 'paiement' | 'succes' | 'echec'

const etape = ref<Etape>('choix')
const catalogue = ref<Catalogue | null>(null)
const chargement = ref(true)
const enCours = ref(false)
const erreur = ref('')

const cadeauChoisi = ref<Cadeau | null>(null)
const mode = ref<ModeCadeau>('soutien_financier')
const message = ref('')
const intention = ref<IntentionPaiement | null>(null)
const pointsCredites = ref(0)

const MESSAGE_MAX = 280

/**
 * Répartition annoncée AVANT le paiement, calculée exactement comme le serveur
 * (division entière, part plateforme par différence). Annoncer 1 800 puis en
 * journaliser 1 799 détruirait la confiance dans tout le reste de l'écran.
 */
const repartition = computed(() => {
  const c = cadeauChoisi.value
  const taux = catalogue.value?.taux_commission ?? 10
  if (!c) return { beneficiaire: 0, plateforme: 0 }
  const beneficiaire = mode.value === 'points' ? 0 : Math.floor((c.prix * (100 - taux)) / 100)
  return { beneficiaire, plateforme: c.prix - beneficiaire }
})

const devise = computed(() => catalogue.value?.devise ?? 'XOF')

const reinitialiser = () => {
  etape.value = 'choix'
  cadeauChoisi.value = null
  mode.value = 'soutien_financier'
  message.value = ''
  intention.value = null
  pointsCredites.value = 0
  erreur.value = ''
  enCours.value = false
}

const charger = async () => {
  chargement.value = true
  erreur.value = ''
  try {
    catalogue.value = await obtenirCatalogue()
  } catch {
    erreur.value = t('engagement.offrir.erreur_catalogue')
  } finally {
    chargement.value = false
  }
}

watch(() => props.isOpen, (ouvert) => {
  if (ouvert) {
    reinitialiser()
    charger()
  }
})

const fermer = () => {
  if (enCours.value) return
  emit('close')
}

/** Message d'erreur serveur affiché tel quel : il est déjà rédigé en français. */
const signaler = (e: unknown, defaut: string) => {
  const data = (e as { data?: { error?: string } })?.data
  erreur.value = data?.error || defaut
}

const passerAuPaiement = async () => {
  if (!cadeauChoisi.value) return
  if (!userStore.accessToken) {
    erreur.value = t('engagement.offrir.connexion_requise')
    return
  }

  enCours.value = true
  erreur.value = ''
  try {
    intention.value = await envoyerCadeau(
      cadeauChoisi.value.id,
      mode.value,
      props.typeObjet,
      props.objetId,
      message.value,
    )
    if (intention.value) etape.value = 'paiement'
  } catch (e) {
    signaler(e, t('engagement.offrir.erreur_envoi'))
  } finally {
    enCours.value = false
  }
}

/**
 * Issue du paiement simulé. `aboutir = false` est un chemin de premier ordre,
 * pas une trappe de test : il doit être aussi accessible que la réussite.
 */
const conclure = async (aboutir: boolean) => {
  if (!intention.value) return
  enCours.value = true
  erreur.value = ''
  try {
    const res = await confirmerPaiement(intention.value.reference_paiement, aboutir)
    if (res?.etat === 'abouti') {
      pointsCredites.value = res.points_credites
      etape.value = 'succes'
      emit('offert', res.points_credites)
    } else {
      etape.value = 'echec'
    }
  } catch (e) {
    signaler(e, t('engagement.offrir.erreur_confirmation'))
    etape.value = 'echec'
  } finally {
    enCours.value = false
  }
}

const onKeydown = (e: KeyboardEvent) => {
  if (e.key === 'Escape' && props.isOpen) fermer()
}
onMounted(() => window.addEventListener('keydown', onKeydown))
onBeforeUnmount(() => window.removeEventListener('keydown', onKeydown))
</script>

<template>
  <AfricansModale
    :model-value="isOpen"
    :titre="t('engagement.offrir.titre')"
    :sous-titre="destinataire ? t('engagement.offrir.pour', { nom: destinataire }) : undefined"
    icone="fa-solid fa-gift"
    @update:model-value="fermer()"
  >
    <p v-if="chargement" class="py-10 text-center text-[14px]/[1.4] text-af-atone">
      <font-awesome-icon icon="fa-solid fa-spinner" class="animate-spin" />
      {{ t('engagement.offrir.chargement_catalogue') }}
    </p>

    <template v-else>
      <p
        v-if="erreur"
        class="mb-4 rounded-lg border border-af-live/20 bg-af-live/5 px-4 py-3 text-[14px]/[1.4] text-af-live"
      >
        {{ erreur }}
      </p>

      <!-- ─── Étape 1 : choix du cadeau et du mode ─── -->
      <template v-if="etape === 'choix'">
        <EngagementBandeauPaiementSimule v-if="catalogue?.paiement_simule" class="mb-4" />

        <p class="mb-2 text-[14px]/[1.4] text-af-atone italic">{{ t('engagement.offrir.choisir_cadeau') }}</p>
        <div class="grid grid-cols-2 gap-2.5 sm:grid-cols-3">
          <button
            v-for="c in catalogue?.cadeaux ?? []"
            :key="c.id"
            type="button"
            class="flex flex-col items-center gap-1.5 rounded-lg border-2 px-3 py-3 text-center transition active:scale-95"
            :class="cadeauChoisi?.id === c.id
              ? 'border-af-vert bg-af-vert/5'
              : 'border-af-bordure bg-af-surface hover:border-af-chocolat'"
            @click="cadeauChoisi = c"
          >
            <font-awesome-icon :icon="`fa-solid fa-${c.icone || 'gift'}`" class="text-2xl text-af-chocolat" />
            <span class="text-[12px] font-bold text-af-encre">{{ c.libelle }}</span>
            <span class="text-[11px] text-af-atone">{{ montant(c.prix) }}</span>
            <span class="text-[11px] font-bold text-af-vert">
              {{ t('engagement.offrir.plus_pts', { nb: formaterNombre(c.points) }, c.points) }}
            </span>
          </button>
        </div>

        <template v-if="cadeauChoisi">
          <p class="mt-5 mb-2 text-[14px]/[1.4] text-af-atone italic">
            {{ t('engagement.offrir.comment') }}
          </p>
          <div class="flex flex-col gap-2">
            <label
              class="flex cursor-pointer items-start gap-3 rounded-lg border-2 p-3 transition"
              :class="mode === 'soutien_financier'
                ? 'border-af-vert bg-af-vert/5'
                : 'border-af-bordure hover:border-af-chocolat'"
            >
              <input v-model="mode" type="radio" value="soutien_financier" class="mt-1 accent-af-vert">
              <span>
                <span class="block text-[14px]/[1.4] font-bold text-af-encre">{{ t('engagement.offrir.mode_soutien') }}</span>
                <i18n-t scope="global" keypath="engagement.offrir.mode_soutien_detail" tag="span" class="mt-0.5 block text-[12px]/[1.6] text-af-corps">
                  <template #beneficiaire>{{ montant(repartition.beneficiaire) }}</template>
                  <template #plateforme>{{ montant(repartition.plateforme) }}</template>
                  <template #points><strong class="font-bold text-af-vert">{{ t('engagement.offrir.plus_points', { nb: formaterNombre(cadeauChoisi.points) }, cadeauChoisi.points) }}</strong></template>
                </i18n-t>
              </span>
            </label>

            <label
              class="flex cursor-pointer items-start gap-3 rounded-lg border-2 p-3 transition"
              :class="mode === 'points'
                ? 'border-af-vert bg-af-vert/5'
                : 'border-af-bordure hover:border-af-chocolat'"
            >
              <input v-model="mode" type="radio" value="points" class="mt-1 accent-af-vert">
              <span>
                <span class="block text-[14px]/[1.4] font-bold text-af-encre">{{ t('engagement.offrir.mode_points') }}</span>
                <i18n-t scope="global" keypath="engagement.offrir.mode_points_detail" tag="span" class="mt-0.5 block text-[12px]/[1.6] text-af-corps">
                  <template #points><strong class="font-bold text-af-vert">{{ t('engagement.offrir.plus_points', { nb: formaterNombre(cadeauChoisi.points) }, cadeauChoisi.points) }}</strong></template>
                </i18n-t>
              </span>
            </label>
          </div>

          <div class="mt-5">
            <AfricansChamp
              v-model="message"
              :libelle="t('engagement.offrir.message_libelle')"
              type="textarea"
              :lignes="2"
              :maxlength="MESSAGE_MAX"
              :placeholder="t('engagement.offrir.message_placeholder')"
              :aide="t('commun.formulaire.facultatif')"
            />
            <p class="mt-1 text-end text-[11px] text-af-atone-2">
              {{ message.length }} / {{ MESSAGE_MAX }}
            </p>
          </div>
        </template>
      </template>

      <!-- ─── Étape 2 : paiement ─── -->
      <template v-else-if="etape === 'paiement' && intention">
        <EngagementBandeauPaiementSimule v-if="intention.simule" class="mb-4" />

        <div class="rounded-lg border border-af-bordure bg-af-fond p-4">
          <dl class="flex flex-col gap-2 text-[14px]/[1.4]">
            <div class="flex justify-between gap-4">
              <dt class="text-af-atone">{{ t('engagement.offrir.recap_cadeau') }}</dt>
              <dd class="font-bold text-af-encre">{{ cadeauChoisi?.libelle }}</dd>
            </div>
            <div class="flex justify-between gap-4">
              <dt class="text-af-atone">{{ t('engagement.offrir.recap_beneficiaire') }}</dt>
              <dd class="font-bold text-af-encre">{{ intention.beneficiaire.nom_affiche }}</dd>
            </div>
            <div class="flex justify-between gap-4">
              <dt class="text-af-atone">{{ t('engagement.offrir.recap_montant') }}</dt>
              <dd class="text-[18px] font-bold text-af-chocolat">
                {{ montant(intention.montant) }}
              </dd>
            </div>
            <div class="flex justify-between gap-4 border-t border-af-bordure pt-2 text-[12px]">
              <dt class="text-af-atone">{{ t('engagement.offrir.recap_part_beneficiaire') }}</dt>
              <dd class="text-af-corps">{{ montant(intention.part_beneficiaire) }}</dd>
            </div>
            <div class="flex justify-between gap-4 text-[12px]">
              <dt class="text-af-atone">{{ t('engagement.offrir.recap_part_plateforme') }}</dt>
              <dd class="text-af-corps">{{ montant(intention.part_plateforme) }}</dd>
            </div>
            <div class="flex justify-between gap-4 border-t border-af-bordure pt-2">
              <dt class="text-af-atone">{{ t('engagement.offrir.recap_points') }}</dt>
              <dd class="font-bold text-af-vert">+{{ formaterNombre(intention.points) }}</dd>
            </div>
          </dl>
          <p class="mt-3 font-mono text-[11px] text-af-atone-2">
            {{ t('engagement.offrir.reference', { reference: intention.reference_paiement }) }}
          </p>
        </div>

        <p class="mt-4 text-center text-[12px]/[1.4] text-af-atone">
          {{ t('engagement.offrir.choisir_issue') }}
        </p>
      </template>

      <!-- ─── Étape 3a : succès ─── -->
      <div v-else-if="etape === 'succes'" class="flex flex-col items-center gap-3 py-6 text-center">
        <span class="grid size-14 place-items-center rounded-full bg-af-vert/10">
          <font-awesome-icon icon="fa-solid fa-check" class="text-2xl text-af-vert" />
        </span>
        <p class="text-[18px]/[1.4] font-bold text-af-encre">{{ t('engagement.offrir.succes_titre') }}</p>
        <p class="text-[14px]/[1.6] text-af-corps">
          <i18n-t scope="global" v-if="pointsCredites > 0" keypath="engagement.offrir.succes_points" tag="span">
            <template #nom>{{ intention?.beneficiaire.nom_affiche }}</template>
            <template #cadeau>{{ cadeauChoisi?.libelle?.toLowerCase() }}</template>
            <template #points><strong class="font-bold text-af-vert">{{ t('engagement.offrir.plus_points', { nb: formaterNombre(pointsCredites) }, pointsCredites) }}</strong></template>
          </i18n-t>
          <!--
            Points à zéro = la règle `cadeau_recu` a été désactivée en
            back-office. Le cadeau reste offert et la répartition journalisée :
            le dire vaut mieux qu'afficher « +0 points ».
          -->
          <template v-else>
            {{ t('engagement.offrir.succes_sans_points', { nom: intention?.beneficiaire.nom_affiche ?? '', cadeau: cadeauChoisi?.libelle?.toLowerCase() ?? '' }) }}
          </template>
        </p>
      </div>

      <!-- ─── Étape 3b : échec ─── -->
      <div v-else-if="etape === 'echec'" class="flex flex-col items-center gap-3 py-6 text-center">
        <span class="grid size-14 place-items-center rounded-full bg-af-live/10">
          <font-awesome-icon icon="fa-solid fa-xmark" class="text-2xl text-af-live" />
        </span>
        <p class="text-[18px]/[1.4] font-bold text-af-encre">{{ t('engagement.offrir.echec_titre') }}</p>
        <p class="text-[14px]/[1.6] text-af-corps">
          {{ t('engagement.offrir.echec_detail') }}
        </p>
      </div>
    </template>

    <template #actions>
      <template v-if="etape === 'choix'">
        <button
          type="button"
          class="text-base font-bold text-af-corps transition hover:opacity-70 disabled:opacity-50"
          :disabled="enCours"
          @click="fermer"
        >
          {{ t('commun.actions.annuler') }}
        </button>
        <AfricansBouton
          :desactive="!cadeauChoisi || enCours"
          :tourne="enCours"
          :icone="enCours ? 'fa-solid fa-spinner' : 'fa-solid fa-arrow-right'"
          @click="passerAuPaiement"
        >
          {{ t('commun.actions.continuer') }}
        </AfricansBouton>
      </template>

      <template v-else-if="etape === 'paiement'">
        <!-- L'échec est offert EXPLICITEMENT : sans lui, « échec = 0 point »
             resterait invérifiable pendant la phase de test. -->
        <button
          type="button"
          class="rounded-lg border border-af-live/40 px-5 py-2 text-base font-bold text-af-live transition hover:bg-af-live/5 disabled:opacity-50"
          :disabled="enCours"
          @click="conclure(false)"
        >
          {{ t('engagement.offrir.simuler_echec') }}
        </button>
        <AfricansBouton
          :desactive="enCours"
          :tourne="enCours"
          :icone="enCours ? 'fa-solid fa-spinner' : 'fa-solid fa-check'"
          @click="conclure(true)"
        >
          {{ t('engagement.offrir.confirmer_paiement') }}
        </AfricansBouton>
      </template>

      <template v-else>
        <AfricansBouton @click="fermer">{{ t('commun.actions.fermer') }}</AfricansBouton>
      </template>
    </template>
  </AfricansModale>
</template>
