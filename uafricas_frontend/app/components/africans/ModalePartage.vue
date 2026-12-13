<script setup lang="ts">
import { usePartageExterne, construireReseaux, ouvrirPartage, type ReseauExterne } from '~/composables/usePartageExterne'

/**
 * Modale de partage — la coquille commune des six modales de la plateforme.
 *
 * Elles existaient en six exemplaires, dont DEUX byte à byte identiques à
 * quatre phrases près (profil et contribution de gouvernance). Les quatre
 * autres rejouaient en plus, chacune pour soi, les six URL de réseaux
 * sociaux : un défaut d'encodage n'aurait été corrigé qu'à un seul endroit.
 *
 * Le contrat des appelantes est CONSERVÉ : `isOpen` / `close` / `submit`, et
 * les trois méthodes exposées que les pages pilotent par `ref`
 * (`setLoading`, `setError`, `setSuccess`). Aucune page à modifier.
 */
const props = withDefaults(defineProps<{
  isOpen: boolean
  titre: string
  /** Message de la confirmation, une fois le partage passé. */
  succesTexte?: string
  /** Texte accompagnant le lien sur les réseaux. Absent = pas de réseaux. */
  textePartage?: string
  /** Couple traçable, pour créditer l'auteur du contenu partagé. */
  typeObjet?: string
  objetId?: string
  /**
   * URL à partager. Par défaut la page courante — mais une modale ouverte
   * depuis une LISTE doit partager la fiche du contenu, pas la liste : c'est
   * ce que l'aperçu social des réseaux ira lire.
   */
  url?: string
  /**
   * Le partage sur le MUR est réservé aux membres ; les réseaux externes, non.
   * Un visiteur voit donc les boutons de partage et une invitation à se
   * connecter, à la place de la légende et du bouton d'envoi.
   */
  estConnecte?: boolean
  /** Réseaux et lien seulement : pour un contenu qui n'a pas de place sur le mur. */
  sansMur?: boolean
}>(), {
  estConnecte: true,
})
const { t } = useI18n()
// Repli traduit : une valeur par défaut de `withDefaults` serait figée en français.
const texteSucces = computed(() => props.succesTexte ?? t('coquille.partage.succes_texte'))

const emit = defineEmits<{
  (e: 'close'): void
  (e: 'submit', legende: string): void
}>()

const MAX = 500

const legende = ref('')
const enCours = ref(false)
const erreur = ref('')
const succes = ref(false)
const urlPage = ref('')
const lienCopie = ref(false)

const restant = computed(() => MAX - legende.value.length)

// L'URL n'est résolue qu'à l'OUVERTURE, côté client : `window` n'existe pas au
// rendu serveur, et la page peut avoir changé depuis le montage.
//
// `immediate` est INDISPENSABLE, et le garde client avec lui. Une page qui
// ouvre la modale par `v-if="objetChoisi"` conjugué à `:is-open="ouvert"` pose
// les deux `ref` dans le MÊME tick : le composant se monte déjà ouvert, et un
// `watch` paresseux ne se déclenche jamais — `props.isOpen` n'a pas changé
// depuis le montage, il valait déjà `true`. `urlPage` restait alors vide :
// « Copier le lien » copiait une chaîne vide et les six liens réseaux se
// construisaient sur du néant. Le cas se produit sur `/vidafrica` ; il se
// reproduira à chaque nouveau point d'appel ouvrant la modale de cette façon.
watch(() => props.isOpen, (ouvert) => {
  if (!ouvert || !import.meta.client) return
  legende.value = ''
  erreur.value = ''
  succes.value = false
  enCours.value = false
  lienCopie.value = false
  urlPage.value = props.url ? new URL(props.url, window.location.origin).href : window.location.href
}, { immediate: true })

const reseaux = computed(() =>
  props.textePartage ? construireReseaux(props.textePartage, urlPage.value) : [],
)

const { tracerPartage } = usePartageExterne()

const partagerReseau = (r: { url: string, reseau?: ReseauExterne }) => {
  ouvrirPartage(r as never)
  // Traçage best-effort, APRÈS l'ouverture : une erreur de comptage ne doit
  // pas empêcher le partage lui-même.
  if (r.reseau && props.typeObjet && props.objetId) {
    tracerPartage(props.typeObjet, props.objetId, r.reseau)
  }
}

// Feuille de partage du téléphone (WhatsApp, Messenger, SMS…) quand le
// navigateur en offre une : elle couvre les applications qui n'ont pas d'URL de
// partage. Lue à l'ouverture, `navigator` n'existant pas au rendu serveur.
const partageNatif = ref(false)
watch(() => props.isOpen, (ouvert) => {
  if (ouvert && import.meta.client) partageNatif.value = typeof navigator.share === 'function'
}, { immediate: true })

const partagerAvecLeTelephone = async () => {
  try {
    await navigator.share({ title: props.textePartage, text: props.textePartage, url: urlPage.value })
  }
  catch {
    // Annulé par le membre, ou refusé par le navigateur : rien à signaler.
  }
}

const copierLien = async () => {
  try {
    await navigator.clipboard.writeText(urlPage.value)
    lienCopie.value = true
    setTimeout(() => { lienCopie.value = false }, 2000)
  }
  catch {
    erreur.value = t('coquille.partage.copie_impossible')
  }
}

const fermer = () => {
  if (enCours.value) return
  emit('close')
}

