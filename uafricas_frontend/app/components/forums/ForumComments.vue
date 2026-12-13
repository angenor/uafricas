<template>
  <div class="mt-4 border-t border-af-bordure">
    <!-- En-tête des commentaires -->
    <div
      class="px-4 py-3 bg-af-fond flex items-center justify-between cursor-pointer hover:bg-af-fond transition-colors"
      @click="showComments = !showComments"
    >
      <div class="flex items-center space-x-2">
        <font-awesome-icon icon="fa-regular fa-comment" class="text-custom-green text-lg" />
        <span class="font-medium text-af-corps">
          {{ t('commun.compteurs.commentaires', comments.length) }}
        </span>
      </div>
      <div class="flex items-center space-x-2 text-custom-green">
        <span class="text-sm font-medium">{{ showComments ? t('commun.actions.masquer') : t('commun.actions.afficher') }}</span>
        <font-awesome-icon
          :icon="showComments ? 'fa-solid fa-chevron-up' : 'fa-solid fa-chevron-down'"
          class="text-sm transition-transform"
        />
      </div>
    </div>

    <!-- Contenu des commentaires -->
    <div v-if="showComments" class="p-4 space-y-4 bg-af-surface">
      <!-- Formulaire d'ajout -->
      <div class="border border-af-bordure rounded-lg p-4 bg-af-fond">
        <div class="flex items-start space-x-3">
          <img
            class="h-10 w-10 rounded-full border-2 border-custom-green object-cover shadow-xs"
            src="https://www.pngall.com/wp-content/uploads/5/Profile-PNG-Clipart.png"
          />
          <div class="flex-1">
            <textarea
              v-model="newComment"
              :placeholder="t('forums.commentaires.placeholder')"
              class="w-full p-3 border border-af-bordure rounded-lg resize-none focus:outline-hidden focus:ring-2 focus:ring-custom-green focus:border-transparent bg-af-surface shadow-xs"
              rows="3"
            ></textarea>
            <div class="flex justify-between items-center mt-3">
              <span class="text-xs text-af-atone">{{ t('forums.commentaires.respect') }}</span>
              <button
                @click="handleAddComment"
                :disabled="!newComment.trim()"
                class="px-6 py-2 bg-custom-green text-white rounded-lg text-sm font-medium hover:bg-custom-green/90 disabled:opacity-50 disabled:cursor-not-allowed transition-all transform active:scale-95 shadow-xs"
              >
                <font-awesome-icon icon="fa-solid fa-paper-plane" class="me-2" />
                {{ t('commun.actions.publier') }}
              </button>
            </div>
          </div>
        </div>
      </div>

      <!-- Liste des commentaires -->
      <div class="space-y-4">
        <div
          v-for="comment in comments"
          :key="comment.id"
          class="flex items-start space-x-3 p-4 bg-af-surface border border-af-bordure rounded-lg hover:shadow-md transition-shadow"
        >
          <img
            class="h-10 w-10 rounded-full border-2 border-af-bordure object-cover"
            :src="comment.user.photo_url || 'https://www.pngall.com/wp-content/uploads/5/Profile-PNG-Clipart.png'"
          />
          <div class="flex-1 min-w-0">
            <div class="flex items-center space-x-2 mb-2">
              <span class="font-semibold text-af-encre">
                {{ comment.user.prenom }} {{ comment.user.nom }}
              </span>
              <span class="text-xs text-af-atone bg-af-fond px-2 py-1 rounded-full">
                {{ formatCommentDate(comment.created_at) }}
              </span>
            </div>
            <p class="text-af-corps leading-relaxed">{{ comment.content }}</p>
            <div class="flex items-center space-x-4 mt-3">
              <button class="text-xs text-af-atone hover:text-custom-green transition-colors flex items-center space-x-1">
                <font-awesome-icon icon="fa-regular fa-heart" />
                <span>{{ t('forums.commentaires.jaime_compte', { n: comment.likes }) }}</span>
              </button>
              <button class="text-xs text-af-atone hover:text-custom-green transition-colors">
                {{ t('commun.actions.repondre') }}
              </button>
            </div>
          </div>
        </div>

        <div v-if="comments.length === 0" class="text-center py-8">
          <font-awesome-icon icon="fa-regular fa-comment-dots" class="text-4xl text-af-atone-2 mb-3" />
          <p class="text-af-atone text-sm">{{ t('forums.commentaires.vide_titre') }}</p>
          <p class="text-af-atone text-xs mt-1">{{ t('forums.commentaires.vide_texte') }}</p>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import type { ForumComment } from '~/mocks/forums'

const props = defineProps<{
  forumId: string
  comments: ForumComment[]
}>()

const emit = defineEmits<{
  addComment: [data: { forumId: string; content: string }]
}>()

const showComments = ref(false)
const newComment = ref('')

const { t } = useI18n()
const { formaterDate } = useFormatLocale()

/** Ancienneté à la minute près, puis date courte (année si différente). */
const formatCommentDate = (date: Date): string => {
  const now = new Date()
  const diffInMinutes = Math.floor((now.getTime() - date.getTime()) / (1000 * 60))

  if (diffInMinutes < 1) return t('commun.temps.a_l_instant')
  if (diffInMinutes < 60) return t('forums.carte.il_y_a_minutes', { n: diffInMinutes })
  if (diffInMinutes < 1440) return t('commun.temps.il_y_a_heures', { n: Math.floor(diffInMinutes / 60) })

  return formaterDate(date, {
    day: 'numeric',
    month: 'short',
  })
}

const handleAddComment = () => {
  if (newComment.value.trim()) {
    emit('addComment', {
      forumId: props.forumId,
      content: newComment.value.trim()
    })
    newComment.value = ''
  }
}
</script>
