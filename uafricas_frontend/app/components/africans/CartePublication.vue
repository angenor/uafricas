<template>
  <article class="relative overflow-hidden rounded-lg border border-af-bordure bg-af-surface">
    <!-- ── Dans le fil : l'anatomie de la maquette v2 ──
         en tête, ce que c'est (un dessin, « Un proverbe », d'où) ; l'auteur
         signe en bas. Le bandeau coloré des modules n'y paraît plus. -->
    <template v-if="tete">
      <p v-if="tete.relaye && auteur" class="flex items-center gap-2 bg-af-fond px-[18px] py-2 text-[13px]/[1.4] text-af-corps">
        <AfricansAvatar :src="auteur.photo" :nom="auteur.nom" :taille="22" />
        <b class="font-semibold text-af-encre">{{ t('accueil.tetes.relaye', { nom: auteur.nom }) }}</b>
      </p>
      <!-- Sans photo, certaines cartes (un avis de recherche, une annonce…)
           portent leur dessin en grand, en haut à droite, comme la maquette. -->
      <span
        v-if="vignette"
        class="absolute end-3.5 top-3.5 grid size-28 place-items-center rounded-lg"
        :style="{ background: SORTES_FIL[tete.sorte].teinte }"
        aria-hidden="true"
      >
        <FilIcone :nom="SORTES_FIL[tete.sorte].icone" class="size-[74px]" />
      </span>
      <header class="flex items-center gap-3 px-[18px] pt-[14px] pb-2.5" :class="{ 'pe-[136px]': vignette }">
        <span v-if="!vignette" class="grid size-11 shrink-0 place-items-center rounded-full" :style="{ background: SORTES_FIL[tete.sorte].teinte }">
          <FilIcone :nom="SORTES_FIL[tete.sorte].icone" class="size-8" />
        </span>
        <p class="min-w-0 flex-1 text-[14px]/[1.4] font-bold text-af-encre">
          {{ t(`accueil.tetes.${tete.sorte}`) }}
          <span v-if="ligneOu" class="block truncate text-[12px] font-normal text-af-atone">{{ ligneOu }}</span>
        </p>
        <span v-if="tete.etat === 'direct'" class="inline-flex shrink-0 items-center gap-1.5 rounded-sm bg-af-live px-2 py-0.5 text-[12px] font-bold text-af-surface">
          <span class="size-1.5 rounded-full bg-af-surface" aria-hidden="true" />
          {{ t('commun.etats.en_direct') }}
        </span>
      </header>
    </template>

    <slot v-if="!tete" name="bandeau" />
    <!-- L'en-tête tombe quand il n'y a ni auteur ni catégorie : Vidafrica
         référence des vidéos dont l'auteur réel n'est pas toujours connu, et
         un avatar « anonyme » inventerait une personne. -->
    <header v-if="!tete && (auteur || categorie)" class="flex items-start gap-3 p-4">
      <button v-if="auteur && peutVoirFiche" type="button" class="shrink-0 rounded-full" :aria-label="t('social.messagerie.voir_profil', { nom: auteur.nom })" @click="voirFiche">
        <AfricansAvatar :src="auteur.photo" :nom="auteur.nom" :taille="44" />
      </button>
      <AfricansAvatar v-else-if="auteur" :src="auteur.photo" :nom="auteur.nom" :taille="44" />

      <div v-if="auteur" class="min-w-0">
        <p class="flex items-center gap-2 text-[14px]/[1.4] font-bold">
          <!-- Connecté : le nom ouvre la fiche en fenêtre (maquette) ; « Voir le
               profil complet » y mène à la page. Visiteur : la page directement. -->
          <a v-if="auteur.vers" :href="auteur.vers" class="hover:text-af-chocolat" @click="peutVoirFiche && ($event.preventDefault(), voirFiche())">
            {{ auteur.nom }}
          </a>
          <span v-else>{{ auteur.nom }}</span>
          <AfricansPointIdentification :membre="auteur.id" />
          <!-- Ce que l'auteur a FAIT, quand la publication relaie autre chose
               qu'elle-même : « … a partagé une vidéo ». En graisse normale, le
               nom reste le point d'accroche de la ligne. -->
          <span v-if="auteur.action" class="truncate font-normal text-af-atone">{{ auteur.action }}</span>
          <font-awesome-icon
            v-if="auteur.verifie"
            icon="fa-solid fa-circle-check"
            class="text-af-vert"
            :title="$t('coquille.publication.compte_verifie')"
          />
        </p>
        <p v-if="auteur.lieu" class="flex items-center gap-1.5 text-[12px]/[1.4] text-af-atone">
          <font-awesome-icon icon="fa-solid fa-location-dot" />
          {{ auteur.lieu }}
        </p>
      </div>

      <AfricansEtiquette v-if="categorie" ton="vert" class="ms-auto shrink-0">
        {{ categorie }}
      </AfricansEtiquette>
    </header>

    <p
      v-if="titre && tete"
      role="heading"
      aria-level="3"
      class="ps-[18px] pb-1.5 font-bold text-af-encre"
      :class="vignette ? 'min-h-[66px] pe-[136px] text-[24px]/[1.25]' : 'pe-[18px] text-[20px]/[1.35]'"
    >
      {{ titre }}
    </p>
    <h3 v-else-if="titre" class="px-4 pb-1 text-[14px]/[1.4] font-bold first:pt-4">{{ titre }}</h3>

    <!-- `texte` : une publication libre y rend ses @ et # cliquables. -->
    <slot name="texte">
      <p v-if="texte" class="pb-3 whitespace-pre-line text-af-corps" :class="tete ? ['ps-[18px] text-[16px]/[1.5]', vignette ? 'pe-[136px]' : 'pe-[18px]'] : 'px-4 text-[14px]/[1.4]'">
        {{ texte }}
      </p>
    </slot>

    <div v-if="etiquettes?.length" class="flex flex-wrap gap-2 pb-3" :class="tete ? ['ps-[18px]', vignette ? 'pe-[136px]' : 'pe-[18px]'] : 'px-4'">
      <AfricansEtiquette v-for="e in etiquettes" :key="e">{{ e }}</AfricansEtiquette>
    </div>

    <!-- Le média occupe toute la largeur, sans marge : c'est ce qui donne au
         fil son rythme de bandes pleines entre deux blocs de texte encadrés. -->
    <slot name="media">
      <AfricansMosaiqueMedia v-if="images?.length" :images="images" />
    </slot>

    <slot name="sous-media" />

    <AfricansBarreInteractions
      :likes="likes"
      :commentaires="commentaires"
      :partages="partages"
      :actions="reactionsFil ? actionsSansJaime : actions"
      :quand="tete ? undefined : quand"
      :jaime="jaime"
      @jaime="$emit('jaime')"
      @commenter="$emit('commenter')"
      @partager="$emit('partager')"
    >
      <!-- Dans le fil, les douze animaux remplacent le « j'aime » (étape 2). -->
      <template v-if="reactionsFil" #debut>
        <FilReactionsCarte />
      </template>
      <slot name="actions" />
    </AfricansBarreInteractions>

    <!-- La signature (maquette) : qui, quand. -->
    <p v-if="tete && (auteur || quand)" class="flex items-center gap-2 px-[18px] pb-3 text-[14px]/[1.4]">
      <template v-if="auteur">
        <button v-if="peutVoirFiche" type="button" class="flex items-center gap-2 rounded-full hover:text-af-chocolat" :aria-label="t('social.messagerie.voir_profil', { nom: auteur.nom })" @click="voirFiche">
          <AfricansAvatar :src="auteur.photo" :nom="auteur.nom" :taille="26" />
          <b class="font-semibold">{{ auteur.nom }}</b>
        </button>
        <NuxtLink v-else-if="auteur.vers" :to="auteur.vers" class="flex items-center gap-2 hover:text-af-chocolat">
          <AfricansAvatar :src="auteur.photo" :nom="auteur.nom" :taille="26" />
          <b class="font-semibold">{{ auteur.nom }}</b>
        </NuxtLink>
        <span v-else class="flex items-center gap-2">
          <AfricansAvatar :src="auteur.photo" :nom="auteur.nom" :taille="26" />
          <b class="font-semibold">{{ auteur.nom }}</b>
        </span>
        <AfricansPointIdentification :membre="auteur.id" />
      </template>
      <span v-if="quand" class="text-[12px] text-af-atone">{{ quand }}</span>
    </p>
  </article>
