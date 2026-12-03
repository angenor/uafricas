<script setup lang="ts">
/**
 * Fiche d'une Fresque d'Afrique (feature 019) : programmation (avant
 * l'ouverture seulement, silhouette rasterisée de nouveau à chaque
 * enregistrement), cycle de vie, aperçu de l'état courant et effacement d'une
 * zone dégradée.
 */
import { dateLisibleDirect, messageErreurDirect } from '~/composables/useAdminDirect'
import {
  CLASSES_ETAT_EVENEMENT,
  LIBELLES_ETAT_EVENEMENT,
  finDeFresque,
  formDepuisFresqueSaisie,
  fresqueSaisieVide,
  saisieDepuisFresque,
  verifierFresqueSaisie,
  type FresqueAdminAPI,
} from '~/composables/useAdminJeuEvenements'

definePageMeta({ layout: 'admin', middleware: ['admin'] })

const route = useRoute()
const id = computed(() => String(route.params.id))

const api = useAdminJeuEvenements()

const fresque = ref<FresqueAdminAPI | null>(null)
const saisie = ref(fresqueSaisieVide())
/** Le formulaire est remonté à chaque rechargement (aperçu recalculé). */
const versionSaisie = ref(0)
const chargement = ref(true)
const enCours = ref(false)
const erreur = ref('')
const message = ref('')

const maintenant = ref(Date.now())
let minuterie: ReturnType<typeof setInterval> | null = null

const ouverte = computed(() => !!fresque.value && new Date(fresque.value.debut_at).getTime() <= maintenant.value)
const verrouille = computed(() => !fresque.value || fresque.value.etat === 'annulee' || ouverte.value)

const phase = computed(() => {
  const f = fresque.value
  if (!f) return ''
  if (f.etat === 'annulee') return 'Annulée'
  if (f.etat === 'brouillon') return ouverte.value ? 'Brouillon jamais publié' : 'À programmer'
  if (!ouverte.value) return 'À venir'
  if (maintenant.value < finDeFresque(f).getTime()) return 'Ouverte'
  return 'Terminée'
})

const notifier = (texte: string) => {
  message.value = texte
  setTimeout(() => { if (message.value === texte) message.value = '' }, 5000)
}

const remplir = (f: FresqueAdminAPI | null | undefined) => {
  if (!f) return
  fresque.value = f
  saisie.value = saisieDepuisFresque(f)
  versionSaisie.value++
}

const executer = async (action: () => Promise<FresqueAdminAPI | null | undefined>, succes: string, defaut?: string) => {
  enCours.value = true
  erreur.value = ''
  try {
    remplir(await action())
    notifier(succes)
  }
  catch (e) {
    erreur.value = messageErreurDirect(e, defaut)
  }
  finally {
    enCours.value = false
  }
}

const enregistrer = () => {
  const invalide = verifierFresqueSaisie(saisie.value)
  if (invalide) {
    erreur.value = invalide
    return
  }
  executer(() => api.modifierFresque(id.value, formDepuisFresqueSaisie(saisie.value)), 'Fresque enregistrée.', 'La fresque n\'a pas pu être enregistrée.')
}

const publier = () => {
  if (!confirm('Publier cette fresque ? Elle sera annoncée aux membres et s\'ouvrira à la date prévue.')) return
  executer(() => api.publierFresque(id.value), 'Fresque publiée.')
}

const annuler = () => {
  if (!confirm('Annuler cette fresque ? Elle ne s\'ouvrira pas ; ce choix est définitif.')) return
  executer(() => api.annulerFresque(id.value), 'Fresque annulée.')
}

/** Après un effacement, les compteurs de la fiche changent. */
const rafraichirCompteurs = async () => {
  try {
    const f = await api.obtenirFresque(id.value)
    if (f && fresque.value) fresque.value = { ...fresque.value, poses: f.poses, participants: f.participants }
  }
  catch { /* compteurs indicatifs */ }
}

