<template>
  <div
    class="bg-af-surface rounded-lg shadow-md border border-af-bordure overflow-hidden hover:shadow-md transition-shadow duration-300 cursor-pointer"
    @click="emit('click')"
  >
    <!-- En-tête du post -->
    <div class="p-6 pb-4">
      <div class="flex items-start justify-between">
        <div class="flex items-center space-x-3">
          <div class="w-12 h-12 rounded-full flex items-center justify-center text-white font-bold text-lg bg-custom-chocolat">
            {{ (post.auteur.prenom || post.auteur.nom).charAt(0) }}
          </div>
          <div>
            <h3 class="font-semibold text-af-encre">
              {{ post.auteur.prenom }} {{ post.auteur.nom }} <AfricansPointIdentification :membre="post.auteur.id" />
            </h3>
            <div class="flex items-center space-x-2 text-sm text-af-atone">
              <span>{{ formaterRelatif(post.created_at) }}</span>
              <span>•</span>
              <span class="flex items-center">
                <font-awesome-icon icon="fa-solid fa-location-dot" class="me-1" />
                {{ post.pays ? nomTerritoire(post.pays) : t('codimoi.carte.non_specifie') }}
              </span>
              <template v-if="post.groupe_ethnique">
                <span>•</span>
                <span>{{ post.groupe_ethnique }}</span>
              </template>
            </div>
          </div>
        </div>
        <span
          class="px-3 py-1 rounded-full text-xs font-medium"
          :class="getCategoryStyle(post.type as CategoriePost)"
        >
          {{ getCategoryLabel(post.type as CategoriePost, t) }}
        </span>
      </div>
    </div>

    <!-- Contenu du post -->
    <div class="px-6 pb-4">
      <!-- Style proverbe/citation -->
      <div
        v-if="post.type === 'proverbe_adage' || post.type === 'citation'"
        class="relative p-6 rounded-t-lg text-white text-center"
        :style="{ backgroundColor: post.couleur_fond || '#2D5A27' }"
      >
        <div class="relative z-10">
          <p class="text-lg font-medium leading-relaxed mb-3">
            "{{ post.contenu }}"
          </p>
          <p v-if="post.nom_auteur_originel" class="text-sm opacity-90">
            - {{ post.nom_auteur_originel }}
          </p>
        </div>
      </div>

      <!-- Style bonne pratique/histoire -->
      <div v-else>
        <img
          v-if="post.image_couverture_url"
          :src="post.image_couverture_url"
          class="w-full h-64 object-cover rounded-t-lg mb-4"
        />
        <p class="text-af-encre leading-relaxed">{{ post.contenu }}</p>
      </div>

      <!-- Explication -->
      <div
        v-if="post.explication"
        class="relative p-4 rounded-b-lg overflow-hidden"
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
          <h4
            class="font-semibold bg-white/40 px-2 rounded-t-md inline-flex underline"
            :class="post.image_arriere_plan_url ? 'text-white' : 'text-af-encre'"
          >
            {{ t('codimoi.carte.explication_deux_points') }}
          </h4>
          <p
            :class="post.image_arriere_plan_url ? 'text-af-surface' : 'text-af-corps'"
            class="bg-white/40 px-2 rounded-b-md rounded-se-md"
          >
            {{ post.explication }}
          </p>
        </div>
      </div>

      <!-- Hashtags -->
      <div v-if="post.hashtags && post.hashtags.length" class="mt-4">
        <div class="flex flex-wrap gap-2">
          <span
            v-for="hashtag in post.hashtags"
            :key="hashtag"
            class="text-custom-green hover:text-af-vert text-sm cursor-pointer"
          >
            #{{ hashtag }}
          </span>
        </div>
      </div>
    </div>

    <!-- Actions -->
    <div class="px-6 py-4 border-t border-af-bordure">
      <div class="flex items-center justify-between">
        <div class="flex items-center space-x-6">
          <button
            @click.stop="emit('like')"
            class="flex items-center space-x-2 transition-colors"
            :class="post.user_reaction === 'like' ? 'text-af-faux' : 'text-af-corps hover:text-af-faux'"
          >
            <font-awesome-icon :icon="post.user_reaction === 'like' ? 'fa-solid fa-heart' : 'fa-regular fa-heart'" />
            <span class="text-sm">{{ post.nombre_likes }}</span>
          </button>
          <button
            @click.stop="emit('dislike')"
            class="flex items-center space-x-2 transition-colors"
            :class="post.user_reaction === 'dislike' ? 'text-af-chocolat' : 'text-af-corps hover:text-af-encre'"
          >
            <font-awesome-icon icon="fa-solid fa-thumbs-down" />
            <span class="text-sm">{{ post.nombre_dislikes }}</span>
          </button>
          <button
            @click.stop="emit('comment')"
            class="flex items-center space-x-2 text-af-corps hover:text-af-indigo transition-colors"
          >
            <font-awesome-icon icon="fa-solid fa-comment" />
            <span class="text-sm">{{ post.nombre_commentaires }}</span>
          </button>
          <button
            @click.stop="emit('share')"
            class="flex items-center space-x-2 text-af-corps hover:text-af-vert transition-colors"
          >
            <font-awesome-icon icon="fa-solid fa-share" />
            <span class="sr-only">{{ t('commun.actions.partager') }}</span>
          </button>
          <!-- La carte entière est cliquable : sans `@click.stop`, ouvrir la
               modale de cadeau ouvrirait aussi le post. -->
          <span @click.stop>
            <EngagementOffrirCadeauBouton
              type-objet="codimoi"
              :objet-id="post.id"
              :auteur-id="post.auteur.id"
              :destinataire="`${post.auteur.prenom ?? ''} ${post.auteur.nom}`"
              taille="sm"
            />
          </span>
        </div>
        <!-- Le serveur ne renvoie aucun compteur de vues pour Codimoi. -->
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import {
  getCategoryStyle,
  getCategoryLabel,
  type CodiMoiPostAPI,
  type CategoriePost,
} from '~/composables/useCodiMoi'

defineProps<{
  post: CodiMoiPostAPI
}>()

const { t } = useI18n()
const { formaterRelatif } = useFormatLocale()

const emit = defineEmits<{
  click: []
  like: []
  dislike: []
  comment: []
  share: []
}>()

// Nom de territoire affiché dans la langue courante (la donnée reste le nom fr).
const nomTerritoire = useNomTerritoire()
</script>
