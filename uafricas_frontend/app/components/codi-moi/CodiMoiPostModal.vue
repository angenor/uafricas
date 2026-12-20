<template>
  <Transition name="modal-fade">
    <div v-if="post" class="z-50 fixed inset-0 flex items-center justify-center">
      <div @click="emit('close')" class="absolute inset-0 bg-black/60"></div>

      <div class="relative w-full max-w-3xl mx-4 md:mx-auto animate-slideIn">
        <div class="bg-af-surface rounded-lg overflow-hidden shadow-md max-h-[90vh] overflow-y-auto">
          <!-- Bouton fermer -->
          <button
            @click="emit('close')"
            :aria-label="t('commun.actions.fermer')"
            class="absolute top-3 right-3 z-20 w-9 h-9 flex items-center justify-center rounded-full bg-white/90 hover:bg-af-surface shadow-md text-af-corps hover:text-af-encre transition-colors"
          >
            <font-awesome-icon icon="fa-solid fa-xmark" class="text-lg" />
          </button>

          <!-- En-tête -->
          <div class="p-6 border-b border-af-bordure">
            <div class="flex items-start justify-between pe-10">
              <div class="flex items-center space-x-4">
                <div class="w-14 h-14 rounded-full flex items-center justify-center text-white font-bold text-xl bg-custom-chocolat">
                  {{ (post.auteur.prenom || post.auteur.nom).charAt(0) }}
                </div>
                <div>
                  <h2 class="font-bold text-xl text-af-encre">
                    {{ post.auteur.prenom }} {{ post.auteur.nom }} <AfricansPointIdentification :membre="post.auteur.id" />
                  </h2>
                  <div class="flex items-center flex-wrap gap-x-2 text-sm text-af-atone">
                    <span>{{ formaterRelatif(post.created_at) }}</span>
                    <span>&#8226;</span>
                    <span class="flex items-center">
                      <font-awesome-icon icon="fa-solid fa-location-dot" class="me-1" />
                      {{ post.pays ? nomTerritoire(post.pays) : t('codimoi.carte.non_specifie') }}
                    </span>
                    <template v-if="post.groupe_ethnique">
                      <span>&#8226;</span>
                      <span>{{ post.groupe_ethnique }}</span>
                    </template>
                  </div>
                </div>
              </div>
              <span
                class="px-4 py-2 rounded-full text-sm font-medium shrink-0"
                :class="getCategoryStyle(post.type as CategoriePost)"
              >
                {{ getCategoryLabel(post.type as CategoriePost, t) }}
              </span>
            </div>
          </div>

          <!-- Contenu -->
          <div class="p-6">
            <!-- Style proverbe/citation -->
            <div
              v-if="post.type === 'proverbe_adage' || post.type === 'citation'"
              class="relative p-8 rounded-lg text-white text-center mb-6"
              :style="{ backgroundColor: post.couleur_fond || '#2D5A27' }"
            >
              <p class="text-2xl font-medium leading-relaxed mb-4">
                "{{ post.contenu }}"
              </p>
              <p v-if="post.nom_auteur_originel" class="text-lg opacity-90">
                - {{ post.nom_auteur_originel }}
              </p>
            </div>

            <!-- Style bonne pratique/histoire -->
            <div v-else class="mb-6">
              <img
                v-if="post.image_couverture_url"
                :src="post.image_couverture_url"
                class="w-full h-80 object-cover rounded-lg mb-4"
              />
              <p class="text-lg text-af-encre leading-relaxed">{{ post.contenu }}</p>
            </div>

            <!-- Explication -->
            <div
              v-if="post.explication"
              class="relative p-6 rounded-lg overflow-hidden"
              :class="post.image_arriere_plan_url ? '' : 'bg-af-fond'"
            >
              <div
                v-if="post.image_arriere_plan_url"
                class="absolute inset-0 z-0"
                :style="{
                  backgroundImage: `url(${post.image_arriere_plan_url})`,
                  backgroundSize: 'cover',
                  backgroundPosition: 'center'
                }"
              >
                <div class="absolute inset-0 bg-black/60"></div>
              </div>

              <div class="relative z-10" :class="post.image_arriere_plan_url ? 'text-white' : ''">
                <h3
                  class="font-bold text-lg mb-2"
                  :class="post.image_arriere_plan_url ? 'text-white' : 'text-af-encre'"
                >
                  {{ t('codimoi.carte.explication') }}
                </h3>
                <p
                  :class="post.image_arriere_plan_url ? 'text-af-surface' : 'text-af-corps'"
                  class="leading-relaxed"
                >
                  {{ post.explication }}
                </p>
              </div>
            </div>

            <!-- Hashtags -->
            <div v-if="post.hashtags && post.hashtags.length" class="mt-6">
              <div class="flex flex-wrap gap-2">
                <span
                  v-for="hashtag in post.hashtags"
                  :key="hashtag"
                  class="text-custom-green hover:text-af-vert text-sm cursor-pointer bg-af-vert/10 px-3 py-1 rounded-full"
                >
                  #{{ hashtag }}
                </span>
              </div>
            </div>
          </div>

          <!-- Actions -->
          <div class="px-6 py-4 border-t border-af-bordure bg-af-fond">
            <div class="flex items-center justify-between">
              <div class="flex items-center space-x-6">
                <button
                  @click="emit('like')"
                  class="flex items-center space-x-2 transition-colors"
                  :class="post.user_reaction === 'like' ? 'text-af-faux' : 'text-af-corps hover:text-af-faux'"
                >
                  <font-awesome-icon :icon="post.user_reaction === 'like' ? 'fa-solid fa-heart' : 'fa-regular fa-heart'" class="text-xl" />
                  <span>{{ post.nombre_likes }}</span>
                </button>
                <button
                  @click="emit('dislike')"
                  class="flex items-center space-x-2 transition-colors"
                  :class="post.user_reaction === 'dislike' ? 'text-af-chocolat' : 'text-af-corps hover:text-af-encre'"
                >
                  <font-awesome-icon icon="fa-solid fa-thumbs-down" class="text-xl" />
                  <span>{{ post.nombre_dislikes }}</span>
                </button>
                <span class="flex items-center space-x-2 text-af-corps">
                  <font-awesome-icon icon="fa-solid fa-comment" class="text-xl" />
                  <span>{{ commentaires.length }}</span>
                </span>
                <button
                  @click="emit('share')"
                  class="flex items-center space-x-2 text-af-corps hover:text-af-vert transition-colors"
                >
                  <font-awesome-icon icon="fa-solid fa-share" class="text-xl" />
                  <span class="sr-only">{{ t('commun.actions.partager') }}</span>
                </button>
                <EngagementOffrirCadeauBouton
                  type-objet="codimoi"
                  :objet-id="post.id"
                  :auteur-id="post.auteur.id"
                  :destinataire="`${post.auteur.prenom ?? ''} ${post.auteur.nom}`"
                  taille="sm"
                  @offert="cadeauxRef?.rafraichir()"
                />
              </div>
              <div class="text-sm text-af-atone">
                <font-awesome-icon icon="fa-solid fa-eye" class="me-1" />
                {{ t('codimoi.modale.vues_non_comptees') }}
              </div>
            </div>
          </div>

          <div class="border-t border-af-bordure px-6 py-4">
            <EngagementCadeauxRecus ref="cadeauxRef" type-objet="codimoi" :objet-id="post.id" />
          </div>

          <!-- Section Commentaires -->
          <div class="px-6 py-6 border-t border-af-bordure">
            <h3 class="font-bold text-xl text-af-encre mb-6">
              {{ t('codimoi.modale.commentaires', { n: commentaires.length }) }}
            </h3>

            <!-- Formulaire commentaire -->
            <div class="flex items-start space-x-4 mb-6 pb-6 border-b border-af-bordure">
              <div class="w-10 h-10 rounded-full flex items-center justify-center text-white font-bold text-sm shrink-0 bg-custom-green">
                {{ userInitial }}
              </div>
              <div class="flex-1">
                <textarea
                  v-model="nouveauCommentaire"
                  :placeholder="t('codimoi.modale.commentaire_placeholder')"
                  class="w-full p-4 border border-af-bordure rounded-lg resize-none focus:outline-hidden focus:ring-2 focus:ring-custom-green text-sm"
                  rows="2"
                ></textarea>
                <div class="flex justify-end mt-2">
                  <button
                    @click="soumettreCommentaire"
                    :disabled="!nouveauCommentaire.trim() || envoiCommentaire"
                    class="px-5 py-2 bg-custom-green text-white rounded-lg text-sm font-medium hover:bg-af-vert disabled:opacity-50 disabled:cursor-not-allowed transition-colors"
                  >
                    <font-awesome-icon v-if="envoiCommentaire" icon="fa-solid fa-spinner" class="animate-spin me-2" />
                    <font-awesome-icon v-else icon="fa-solid fa-paper-plane" class="me-2" />
                    {{ t('commun.actions.publier') }}
                  </button>
                </div>
              </div>
            </div>

            <!-- Chargement commentaires -->
            <div v-if="chargementCommentaires" class="flex justify-center py-8">
              <div class="animate-spin rounded-full h-8 w-8 border-t-2 border-b-2 border-custom-green"></div>
            </div>

            <!-- Liste des commentaires -->
            <div v-else class="space-y-4">
              <div
                v-for="commentaire in commentaires"
                :key="commentaire.id"
                class="flex items-start space-x-3 p-4 bg-af-fond rounded-lg"
              >
                <div class="w-9 h-9 rounded-full flex items-center justify-center text-white font-bold text-xs shrink-0 bg-af-atone">
                  {{ (commentaire.auteur.prenom || commentaire.auteur.nom).charAt(0) }}
                </div>
                <div class="flex-1 min-w-0">
                  <div class="flex items-center space-x-2 mb-1">
                    <span class="font-semibold text-af-encre text-sm">
                      {{ commentaire.auteur.prenom }} {{ commentaire.auteur.nom }} <AfricansPointIdentification :membre="commentaire.auteur.id" />
                    </span>
                    <span class="text-xs text-af-atone">
                      {{ formaterRelatif(commentaire.created_at) }}
                    </span>
                  </div>
                  <p class="text-af-corps text-sm">{{ commentaire.contenu }}</p>
                  <div class="flex items-center space-x-4 mt-2">
                    <button class="text-xs text-af-atone hover:text-custom-green flex items-center">
                      <font-awesome-icon icon="fa-regular fa-heart" class="me-1" />
                      {{ commentaire.nombre_likes }}
                    </button>
                  </div>
                </div>
              </div>

              <div v-if="commentaires.length === 0" class="text-center py-8">
                <font-awesome-icon icon="fa-regular fa-comment-dots" class="text-4xl text-af-atone-2 mb-3" />
                <p class="text-af-atone text-sm">{{ t('codimoi.modale.aucun_commentaire') }}</p>
                <p class="text-af-atone text-xs mt-1">{{ t('codimoi.modale.premier_commentaire') }}</p>
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>
  </Transition>
