<template>
  <div class="flex items-start gap-4 overflow-x-auto pb-2 scrollbar-none" role="list" :aria-label="t('accueil.africanite.rangee')">
    <!-- « Africanité » : le mien, avec « + » pour ajouter. -->
    <div role="listitem" class="flex w-20 shrink-0 flex-col items-center gap-2">
      <span class="relative">
        <button
          v-if="moi"
          type="button"
          class="rounded-full p-0.5 ring-2 ring-af-chocolat"
          :aria-label="t('accueil.africanite.voir_les_miens')"
          @click="$emit('ouvrir', moi.auteur_id)"
        >
          <img v-if="apercu(moi)" :src="apercu(moi)!" alt="" class="size-[60px] rounded-full object-cover" />
          <span v-else-if="texteDe(moi)" class="grid size-[60px] place-items-center overflow-hidden rounded-full p-1.5 text-center text-[9px]/[1.15] font-semibold text-af-surface" :style="{ background: texteDe(moi)!.fond }">{{ texteDe(moi)!.texte }}</span>
          <AfricansAvatar v-else :nom="`${moi.prenom} ${moi.nom}`" :src="resoudreMedia(moi.photo_url)" :taille="60" />
        </button>
        <button
          v-else
          type="button"
          class="grid size-16 place-items-center rounded-full border-2 border-dashed border-af-chocolat text-af-chocolat transition-colors duration-150 hover:bg-af-chocolat/[0.07]"
          :aria-label="t('accueil.africanite.ajouter')"
          @click="$emit('publier')"
        >
          <font-awesome-icon icon="fa-solid fa-plus" class="text-xl" />
        </button>
        <button
          v-if="moi"
          type="button"
          class="absolute -end-1 -bottom-1 grid size-7 place-items-center rounded-full border-2 border-af-fond bg-af-chocolat text-af-surface"
          :aria-label="t('accueil.africanite.ajouter')"
          @click="$emit('publier')"
        >
          <font-awesome-icon icon="fa-solid fa-plus" class="size-3" />
        </button>
      </span>
      <span class="truncate text-[12px]/[1.4] text-af-corps">{{ t('coquille.africanites.format') }}</span>
    </div>

    <!-- « Défi du jour » : sur ordinateur, la colonne de droite le présente déjà. -->
    <div role="listitem" class="flex w-20 shrink-0 flex-col items-center gap-2 lg:hidden">
      <button
        type="button"
        class="grid size-16 place-items-center rounded-full border-2 border-dashed border-af-chocolat bg-af-surface"
        :aria-label="t('accueil.africanite.defi.du_jour')"
        @click="$emit('defi')"
      >
        <FilAnimal :nom="animalDuDefi(defiDuJourAffiche())" :taille="48" />
      </button>
      <span class="w-full truncate text-center text-[12px]/[1.4] text-af-corps">{{ t('accueil.africanite.defi.du_jour') }}</span>
    </div>

    <div v-for="groupe in amis" :key="groupe.auteur_id" role="listitem" class="flex w-20 shrink-0 flex-col items-center gap-2">
      <button
        type="button"
        class="group relative rounded-full p-0.5 transition"
        :class="groupe.a_du_nouveau ? 'ring-2 ring-af-chocolat' : 'ring-2 ring-af-bordure hover:ring-af-atone-2'"
        :aria-label="libelle(groupe)"
        @click="$emit('ouvrir', groupe.auteur_id)"
      >
        <img v-if="apercu(groupe)" :src="apercu(groupe)!" alt="" class="size-[60px] rounded-full object-cover" />
        <span v-else-if="texteDe(groupe)" class="grid size-[60px] place-items-center overflow-hidden rounded-full p-1.5 text-center text-[9px]/[1.15] font-semibold text-af-surface" :style="{ background: texteDe(groupe)!.fond }">{{ texteDe(groupe)!.texte }}</span>
        <AfricansAvatar v-else :nom="`${groupe.prenom} ${groupe.nom}`" :src="resoudreMedia(groupe.photo_url)" :taille="60" />
        <span v-if="groupe.defi_du_jour" class="absolute -top-1 -end-1 grid size-6 place-items-center rounded-full border-2 border-af-fond bg-af-or text-[13px] text-af-encre" aria-hidden="true">✦</span>
        <span v-if="aVideo(groupe)" class="absolute -start-1 -bottom-1 grid size-6 place-items-center rounded-full border-2 border-af-fond bg-af-encre text-af-surface" aria-hidden="true">
          <font-awesome-icon icon="fa-solid fa-play" class="size-2.5" />
        </span>
      </button>
      <span class="w-full truncate text-center text-[12px]/[1.4] text-af-corps">{{ `${groupe.prenom} ${(groupe.nom ?? '').charAt(0)}.` }}</span>
    </div>
  </div>
</template>

<script setup lang="ts">
import type { AuteurAfricanitesAPI } from '~/composables/useAfricanite'

/**
 * La rangée d'Africanité (maquette v2, partie 5.1) : la mienne, le défi du
 * jour (téléphone seulement), puis les amis, ceux qui ont du nouveau d'abord
 * (ordre fixé par le serveur). ✦ = défi du jour relevé ; ▶ = une vidéo.
 */
const props = defineProps<{ groupes: AuteurAfricanitesAPI[] }>()
defineEmits<{ publier: [], defi: [], ouvrir: [auteurId: string] }>()

const { resoudreMedia } = useAfricanite()
const { t } = useI18n()

const moi = computed(() => props.groupes.find(g => g.est_moi) ?? null)
const amis = computed(() => props.groupes.filter(g => !g.est_moi))
/**
 * Ce que montre le rond (maquette, capture 01) : l'image du dernier statut —
 * la photo, ou l'image de couverture d'une vidéo —, sinon son texte sur sa
 * couleur, sinon le visage du membre. On voit ainsi ce qu'on vient de publier.
 */
const dernier = (g: AuteurAfricanitesAPI) => [...g.africanites].filter(a => !a.en_preparation).sort((a, b) => b.created_at.localeCompare(a.created_at))[0] ?? null
const apercu = (g: AuteurAfricanitesAPI): string | null => {
  const a = dernier(g)
  if (!a) return null
  if (a.forme === 'video') return resoudreMedia(a.vignette_url)
  if (a.forme === 'image') return resoudreMedia(a.media_url)
  return null
}
const texteDe = (g: AuteurAfricanitesAPI) => {
  const a = dernier(g)
  return a?.forme === 'texte' && a.texte ? { texte: a.texte.slice(0, 40), fond: a.couleur_fond ?? 'var(--color-af-chocolat)' } : null
}
const aVideo = (g: AuteurAfricanitesAPI) => g.africanites.some(a => a.forme === 'video')
const libelle = (g: AuteurAfricanitesAPI) => [
  `${g.prenom} ${g.nom}`,
  g.a_du_nouveau ? t('accueil.africanite.nouveau') : '',
  g.defi_du_jour ? t('accueil.africanite.defi_releve') : '',
].filter(Boolean).join(', ')
</script>