onMounted(async () => {
  minuterie = setInterval(() => { maintenant.value = Date.now() }, 15_000)
  try {
    remplir(await api.obtenirFresque(id.value))
  }
  catch (e) {
    erreur.value = messageErreurDirect(e, 'Fresque introuvable.')
  }
  finally {
    chargement.value = false
  }
})

onBeforeUnmount(() => {
  if (minuterie) clearInterval(minuterie)
})
</script>

<template>
  <div>
    <AdminPageHeader
      :titre="fresque?.titre ?? 'Fresque d\'Afrique'"
      :sous-titre="fresque ? `${fresque.largeur} × ${fresque.hauteur} cases · ouverture ${dateLisibleDirect(fresque.debut_at)}` : 'Fresques d\'Afrique'"
    >
      <template #actions>
        <NuxtLink v-if="fresque && fresque.etat === 'publiee'" :to="`/activites/fresques/${fresque.id}`" target="_blank" class="btn btn-ghost btn-sm">
          <font-awesome-icon icon="arrow-up-right-from-square" class="mr-1" /> Page publique
        </NuxtLink>
        <NuxtLink to="/admin/activites/fresques" class="btn btn-ghost btn-sm">Retour à la liste</NuxtLink>
      </template>
    </AdminPageHeader>

    <div v-if="message" class="alert alert-success mb-4 text-sm">{{ message }}</div>
    <div v-if="erreur" class="alert alert-error mb-4 text-sm" role="alert">{{ erreur }}</div>
    <div v-if="chargement" class="skeleton h-64 w-full" />

    <template v-else-if="fresque">
      <!-- Cycle de vie -->
      <div class="card mb-6 bg-base-100 shadow-sm">
        <div class="card-body flex-row flex-wrap items-center gap-3">
          <span class="badge" :class="CLASSES_ETAT_EVENEMENT[fresque.etat]">{{ LIBELLES_ETAT_EVENEMENT[fresque.etat] }}</span>
          <span class="badge badge-outline">{{ phase }}</span>
          <span class="text-sm text-base-content/70">
            {{ dateLisibleDirect(fresque.debut_at) }} → {{ dateLisibleDirect(finDeFresque(fresque)) }}
            · un pixel toutes les {{ fresque.delai_pose_s }} s
            · {{ fresque.poses }} pose{{ fresque.poses > 1 ? 's' : '' }}, {{ fresque.participants }} participant{{ fresque.participants > 1 ? 's' : '' }}
          </span>
          <div class="ml-auto flex flex-wrap gap-2">
            <button v-if="fresque.etat === 'brouillon' && !ouverte" type="button" class="btn btn-success btn-sm" :disabled="enCours" @click="publier">Publier</button>
            <button v-if="fresque.etat !== 'annulee' && !ouverte" type="button" class="btn btn-outline btn-error btn-sm" :disabled="enCours" @click="annuler">Annuler la fresque</button>
          </div>
        </div>
      </div>

      <!-- Avant l'ouverture : la fiche se modifie (la silhouette est recalculée). -->
      <form v-if="!verrouille" class="card mb-6 bg-base-100 shadow-sm" @submit.prevent="enregistrer">
        <fieldset class="card-body gap-4" :disabled="enCours">
          <h2 class="card-title text-base">Programmation</h2>
          <AdminJeuFormulaireFresque :key="versionSaisie" v-model="saisie" />
          <div class="flex justify-end">
            <button type="submit" class="btn btn-primary btn-sm" :disabled="!saisie.masque">Enregistrer</button>
          </div>
        </fieldset>
      </form>

      <!-- L'aperçu vient de la route publique : il n'existe qu'une fois la fresque publiée. -->
      <AdminJeuApercuFresque v-if="fresque.etat !== 'brouillon'" :fresque-id="fresque.id" @efface="rafraichirCompteurs" />
      <p v-else-if="verrouille" class="text-sm text-base-content/60">
        Ce brouillon n'a jamais été publié : il n'a pas d'image.
      </p>
      <p v-else class="text-sm text-base-content/60">
        L'aperçu de la fresque et l'effacement de zones seront disponibles une fois la fresque publiée.
      </p>
    </template>
  </div>
</template>