</template>

<script setup lang="ts">
import {
  getCategoryStyle,
  getCategoryLabel,
  type CodiMoiPostAPI,
  type CommentaireAPI,
  type CategoriePost,
} from '~/composables/useCodiMoi'
import { useUserStore } from '~/stores/user'

const props = defineProps<{
  post: CodiMoiPostAPI | null
  commentaires: CommentaireAPI[]
  chargementCommentaires: boolean
}>()

const emit = defineEmits<{
  close: []
  like: []
  dislike: []
  share: []
  commenter: [contenu: string]
}>()

const { t } = useI18n()
const { formaterRelatif } = useFormatLocale()
const userStore = useUserStore()
const nouveauCommentaire = ref('')
const envoiCommentaire = ref(false)

// Rechargement des cadeaux affichés après qu'un cadeau vient d'être offert :
// sans lui, l'offreur ne verrait le sien qu'au prochain chargement de page.
const cadeauxRef = ref<{ rafraichir: () => void } | null>(null)

const userInitial = computed(() => {
  if (userStore.utilisateur?.prenom) return userStore.utilisateur.prenom.charAt(0)
  if (userStore.utilisateur?.nom) return userStore.utilisateur.nom.charAt(0)
  return '?'
})

const soumettreCommentaire = async () => {
  if (!nouveauCommentaire.value.trim()) return
  envoiCommentaire.value = true
  emit('commenter', nouveauCommentaire.value.trim())
  nouveauCommentaire.value = ''
  envoiCommentaire.value = false
}

// Nom de territoire affiché dans la langue courante (la donnée reste le nom fr).
const nomTerritoire = useNomTerritoire()
</script>

<style scoped>
@keyframes slideIn {
  from { transform: translateY(-20px); opacity: 0; }
  to { transform: translateY(0); opacity: 1; }
}

.animate-slideIn {
  animation: slideIn 0.3s ease-out forwards;
}

.modal-fade-enter-active,
.modal-fade-leave-active {
  transition: opacity 0.3s ease;
}

.modal-fade-enter-from,
.modal-fade-leave-to {
  opacity: 0;
}
</style>
