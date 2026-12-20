<script setup lang="ts">
import type {
  BiblioHumaineAPI,
  CommentaireBiblioAPI,
  RecommandationBiblioAPI,
} from '~/composables/useBibliothequeHumaine'
import { useUserStore } from '~/stores/user'

const props = defineProps<{
  biblio: BiblioHumaineAPI
  /** Membre connecté, hors son propre profil */
  peutInteragir: boolean
}>()

const {
  reagirBiblio,
  listerCommentairesBiblio,
  ajouterCommentaireBiblio,
  supprimerCommentaireBiblio,
  recommanderBiblio,
  retirerRecommandationBiblio,
  listerRecommandationsBiblio,
} = useBibliothequeHumaine()

const userStore = useUserStore()
const { t } = useI18n()
const { formaterDate } = useFormatLocale()
const config = useRuntimeConfig()
const apiBase = config.public.apiBaseUrl as string

const photo = (url: string | null) => {
  if (!url) return null
  return url.startsWith('http') ? url : `${apiBase}${url}`
}

const formatDate = (iso: string) =>
  formaterDate(iso, { day: 'numeric', month: 'long', year: 'numeric' })

const initiales = (prenom: string, nom: string) =>
  `${prenom[0] ?? ''}${nom[0] ?? ''}`.toUpperCase()

// ── État local des compteurs / état perso (amorcé depuis la biblio) ──────────
const nombreLikes = ref(props.biblio.nombreLikes ?? 0)
const nombreDislikes = ref(props.biblio.nombreDislikes ?? 0)
const nombreRecommandations = ref(props.biblio.nombreRecommandations ?? 0)
const maReaction = ref<'like' | 'dislike' | null>(props.biblio.maReaction ?? null)
const aRecommande = ref(props.biblio.aRecommande ?? false)
const reactionEnCours = ref(false)

// ── Réactions ────────────────────────────────────────────────────────────────
const reagir = async (type: 'like' | 'dislike') => {
  if (!props.peutInteragir || reactionEnCours.value) return
  reactionEnCours.value = true
  const res = await reagirBiblio(props.biblio.userId, type)
  if (res) {
    nombreLikes.value = res.nombreLikes
    nombreDislikes.value = res.nombreDislikes
    maReaction.value = res.maReaction
  }
  reactionEnCours.value = false
}

// ── Recommandation ─────────────────────────────────────────────────────────
const afficherModalReco = ref(false)
const messageReco = ref('')
const recoEnCours = ref(false)

const ouvrirRecommandation = () => {
  messageReco.value = ''
  afficherModalReco.value = true
}

const soumettreRecommandation = async () => {
  recoEnCours.value = true
  const res = await recommanderBiblio(props.biblio.userId, messageReco.value.trim() || undefined)
  if (res) {
    nombreRecommandations.value = res.nombreRecommandations
    aRecommande.value = res.aRecommande
    afficherModalReco.value = false
    await chargerRecommandations()
  }
  recoEnCours.value = false
}

const retirerRecommandation = async () => {
  recoEnCours.value = true
  const res = await retirerRecommandationBiblio(props.biblio.userId)
  if (res) {
    nombreRecommandations.value = res.nombreRecommandations
    aRecommande.value = res.aRecommande
    await chargerRecommandations()
  }
  recoEnCours.value = false
}

// ── Commentaires ─────────────────────────────────────────────────────────────
const commentaires = ref<CommentaireBiblioAPI[]>([])
const nouveauCommentaire = ref('')
const commentaireEnCours = ref(false)

const chargerCommentaires = async () => {
  commentaires.value = await listerCommentairesBiblio(props.biblio.userId)
}

const envoyerCommentaire = async () => {
  const contenu = nouveauCommentaire.value.trim()
  if (!contenu || commentaireEnCours.value) return
  commentaireEnCours.value = true
  const res = await ajouterCommentaireBiblio(props.biblio.userId, contenu)
  if (res) {
    commentaires.value = [res, ...commentaires.value]
    nouveauCommentaire.value = ''
  }
  commentaireEnCours.value = false
}