</template>

<script setup lang="ts">
/**
 * Carte de publication : l'anatomie relevée à l'identique sur quatre modules
 * (fil d'actualité, Codimoi, Africonnect, Vidafrica). Les variantes ne portent
 * que sur le média : image, mosaïque, vidéo, direct, fiche pays : d'où le slot
 * `media` qui prend le pas sur le rendu par défaut.
 */
import type { ActionInteraction } from './BarreInteractions.vue'
import { CLE_REACTIONS_FIL } from '~/utils/reactionsFil'
import { CLE_TETE_FIL, SORTES_FIL } from '~/utils/teteFil'
import { useUserStore } from '~/stores/user'

export interface AuteurPublication {
  nom: string
  /** Verbe d'action affiché après le nom, ex. « a partagé une vidéo ». */
  action?: string
  photo?: string | null
  lieu?: string
  verifie?: boolean
  vers?: string
  /** Compte de l'auteur : affiche son niveau d'identification. */
  id?: string
}

const props = withDefaults(defineProps<{
  /** Absent = publication sans auteur identifié ; l'en-tête n'est pas rendu. */
  auteur?: AuteurPublication
  titre?: string
  texte?: string
  categorie?: string
  etiquettes?: string[]
  images?: string[]
  likes?: number
  commentaires?: number
  /** Non renseigné = pas de compteur de partages (voir BarreInteractions). */
  partages?: number
  /** Boutons de la barre réellement rendus (voir BarreInteractions). */
  actions?: ActionInteraction[]
  quand?: string
  jaime?: boolean
}>(), { likes: 0, commentaires: 0, jaime: false })

