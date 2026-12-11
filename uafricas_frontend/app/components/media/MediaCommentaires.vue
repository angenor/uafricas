<script setup lang="ts">
// Fil de commentaires d'un contenu média (FR-024).
// Liste PLATE et paginée : la spécification ne demande pas de fil de réponses,
// et aucun précédent du projet n'en propose. La suppression est réservée à
// l'auteur, le serveur refusant toute autre demande.

import {
  useMediaSocial,
  type CommentaireMediaAPI,
  type TypeMedia,
} from '~/composables/useMediaSocial'

const props = defineProps<{
  typeMedia: TypeMedia
  mediaId: string
  /** Fond sombre (bandeau de section) plutôt que clair (page de détail). */
  sombre?: boolean
}>()

const emit = defineEmits<{
  (e: 'require-login'): void
  (e: 'total', valeur: number): void
}>()

const { listerCommentaires, commenter, supprimerCommentaire, estConnecte } = useMediaSocial()
const { t } = useI18n()
const { formaterDate } = useFormatLocale()

const MAX = 2000
const commentaires = ref<CommentaireMediaAPI[]>([])
const total = ref(0)
const page = ref(1)
const totalPages = ref(1)
const chargement = ref(false)
const envoiEnCours = ref(false)
const nouveau = ref('')
const erreur = ref('')

const restant = computed(() => MAX - nouveau.value.length)
const resteAcharger = computed(() => page.value < totalPages.value)

const charger = async (numeroPage = 1) => {
  chargement.value = true
  const res = await listerCommentaires(props.typeMedia, props.mediaId, numeroPage)
  chargement.value = false
  if (!res) return

  // Page 1 = rechargement complet ; les suivantes s'ajoutent à la suite.
  commentaires.value = numeroPage === 1 ? res.commentaires : [...commentaires.value, ...res.commentaires]
  total.value = res.total
  page.value = res.page
  totalPages.value = res.total_pages
  emit('total', res.total)
}

const chargerSuite = () => {
  if (!resteAcharger.value || chargement.value) return
  charger(page.value + 1)
}

const envoyer = async () => {
  if (!estConnecte()) {
    emit('require-login')
    return
  }
  const contenu = nouveau.value.trim()
  if (!contenu) {
    erreur.value = t('media.commentaires.vide_erreur')
    return
  }
  if (contenu.length > MAX) {
    erreur.value = t('media.commentaires.trop_long', { max: MAX })
    return
  }

  erreur.value = ''
  envoiEnCours.value = true
  try {
    const cree = await commenter(props.typeMedia, props.mediaId, contenu)
    if (cree) {
      commentaires.value = [cree, ...commentaires.value]
      total.value += 1
      emit('total', total.value)
      nouveau.value = ''
    }
    else {
      erreur.value = t('media.commentaires.erreur_envoi')
    }
  }
  catch {
    erreur.value = t('media.commentaires.erreur_envoi')
  }
  envoiEnCours.value = false
}

const supprimer = async (commentaire: CommentaireMediaAPI) => {
  if (!commentaire.est_mien) return
  const ok = await supprimerCommentaire(commentaire.id)
  if (ok) {
    commentaires.value = commentaires.value.filter(c => c.id !== commentaire.id)
    total.value = Math.max(0, total.value - 1)
    emit('total', total.value)
  }
}

const nomAuteur = (c: CommentaireMediaAPI) =>
  `${c.auteur.prenom ?? ''} ${c.auteur.nom ?? ''}`.trim() || t('media.commentaires.membre')

const initiales = (c: CommentaireMediaAPI) =>
  ((c.auteur.prenom ?? '').charAt(0) + (c.auteur.nom ?? '').charAt(0)).toUpperCase() || '?'

const config = useRuntimeConfig()
const apiBase = config.public.apiBaseUrl as string
const photo = (c: CommentaireMediaAPI) => {
  const url = c.auteur.photo_url
  if (!url) return null
  return url.startsWith('http') ? url : `${apiBase}${url}`
}

const dateFormatee = (iso: string) =>
  formaterDate(iso, { day: 'numeric', month: 'short', year: 'numeric' })

// Recharge si le parent change de contenu sans démonter le composant.
watch(() => [props.typeMedia, props.mediaId], () => charger(1))
onMounted(() => charger(1))
</script>

