<script setup lang="ts">
// Carte d'une ressource contribuée (feature 001-ressources-fermeture-session, US1).
// Rendu adapté au `type` (document / video_youtube / lien_web / accompagnateur).
// Tailwind v4 pur : Principe VI.
import { computed } from 'vue'
import type { RessourceContribueeAPI } from '~/composables/useAfrolangRessources'
import { useAfrolangRessources } from '~/composables/useAfrolangRessources'

const props = defineProps<{
  ressource: RessourceContribueeAPI
  /** ID de l'utilisateur courant pour décider l'affichage du bouton supprimer. */
  utilisateurId?: string | null
  /** Si l'utilisateur courant est admin plateforme. */
  estAdmin?: boolean
}>()

const emit = defineEmits<{
  (e: 'supprime', id: string): void
}>()

const { resoudreUrl } = useAfrolangRessources()
const { t } = useI18n()
const { formaterDate, formaterNombre } = useFormatLocale()

const peutSupprimer = computed(
  () =>
    props.estAdmin === true
    || (props.utilisateurId != null && props.utilisateurId === props.ressource.auteur.id),
)

const iconeType = computed(() => {
  switch (props.ressource.type) {
    case 'document': return 'fa-solid fa-file-lines'
    case 'video_youtube': return 'fa-brands fa-youtube'
    case 'lien_web': return 'fa-solid fa-link'
    case 'accompagnateur': return 'fa-solid fa-user-graduate'
    default: return 'fa-solid fa-file'
  }
})

const libelleType = computed(() => {
  switch (props.ressource.type) {
    case 'document': return t('afrolang.ressources.types.document')
    case 'video_youtube': return t('afrolang.ressources.types.video')
    case 'lien_web': return t('afrolang.ressources.types.lien')
    case 'accompagnateur': return t('afrolang.ressources.types.accompagnateur')
    default: return t('afrolang.ressources.types.ressource')
  }
})

const fichierUrlAbsolu = computed(() => resoudreUrl(props.ressource.fichier_url))

const tailleFichierFormatee = computed(() => {
  const taille = props.ressource.fichier_taille_octets
  if (!taille) return null
  if (taille < 1024) return t('afrolang.ressources.taille.octets', { n: taille })
  if (taille < 1024 * 1024) return t('afrolang.ressources.taille.ko', { n: formaterNombre(taille / 1024, { minimumFractionDigits: 1, maximumFractionDigits: 1 }) })
  return t('afrolang.ressources.taille.mo', { n: formaterNombre(taille / (1024 * 1024), { minimumFractionDigits: 1, maximumFractionDigits: 1 }) })
})

const dateFormatee = computed(() => {
  return formaterDate(props.ressource.created_at, { day: '2-digit', month: 'short', year: 'numeric' })
})

const embedYoutubeUrl = computed(() =>
  props.ressource.video_id_youtube
    ? `https://www.youtube.com/embed/${props.ressource.video_id_youtube}`
    : null,
)

const statutAccompagnateurBadge = computed(() => {
  const a = props.ressource.accompagnateur
  if (!a) return null
  switch (a.statut) {
    case 'acceptee': return { libelle: t('afrolang.ressources.statuts.acceptee'), couleurs: 'bg-af-vert/10 text-af-vert border-af-vert/30' }
    case 'en_attente': return { libelle: t('commun.etats.en_attente'), couleurs: 'bg-af-or/15 text-af-chocolat border-af-or/40' }
    case 'refusee': return { libelle: t('afrolang.ressources.statuts.refusee'), couleurs: 'bg-af-faux/10 text-af-faux border-af-faux/30' }
    case 'retiree': return { libelle: t('afrolang.ressources.statuts.retiree'), couleurs: 'bg-af-fond text-af-corps border-af-bordure' }
    default: return null
  }
})

const onSupprimer = () => {
  if (confirm(t('afrolang.ressources.confirmer_suppression', { titre: props.ressource.titre }))) {
    emit('supprime', props.ressource.id)
  }
}
</script>