defineEmits<{ jaime: [], commenter: [], partager: [] }>()

const reactionsFil = inject(CLE_REACTIONS_FIL, null)
const teteFil = inject(CLE_TETE_FIL, null)
const tete = computed(() => teteFil?.value ?? null)

/** Sortes qui, sans photo, montrent leur dessin en grand (maquette : `vignette`). */
const SORTES_VIGNETTE = new Set(['avis', 'annonce', 'sejour', 'expert'])
const vignette = computed(() =>
  !!tete.value && !tete.value.relaye && !props.images?.length && SORTES_VIGNETTE.has(tete.value.sorte))
/** « Guinée · Peul · Codimoi » : le lieu de l'auteur, puis l'application. */
const ligneOu = computed(() => [props.auteur?.lieu, tete.value?.application].filter(Boolean).join(' · '))

// La fiche d'un membre s'ouvre en fenêtre, pour un compte connecté et un
// auteur qui est un membre (son adresse est celle de son profil).
const { t } = useI18n()
const userStore = useUserStore()
const { voirProfil } = useProfilFenetre()
const peutVoirFiche = computed(() =>
  !!userStore.user && !!props.auteur?.id && props.auteur.vers === `/profil/${props.auteur.id}`)
function voirFiche() {
  const a = props.auteur
  if (!a?.id) return
  voirProfil({ id: a.id, prenom: a.nom, nom: '', photoUrl: a.photo ?? null } as never)
}
const actionsSansJaime = computed(() =>
  (props.actions ?? ['jaime', 'commenter', 'partager']).filter(a => a !== 'jaime'))
</script>