const supprimerCommentaire = async (id: string) => {
  const ok = await supprimerCommentaireBiblio(props.biblio.userId, id)
  if (ok) commentaires.value = commentaires.value.filter(c => c.id !== id)
}

// ── Recommandations (témoignages) ────────────────────────────────────────────
const recommandations = ref<RecommandationBiblioAPI[]>([])
const chargerRecommandations = async () => {
  recommandations.value = await listerRecommandationsBiblio(props.biblio.userId)
}

onMounted(() => {
  chargerCommentaires()
  chargerRecommandations()
})
</script>

<template>
  <div class="space-y-8">
    <!-- Barre d'actions : aimer / ne pas aimer / recommander -->
    <div class="flex flex-wrap items-center gap-3 pt-2 border-t border-af-bordure">
      <button
        type="button"
        :disabled="!peutInteragir || reactionEnCours"
        class="inline-flex items-center gap-2 px-4 py-2 text-sm font-semibold rounded-lg border transition disabled:opacity-60 disabled:cursor-not-allowed"
        :class="maReaction === 'like'
          ? 'bg-custom-green text-white border-custom-green'
          : 'border-af-bordure text-af-corps hover:border-custom-green hover:text-custom-green'"
        @click="reagir('like')"
      >
        <font-awesome-icon icon="fa-solid fa-thumbs-up" />
        {{ t('commun.actions.aimer') }}
        <span class="tabular-nums">{{ nombreLikes }}</span>
      </button>

      <button
        type="button"
        :disabled="!peutInteragir || reactionEnCours"
        class="inline-flex items-center gap-2 px-4 py-2 text-sm font-semibold rounded-lg border transition disabled:opacity-60 disabled:cursor-not-allowed"
        :class="maReaction === 'dislike'
          ? 'bg-af-encre text-white border-af-encre'
          : 'border-af-bordure text-af-corps hover:border-af-atone hover:text-af-encre'"
        @click="reagir('dislike')"
      >
        <font-awesome-icon icon="fa-solid fa-thumbs-down" />
        {{ t('bibliotheque.interactions.ne_pas_aimer') }}
        <span class="tabular-nums">{{ nombreDislikes }}</span>
      </button>

      <button
        v-if="!aRecommande"
        type="button"
        :disabled="!peutInteragir || recoEnCours"
        class="inline-flex items-center gap-2 px-4 py-2 text-sm font-semibold rounded-lg border border-custom-chocolat text-custom-chocolat hover:bg-custom-chocolat hover:text-white transition disabled:opacity-60 disabled:cursor-not-allowed"
        @click="ouvrirRecommandation"
      >
        <font-awesome-icon icon="fa-solid fa-award" />
        {{ t('bibliotheque.interactions.recommander') }}
        <span class="tabular-nums">{{ nombreRecommandations }}</span>
      </button>
      <button
        v-else
        type="button"
        :disabled="recoEnCours"
        class="inline-flex items-center gap-2 px-4 py-2 text-sm font-semibold rounded-lg bg-custom-chocolat text-white border border-custom-chocolat transition disabled:opacity-60"
        @click="retirerRecommandation"
      >
        <font-awesome-icon icon="fa-solid fa-award" />
        {{ t('bibliotheque.interactions.recommande') }}
        <span class="tabular-nums">{{ nombreRecommandations }}</span>
      </button>
    </div>

    <p v-if="!peutInteragir" class="text-xs text-af-atone -mt-4">
      {{ t('bibliotheque.interactions.connexion') }}
    </p>

    <!-- Recommandations (témoignages) -->
    <div v-if="recommandations.length > 0">
      <h3 class="text-sm font-semibold text-af-atone uppercase tracking-wide mb-3 flex items-center gap-2">
        <font-awesome-icon icon="fa-solid fa-award" class="text-custom-chocolat" />
        {{ t('bibliotheque.interactions.recommandations', { n: recommandations.length }) }}
      </h3>
      <div class="space-y-3">
        <div
          v-for="r in recommandations"
          :key="r.id"
          class="flex gap-3 p-4 rounded-lg bg-custom-chocolat/5 border border-custom-chocolat/10"
        >
          <NuxtLink :to="`/profil/${r.auteurId}`" class="shrink-0">
            <img
              v-if="photo(r.auteurPhotoUrl)"
              :src="photo(r.auteurPhotoUrl)!"
              :alt="r.auteurPrenom + ' ' + r.auteurNom"
              class="w-10 h-10 rounded-full object-cover"
            />
            <div
              v-else
              class="w-10 h-10 rounded-full bg-custom-chocolat text-white flex items-center justify-center text-xs font-bold"
            >
              {{ initiales(r.auteurPrenom, r.auteurNom) }}
            </div>
          </NuxtLink>
          <div class="min-w-0">
            <NuxtLink
              :to="`/profil/${r.auteurId}`"
              class="text-sm font-semibold text-af-encre hover:text-custom-chocolat"
            >
              {{ r.auteurPrenom }} {{ r.auteurNom }} <AfricansPointIdentification :membre="r.auteurId" />
            </NuxtLink>
            <span v-if="r.auteurFonction" class="text-xs text-af-atone"> · {{ r.auteurFonction }}</span>
            <p v-if="r.message" class="text-sm text-af-corps mt-1 whitespace-pre-line italic">« {{ r.message }} »</p>
            <p class="text-xs text-af-atone mt-1">{{ formatDate(r.createdAt) }}</p>
          </div>
        </div>
      </div>
    </div>

    <!-- Commentaires -->
    <div>
      <h3 class="text-sm font-semibold text-af-atone uppercase tracking-wide mb-3 flex items-center gap-2">
        <font-awesome-icon icon="fa-solid fa-comment" class="text-custom-chocolat" />
        {{ t('bibliotheque.interactions.commentaires', { n: commentaires.length }) }}
      </h3>

      <!-- Formulaire -->
      <div v-if="peutInteragir" class="mb-5">
        <textarea
          v-model="nouveauCommentaire"
          rows="3"
          maxlength="2000"
          :placeholder="t('bibliotheque.interactions.commentaire_placeholder')"
          class="w-full rounded-lg border border-af-bordure px-4 py-2.5 text-sm text-af-corps focus:outline-none focus:border-custom-chocolat focus:ring-1 focus:ring-custom-chocolat resize-none"
        ></textarea>
        <div class="flex items-center justify-between mt-2">
          <span class="text-xs text-af-atone">{{ nouveauCommentaire.length }}/2000</span>
          <button
            type="button"
            :disabled="!nouveauCommentaire.trim() || commentaireEnCours"
            class="inline-flex items-center gap-2 px-4 py-2 text-sm font-semibold rounded-lg bg-custom-chocolat text-white hover:shadow-md transition disabled:opacity-50 disabled:cursor-not-allowed"
            @click="envoyerCommentaire"
          >
            <font-awesome-icon :icon="commentaireEnCours ? 'fa-solid fa-spinner' : 'fa-solid fa-paper-plane'" :class="{ 'animate-spin': commentaireEnCours }" />
            {{ t('commun.actions.publier') }}
          </button>
        </div>
      </div>

      <!-- Liste -->
      <div v-if="commentaires.length > 0" class="space-y-3">
        <div
          v-for="c in commentaires"
          :key="c.id"
          class="flex gap-3 p-4 rounded-lg bg-af-fond border border-af-bordure"
        >
          <NuxtLink :to="`/profil/${c.auteurId}`" class="shrink-0">
            <img
              v-if="photo(c.auteurPhotoUrl)"
              :src="photo(c.auteurPhotoUrl)!"
              :alt="c.auteurPrenom + ' ' + c.auteurNom"
              class="w-10 h-10 rounded-full object-cover"
            />
            <div
              v-else
              class="w-10 h-10 rounded-full bg-af-atone text-white flex items-center justify-center text-xs font-bold"
            >
              {{ initiales(c.auteurPrenom, c.auteurNom) }}
            </div>
          </NuxtLink>
          <div class="min-w-0 flex-1">
            <div class="flex items-center justify-between gap-2">
              <NuxtLink
                :to="`/profil/${c.auteurId}`"
                class="text-sm font-semibold text-af-encre hover:text-custom-chocolat"
              >
                {{ c.auteurPrenom }} {{ c.auteurNom }} <AfricansPointIdentification :membre="c.auteurId" />
              </NuxtLink>
              <button
                v-if="c.auteurId === userStore.user?.id"
                type="button"
                class="text-xs text-af-atone-2 hover:text-af-faux transition"
                :title="t('commun.actions.supprimer')"
                @click="supprimerCommentaire(c.id)"
              >
                <font-awesome-icon icon="fa-solid fa-trash" />
              </button>
            </div>
            <p class="text-sm text-af-corps mt-1 whitespace-pre-line">{{ c.contenu }}</p>
            <p class="text-xs text-af-atone mt-1">{{ formatDate(c.createdAt) }}</p>
          </div>
        </div>
      </div>
      <p v-else class="text-sm text-af-atone">{{ t('bibliotheque.interactions.aucun_commentaire') }}</p>
    </div>

    <!-- Modale de recommandation -->
    <Teleport to="body">
      <Transition
        enter-active-class="transition duration-200 ease-out"
        enter-from-class="opacity-0"
        enter-to-class="opacity-100"
        leave-active-class="transition duration-150 ease-in"
        leave-from-class="opacity-100"
        leave-to-class="opacity-0"
      >
        <div
          v-if="afficherModalReco"
          class="fixed inset-0 z-[90] flex items-center justify-center p-4"
          @click.self="afficherModalReco = false"
        >
          <div class="absolute inset-0 bg-black/50"></div>
          <div class="relative bg-af-surface rounded-lg shadow-md w-full max-w-md p-6">
            <h3 class="text-lg font-semibold text-af-encre flex items-center gap-2 mb-1">
              <font-awesome-icon icon="fa-solid fa-award" class="text-custom-chocolat" />
              {{ t('bibliotheque.interactions.recommander_nom', { nom: `${biblio.prenom} ${biblio.nom}` }) }}
            </h3>
            <p class="text-sm text-af-atone mb-4">
              {{ t('bibliotheque.interactions.temoignage_aide') }}
            </p>
            <textarea
              v-model="messageReco"
              rows="4"
              maxlength="1000"
              :placeholder="t('bibliotheque.interactions.temoignage_placeholder')"
              class="w-full rounded-lg border border-af-bordure px-4 py-2.5 text-sm text-af-corps focus:outline-none focus:border-custom-chocolat focus:ring-1 focus:ring-custom-chocolat resize-none"
            ></textarea>
            <span class="text-xs text-af-atone">{{ messageReco.length }}/1000</span>
            <div class="flex items-center justify-end gap-3 mt-4">
              <button
                type="button"
                class="px-4 py-2 text-sm font-medium text-af-atone hover:text-af-corps"
                @click="afficherModalReco = false"
              >
                {{ t('commun.actions.annuler') }}
              </button>
              <button
                type="button"
                :disabled="recoEnCours"
                class="inline-flex items-center gap-2 px-5 py-2 text-sm font-semibold rounded-lg bg-custom-chocolat text-white hover:shadow-md transition disabled:opacity-50"
                @click="soumettreRecommandation"
              >
                <font-awesome-icon :icon="recoEnCours ? 'fa-solid fa-spinner' : 'fa-solid fa-check'" :class="{ 'animate-spin': recoEnCours }" />
                {{ t('bibliotheque.interactions.recommander') }}
              </button>
            </div>
          </div>
        </div>
      </Transition>
    </Teleport>
  </div>
</template>