<template>
  <article class="relative bg-af-surface rounded-lg border border-af-bordure p-4 hover:shadow-md transition-all">
    <!-- En-tête : icône + type + actions -->
    <div class="flex items-start gap-3 mb-3">
      <div class="flex items-center justify-center w-10 h-10 rounded-lg bg-custom-chocolat/10 text-custom-chocolat shrink-0">
        <font-awesome-icon :icon="iconeType" class="text-lg" />
      </div>
      <div class="flex-1 min-w-0">
        <div class="flex items-center gap-2 mb-1">
          <span class="text-xs font-semibold uppercase tracking-wide text-custom-chocolat">{{ libelleType }}</span>
          <span v-if="statutAccompagnateurBadge"
                class="text-[10px] px-2 py-0.5 rounded-full border font-medium"
                :class="statutAccompagnateurBadge.couleurs">
            {{ statutAccompagnateurBadge.libelle }}
          </span>
        </div>
        <h4 class="font-medium text-af-encre text-sm line-clamp-2">{{ ressource.titre }}</h4>
      </div>
      <button v-if="peutSupprimer"
              type="button"
              class="text-af-atone hover:text-af-faux transition-colors p-1.5 rounded-md hover:bg-af-faux/10"
              :title="$t('commun.actions.supprimer')"
              @click="onSupprimer">
        <font-awesome-icon icon="fa-solid fa-trash" class="text-sm" />
      </button>
    </div>

    <!-- Corps : rendu spécifique au type -->
    <div class="mb-3">
      <!-- Document -->
      <div v-if="ressource.type === 'document' && fichierUrlAbsolu" class="flex items-center gap-3">
        <a :href="fichierUrlAbsolu"
           target="_blank"
           rel="noopener"
           class="inline-flex items-center gap-2 px-3 py-1.5 rounded-md bg-custom-chocolat text-white text-xs font-medium hover:bg-custom-chocolat/90 transition-colors">
          <font-awesome-icon icon="fa-solid fa-download" class="text-xs" />
          {{ $t('commun.actions.telecharger') }}
        </a>
        <span v-if="tailleFichierFormatee" class="text-xs text-af-atone">{{ tailleFichierFormatee }}</span>
      </div>

      <!-- Vidéo YouTube : iframe embed -->
      <div v-else-if="ressource.type === 'video_youtube' && embedYoutubeUrl" class="aspect-video rounded-lg overflow-hidden bg-af-encre">
        <iframe :src="embedYoutubeUrl"
                class="w-full h-full"
                frameborder="0"
                allow="accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture"
                allowfullscreen />
      </div>

      <!-- Lien web -->
      <a v-else-if="ressource.type === 'lien_web' && ressource.lien_url"
         :href="ressource.lien_url"
         target="_blank"
         rel="noopener noreferrer"
         class="inline-flex items-center gap-2 text-sm text-custom-chocolat hover:underline break-all">
        <font-awesome-icon icon="fa-solid fa-external-link-alt" class="text-xs shrink-0" />
        <span class="line-clamp-2">{{ ressource.lien_url }}</span>
      </a>

      <!-- Accompagnateur : mini-profil + motif -->
      <div v-else-if="ressource.type === 'accompagnateur' && ressource.accompagnateur" class="flex gap-3 p-3 rounded-lg bg-af-or/50 border border-af-or/40">
        <div class="w-10 h-10 rounded-full bg-af-or/30 text-af-chocolat flex items-center justify-center font-semibold text-sm shrink-0">
          {{ ressource.accompagnateur.membre.prenom.charAt(0) }}{{ ressource.accompagnateur.membre.nom.charAt(0) }}
        </div>
        <div class="flex-1 min-w-0">
          <div class="text-sm font-medium text-af-encre">
            {{ ressource.accompagnateur.membre.prenom }} {{ ressource.accompagnateur.membre.nom }}
          </div>
          <p class="text-xs text-af-corps mt-1 line-clamp-3 italic">« {{ ressource.accompagnateur.motif }} »</p>
        </div>
      </div>
    </div>

    <!-- Description (optionnelle) -->
    <p v-if="ressource.description" class="text-xs text-af-corps mb-3 line-clamp-2">{{ ressource.description }}</p>

    <!-- Pied : auteur + date -->
    <div class="flex items-center justify-between gap-2 pt-2 border-t border-af-bordure text-xs text-af-atone">
      <div class="flex items-center gap-1.5 min-w-0">
        <font-awesome-icon icon="fa-solid fa-user" class="text-[10px] shrink-0" />
        <span class="truncate">{{ ressource.auteur.prenom }} {{ ressource.auteur.nom }}</span>
      </div>
      <time>{{ dateFormatee }}</time>
    </div>
  </article>
</template>
