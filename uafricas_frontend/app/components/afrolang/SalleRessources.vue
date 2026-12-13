<script setup lang="ts">
// Ressources d'une salle publique (US6)
// Tailwind v4 pur : accepte fichiers (admin/modérateur attitré) ou liens (tout membre, modérés)
import type { RessourceSalleAPI } from '~/composables/useAfrolang'

interface Props {
  salleId: string
  estModerateurAttitre?: boolean
}

const props = defineProps<Props>()

const {
  listerRessources,
  uploaderRessourceFichier,
  soumettreLienExterne,
  supprimerRessource,
} = useAfrolang()
const userStore = useUserStore()
const { t } = useI18n()

const ressources = ref<RessourceSalleAPI[]>([])
const chargement = ref(false)

const modaleOuvert = ref<'aucun' | 'fichier' | 'lien'>('aucun')
const formTitre = ref('')
const formDescription = ref('')
const formUrl = ref('')
const fichierSelectionne = ref<File | null>(null)
const envoiEnCours = ref(false)
const messageErreur = ref<string | null>(null)

const recharger = async () => {
  chargement.value = true
  ressources.value = await listerRessources(props.salleId)
  chargement.value = false
}

const reinitialiserForm = () => {
  formTitre.value = ''
  formDescription.value = ''
  formUrl.value = ''
  fichierSelectionne.value = null
  messageErreur.value = null
}

const ouvrirModale = (type: 'fichier' | 'lien') => {
  reinitialiserForm()
  modaleOuvert.value = type
}

const fermerModale = () => {
  modaleOuvert.value = 'aucun'
  reinitialiserForm()
}

const envoyerFichier = async () => {
  if (!fichierSelectionne.value || !formTitre.value.trim()) {
    messageErreur.value = t('afrolang.salle_ressources.titre_fichier_requis')
    return
  }
  envoiEnCours.value = true
  const res = await uploaderRessourceFichier(
    props.salleId,
    fichierSelectionne.value,
    formTitre.value.trim(),
    formDescription.value.trim() || undefined,
  )
  envoiEnCours.value = false
  if (res) {
    fermerModale()
    await recharger()
  }
  else {
    messageErreur.value = t('afrolang.salle_ressources.echec_envoi')
  }
}

const envoyerLien = async () => {
  const url = formUrl.value.trim()
  if (!formTitre.value.trim() || !url) {
    messageErreur.value = t('afrolang.salle_ressources.titre_url_requis')
    return
  }
  envoiEnCours.value = true
  const res = await soumettreLienExterne(
    props.salleId,
    formTitre.value.trim(),
    url,
    formDescription.value.trim() || undefined,
  )
  envoiEnCours.value = false
  if (res) {
    fermerModale()
    await recharger()
  }
  else {
    messageErreur.value = t('afrolang.salle_ressources.echec_soumission')
  }
}

const supprimer = async (id: string) => {
  if (!confirm(t('afrolang.salle_ressources.confirmer_suppression'))) return
  const ok = await supprimerRessource(id)
  if (ok) await recharger()
}

const libelleEtat = (etat: string) => {
  switch (etat) {
    case 'publiee': return t('afrolang.salle_ressources.etats.publiee')
    case 'en_attente_validation': return t('afrolang.salle_ressources.etats.en_attente_validation')
    case 'refusee': return t('afrolang.salle_ressources.etats.refusee')
    default: return etat
  }
}

const classEtat = (etat: string) => {
  switch (etat) {
    case 'publiee': return 'bg-af-vert/10 text-af-vert'
    case 'en_attente_validation': return 'bg-af-or/15 text-af-chocolat'
    case 'refusee': return 'bg-af-faux/10 text-af-faux'
    default: return 'bg-af-fond text-af-corps'
  }
}

const onFichier = (event: Event) => {
  const input = event.target as HTMLInputElement
  fichierSelectionne.value = input.files?.[0] ?? null
}

const peutSupprimer = (r: RessourceSalleAPI): boolean => {
  const uid = userStore.user?.id
  return !!uid && (uid === r.ajoute_par || props.estModerateurAttitre === true)
}

onMounted(recharger)
watch(() => props.salleId, recharger)
</script>