const soumettre = () => {
  if (enCours.value) return
  if (legende.value.length > MAX) {
    erreur.value = t('coquille.partage.legende_trop_longue', { max: MAX })
    return
  }
  erreur.value = ''
  emit('submit', legende.value.trim())
}

// Les pages pilotent l'état d'envoi par `ref` : le contrat est repris tel quel.
defineExpose({
  setLoading: (v: boolean) => { enCours.value = v },
  setError: (m: string) => { erreur.value = m; enCours.value = false },
  setSuccess: () => { succes.value = true; enCours.value = false },
})
</script>

<template>
  <AfricansModale
    :model-value="isOpen"
    :titre="titre"
    icone="fa-solid fa-share-nodes"
    @update:model-value="!$event && fermer()"
  >
    <div v-if="succes" class="flex flex-col items-center gap-3 py-8 text-center">
      <font-awesome-icon icon="fa-solid fa-circle-check" class="text-4xl text-af-vert" />
      <p class="text-[16px]/[1.4] font-bold text-af-encre">{{ t('coquille.partage.succes_titre') }}</p>
      <p class="max-w-sm text-[14px]/[1.4] text-af-corps">{{ texteSucces }}</p>
    </div>

    <div v-else class="flex flex-col gap-5">
      <!-- L'appelante décrit ce qui est partagé : elle seule le connaît. -->
      <p class="text-[14px]/[1.5] text-af-corps"><slot /></p>

      <!-- Réseaux externes. Absents quand aucun texte de partage n'est fourni :
           une modale qui ne partage que sur le mur n'a rien à y mettre. -->
      <div v-if="reseaux.length" class="flex flex-col gap-3">
        <span class="text-[12px]/[1.4] font-bold tracking-wide text-af-atone uppercase">{{ t('coquille.partage.ailleurs') }}</span>
        <div class="flex flex-wrap gap-2">
          <button
            v-for="r in reseaux"
            :key="r.nom"
            type="button"
            class="inline-flex items-center gap-2 rounded-lg px-3.5 py-2.5 text-[14px]/[1.4] font-bold text-white transition hover:opacity-90"
            :class="r.couleur"
            @click="partagerReseau(r)"
          >
            <font-awesome-icon :icon="r.icon" />
            {{ r.nom }}
          </button>

          <button
            v-if="partageNatif"
            type="button"
            class="inline-flex items-center gap-2 rounded-lg border border-af-bordure px-3.5 py-2.5 text-[14px]/[1.4] font-bold text-af-corps transition hover:border-af-chocolat"
            @click="partagerAvecLeTelephone"
          >
            <font-awesome-icon icon="fa-solid fa-share-nodes" />
            Autres applications
          </button>

          <button
            type="button"
            class="inline-flex items-center gap-2 rounded-lg border border-af-bordure px-3.5 py-2.5 text-[14px]/[1.4] font-bold text-af-corps transition hover:border-af-chocolat"
            @click="copierLien"
          >
            <font-awesome-icon :icon="lienCopie ? 'fa-solid fa-check' : 'fa-solid fa-link'" />
            {{ lienCopie ? t('commun.etats.lien_copie') : t('commun.actions.copier_lien') }}
          </button>
        </div>
      </div>

      <!-- Invitation à se connecter, à la place de la légende. -->
      <p v-if="sansMur && erreur" role="alert" class="text-[12px]/[1.4] text-af-live">{{ erreur }}</p>

      <template v-if="!sansMur">
      <p v-if="!estConnecte" class="text-center text-[14px]/[1.4] text-af-corps">
        <i18n-t scope="global" keypath="coquille.partage.connexion_mur" tag="span">
          <template #lien>
            <NuxtLink to="/login" class="font-bold text-af-chocolat hover:underline">{{ t('coquille.partage.connectez_vous') }}</NuxtLink>
          </template>
        </i18n-t>
      </p>

      <div v-else class="flex flex-col gap-2">
        <label for="legende-partage" class="text-[14px]/[1.4] text-af-atone italic">
          {{ t('coquille.partage.legende') }}
        </label>
        <textarea
          id="legende-partage"
          v-model="legende"
          rows="4"
          :maxlength="MAX"
          :disabled="enCours"
          :placeholder="t('coquille.partage.legende_placeholder')"
          class="rounded-md border border-af-bordure bg-af-surface px-4 py-3 text-[14px]/[1.4] placeholder:text-af-atone-2 focus:border-af-chocolat focus:outline-none disabled:opacity-50"
        />
        <div class="flex items-start justify-between gap-3">
          <p v-if="erreur" role="alert" class="text-[12px]/[1.4] text-af-live">{{ erreur }}</p>
          <span v-else />
          <span class="shrink-0 text-[12px]/[1.4]" :class="restant < 0 ? 'text-af-live' : 'text-af-atone'">
            {{ restant }}
          </span>
        </div>
      </div>
      </template>
    </div>

    <template v-if="!succes && estConnecte && !sansMur" #actions>
      <button
        type="button"
        :disabled="enCours"
        class="text-base font-bold text-af-corps transition hover:opacity-70 disabled:opacity-50"
        @click="fermer"
      >
        {{ t('commun.actions.annuler') }}
      </button>
      <AfricansBouton
        :desactive="enCours"
        :tourne="enCours"
        :icone="enCours ? 'fa-solid fa-spinner' : 'fa-solid fa-share-nodes'"
        @click="soumettre"
      >
        {{ enCours ? t('coquille.partage.en_cours') : t('commun.actions.partager') }}
      </AfricansBouton>
    </template>
  </AfricansModale>
</template>