<template>
  <section :class="sombre ? 'text-af-encre' : 'text-af-encre'">
    <h3 class="font-oswald text-lg font-bold mb-4">
      {{ t('commun.general.commentaires') }}
      <span :class="sombre ? 'text-af-encre/60' : 'text-af-corps'" class="font-normal">({{ total }})</span>
    </h3>

    <!-- Saisie -->
    <div v-if="estConnecte()" class="mb-6">
      <textarea
        v-model="nouveau"
        rows="3"
        :maxlength="MAX"
        :placeholder="t('media.commentaires.placeholder')"
        class="w-full px-3.5 py-2.5 rounded-lg text-sm resize-none focus:ring-2 focus:ring-af-vert focus:border-transparent"
        :class="sombre
          ? 'bg-af-fond border border-af-bordure text-af-encre placeholder-white/40'
          : 'bg-white border border-af-bordure text-af-encre'"
        :disabled="envoiEnCours"
      ></textarea>
      <div class="flex items-center justify-between mt-2">
        <p v-if="erreur" class="text-sm text-af-live">{{ erreur }}</p>
        <span v-else></span>
        <div class="flex items-center gap-3">
          <span class="text-xs" :class="restant < 0 ? 'text-af-live' : (sombre ? 'text-af-encre/50' : 'text-af-corps')">
            {{ restant }}
          </span>
          <button
            type="button"
            class="px-4 py-2 text-sm font-medium text-af-encre bg-af-vert rounded-lg hover:bg-af-vert/90 transition-colors cursor-pointer disabled:opacity-60 inline-flex items-center gap-2"
            :disabled="envoiEnCours"
            @click="envoyer"
          >
            <font-awesome-icon v-if="envoiEnCours" :icon="['fas', 'spinner']" class="w-4 h-4 animate-spin" />
            <font-awesome-icon v-else :icon="['fas', 'paper-plane']" class="w-4 h-4" />
            {{ t('commun.actions.publier') }}
          </button>
        </div>
      </div>
    </div>

    <p v-else class="mb-6 text-sm" :class="sombre ? 'text-af-encre/70' : 'text-af-atone'">
      <i18n-t keypath="media.commentaires.connexion" scope="global">
        <template #lien><NuxtLink to="/login" class="text-af-vert font-medium hover:underline">{{ t('media.commentaires.connectez_vous') }}</NuxtLink></template>
      </i18n-t>
    </p>

    <!-- Liste -->
    <p
      v-if="!chargement && commentaires.length === 0"
      class="text-sm py-6 text-center"
      :class="sombre ? 'text-af-encre/60' : 'text-af-atone'"
    >
      {{ t('media.commentaires.aucun') }}
    </p>

    <ul v-else class="space-y-4">
      <li
        v-for="commentaire in commentaires"
        :key="commentaire.id"
        class="flex gap-3 rounded-xl p-4"
        :class="sombre ? 'bg-af-fond' : 'bg-af-fond'"
      >
        <div class="shrink-0">
          <img
            v-if="photo(commentaire)"
            :src="photo(commentaire)!"
            :alt="nomAuteur(commentaire)"
            class="w-10 h-10 rounded-full object-cover"
          >
          <div
            v-else
            class="w-10 h-10 rounded-full bg-linear-to-br from-af-chocolat to-af-chocolat flex items-center justify-center text-af-encre font-bold text-xs"
          >
            {{ initiales(commentaire) }}
          </div>
        </div>

        <div class="min-w-0 flex-1">
          <div class="flex items-center gap-2 flex-wrap">
            <span class="font-semibold text-sm">{{ nomAuteur(commentaire) }}</span>
            <span class="text-xs" :class="sombre ? 'text-af-encre/50' : 'text-af-corps'">
              {{ dateFormatee(commentaire.created_at) }}
            </span>
            <button
              v-if="commentaire.est_mien"
              type="button"
              class="ms-auto text-xs text-af-live hover:underline cursor-pointer"
              @click="supprimer(commentaire)"
            >
              {{ t('commun.actions.supprimer') }}
            </button>
          </div>
          <p class="text-sm mt-1 whitespace-pre-line" :class="sombre ? 'text-af-encre/85' : 'text-af-corps'">
            {{ commentaire.contenu }}
          </p>
        </div>
      </li>
    </ul>

    <button
      v-if="resteAcharger"
      type="button"
      class="mt-4 w-full py-2.5 text-sm font-medium rounded-lg transition-colors cursor-pointer disabled:opacity-60"
      :class="sombre
        ? 'bg-af-fond text-af-encre hover:bg-af-bordure'
        : 'bg-af-fond text-af-corps hover:bg-af-bordure'"
      :disabled="chargement"
      @click="chargerSuite"
    >
      {{ chargement ? t('commun.etats.chargement') : t('media.commentaires.afficher_plus') }}

    </button>
  </section>
</template>