<template>
  <section class="rounded-lg border border-af-bordure bg-af-surface">
    <header class="flex items-center justify-between border-b border-af-bordure px-4 py-3">
      <h3 class="text-sm font-semibold text-af-encre">{{ $t('afrolang.salle_ressources.titre') }}</h3>
      <div class="flex gap-2">
        <button
          v-if="estModerateurAttitre"
          type="button"
          class="rounded-md bg-custom-chocolat px-3 py-1.5 text-xs font-medium text-white hover:bg-af-chocolat"
          @click="ouvrirModale('fichier')"
        >
          {{ $t('afrolang.salle_ressources.ajouter_fichier') }}
        </button>
        <button
          type="button"
          class="rounded-md border border-af-bordure bg-af-surface px-3 py-1.5 text-xs font-medium text-af-corps hover:bg-af-fond"
          @click="ouvrirModale('lien')"
        >
          {{ $t('afrolang.salle_ressources.ajouter_lien') }}
        </button>
      </div>
    </header>

    <div class="p-4 space-y-3">
      <p v-if="chargement" class="text-center text-sm text-af-atone">{{ $t('commun.etats.chargement') }}</p>
      <p v-else-if="ressources.length === 0" class="text-center text-sm text-af-atone">
        {{ $t('afrolang.salle_ressources.aucune') }}
      </p>
      <ul v-else class="space-y-2">
        <li
          v-for="r in ressources"
          :key="r.id"
          class="flex items-center justify-between gap-3 rounded-md border border-af-bordure p-3"
        >
          <div class="flex-1 min-w-0">
            <div class="flex items-center gap-2">
              <span :class="['rounded px-2 py-0.5 text-xs font-medium', classEtat(r.etat)]">
                {{ libelleEtat(r.etat) }}
              </span>
              <span class="text-xs text-af-atone">
                {{ r.type_ressource === 'fichier' ? $t('afrolang.salle_ressources.fichier') : $t('commun.general.lien') }}
              </span>
            </div>
            <p class="mt-1 truncate text-sm font-medium text-af-encre">{{ r.titre }}</p>
            <p v-if="r.description" class="text-xs text-af-atone line-clamp-2">
              {{ r.description }}
            </p>
            <p v-if="r.auteur_nom" class="text-xs text-af-atone mt-1">
              {{ $t('afrolang.salle_ressources.ajoute_par', { nom: `${r.auteur_prenom} ${r.auteur_nom}` }) }}
            </p>
          </div>
          <div class="flex items-center gap-2">
            <a
              v-if="r.etat === 'publiee' && r.fichier_url"
              :href="r.fichier_url"
              target="_blank"
              rel="noopener"
              class="rounded-md border border-af-bordure px-3 py-1.5 text-xs font-medium text-af-corps hover:bg-af-fond"
            >
              {{ $t('commun.actions.telecharger') }}
            </a>
            <a
              v-else-if="r.etat === 'publiee' && r.lien_url"
              :href="r.lien_url"
              target="_blank"
              rel="noopener"
              class="rounded-md border border-af-bordure px-3 py-1.5 text-xs font-medium text-af-corps hover:bg-af-fond"
            >
              {{ $t('commun.actions.ouvrir') }}
            </a>
            <button
              v-if="peutSupprimer(r)"
              type="button"
              class="rounded-md border border-af-faux/30 px-3 py-1.5 text-xs font-medium text-af-faux hover:bg-af-faux/10"
              @click="supprimer(r.id)"
            >
              {{ $t('commun.actions.supprimer') }}
            </button>
          </div>
        </li>
      </ul>
    </div>

    <!-- Modale ajout -->
    <Teleport to="body">
      <div
        v-if="modaleOuvert !== 'aucun'"
        class="fixed inset-0 z-50 flex items-center justify-center bg-black/50 px-4"
        @click.self="fermerModale"
      >
        <div class="w-full max-w-lg rounded-lg bg-af-surface p-6 space-y-4">
          <h4 class="text-lg font-semibold text-af-encre">
            {{ modaleOuvert === 'fichier' ? $t('afrolang.salle_ressources.modale_fichier') : $t('afrolang.salle_ressources.modale_lien') }}
          </h4>
          <p v-if="modaleOuvert === 'lien'" class="text-xs text-af-chocolat">
            {{ $t('afrolang.salle_ressources.lien_validation') }}
          </p>

          <div class="space-y-3">
            <label class="block">
              <span class="text-sm font-medium text-af-corps">{{ $t('commun.general.titre') }}</span>
              <input
                v-model="formTitre"
                type="text"
                class="mt-1 w-full rounded-md border border-af-bordure px-3 py-2 text-sm focus:border-custom-chocolat focus:outline-none"
              />
            </label>
            <label class="block">
              <span class="text-sm font-medium text-af-corps">{{ $t('afrolang.ressource_form.description') }}</span>
              <textarea
                v-model="formDescription"
                rows="2"
                class="mt-1 w-full rounded-md border border-af-bordure px-3 py-2 text-sm focus:border-custom-chocolat focus:outline-none"
              />
            </label>
            <label v-if="modaleOuvert === 'fichier'" class="block">
              <span class="text-sm font-medium text-af-corps">{{ $t('afrolang.salle_ressources.fichier_aide') }}</span>
              <input
                type="file"
                accept=".pdf,.png,.jpg,.jpeg,.mp3,.mp4,.webm,.ogg,.wav"
                class="mt-1 w-full text-sm"
                @change="onFichier"
              />
            </label>
            <label v-if="modaleOuvert === 'lien'" class="block">
              <span class="text-sm font-medium text-af-corps">URL</span>
              <input
                v-model="formUrl"
                type="url"
                placeholder="https://..."
                class="mt-1 w-full rounded-md border border-af-bordure px-3 py-2 text-sm focus:border-custom-chocolat focus:outline-none"
              />
            </label>
          </div>

          <p v-if="messageErreur" class="text-sm text-af-faux">{{ messageErreur }}</p>

          <div class="flex justify-end gap-2">
            <button
              type="button"
              class="rounded-md border border-af-bordure bg-af-surface px-4 py-2 text-sm font-medium text-af-corps hover:bg-af-fond"
              @click="fermerModale"
            >
              {{ $t('commun.actions.annuler') }}
            </button>
            <button
              type="button"
              :disabled="envoiEnCours"
              class="rounded-md bg-custom-chocolat px-4 py-2 text-sm font-medium text-white hover:bg-af-chocolat disabled:opacity-50"
              @click="modaleOuvert === 'fichier' ? envoyerFichier() : envoyerLien()"
            >
              {{ $t('commun.actions.envoyer') }}
            </button>
          </div>
        </div>
      </div>
    </Teleport>
  </section>
</template>
