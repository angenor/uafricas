<template>
  <!-- `flex flex-col` et non `block` : en grille, les cartes s'étirent à la
       hauteur de leur rangée, mais un contenu en flux normal reste collé en
       haut. Dès qu'un titre passait à deux lignes et son voisin à une, la date
       de la carte courte flottait au-dessus du bas de la carte. -->
  <NuxtLink
    :to="`/marche-africain/${annonce.id}`"
    class="group flex flex-col overflow-hidden rounded-lg border border-af-bordure bg-af-surface transition hover:border-af-chocolat"
  >
    <!-- Image -->
    <div class="relative aspect-[16/10] shrink-0 overflow-hidden">
      <img
        v-if="annonce.photo_url"
        :src="annonce.photo_url"
        :alt="annonce.titre"
        class="size-full object-cover transition-transform duration-500"
      />
      <!-- Pas de `<img src="…placeholder.jpg">` : ce fichier n'a jamais existé,
           si bien qu'une annonce sans photo affichait une image CASSÉE avec son
           texte de remplacement en travers. Un repli qui doit exister sur le
           disque est un repli qui peut manquer ; celui-ci est du balisage, il
           ne peut pas échouer. -->
      <!-- Une demande d'achat n'a souvent pas de photo : on montre ce qui est
           cherché (la filière) plutôt qu'une image absente. -->
      <div v-else class="grid size-full place-items-center bg-af-fond px-6 text-center">
        <span v-if="estDemande" class="flex flex-col items-center gap-2 text-af-atone">
          <font-awesome-icon icon="fa-solid fa-magnifying-glass" class="text-2xl" />
          <span class="text-sm font-semibold text-af-corps">{{ annonce.filiere?.nom ?? t('marche.sens.demande_achat') }}</span>
        </span>
        <font-awesome-icon v-else icon="fa-solid fa-image" class="text-4xl text-af-atone-2" />
      </div>

      <!-- Badge : « Je cherche » pour une demande d'achat, sinon le type d'échange -->
      <span
        v-if="estDemande"
        class="absolute top-3 left-3 rounded-full border border-af-encre bg-af-surface px-3 py-1.5 text-xs font-bold text-af-encre"
      >
        {{ t('marche.sens.je_cherche') }}
      </span>
      <span
        v-else
        class="absolute top-3 left-3 rounded-full px-3 py-1.5 text-xs font-bold"
        :class="classeTypeEchange(annonce.type_echange)"
      >
        {{ libelleTypeEchange(annonce.type_echange) }}
      </span>

      <MarcheFavoriBouton
        :annonce-id="annonce.id"
        :favori-initial="estFavori"
        class="absolute top-3 right-3 z-10"
      />

      <!-- Contour indispensable : cette pastille se pose aussi bien sur une
           photo que sur le repli d'image, lui-même `af-fond` (#F5F5F5), où un
           fond blanc seul serait invisible. -->
      <span
        v-if="annonce.quantite && annonce.quantite > 1"
        class="absolute bottom-3 left-3 rounded-full border border-af-bordure bg-af-surface px-2 py-1 text-xs font-bold text-af-corps"
      >
        {{ t('marche.carte.quantite_min', { n: annonce.quantite }) }}
      </span>

    </div>

    <!-- Contenu -->
    <div class="flex flex-1 flex-col p-4">
      <div class="flex items-center gap-1.5 text-[14px]/[1.4] text-af-atone">
        <img
          v-if="annonce.pays_iso"
          :src="`https://flagcdn.com/${annonce.pays_iso.toLowerCase()}.svg`"
          alt=""
          class="h-3 w-[18px] shrink-0 rounded-sm border border-af-bordure object-cover"
        />
        <font-awesome-icon v-else icon="fa-solid fa-location-dot" class="shrink-0 text-af-vert" />
        <span>{{ nomTerritoire(annonce.pays) }}</span>
        <template v-if="annonce.ville">
          <span class="text-af-bordure">•</span>
          <span>{{ annonce.ville }}</span>
        </template>
      </div>

      <h3 class="mt-2 line-clamp-2 text-[16px]/[1.4] font-bold text-af-encre transition-colors group-hover:text-af-chocolat">
        {{ annonce.titre }}
      </h3>

      <div class="mt-3 flex items-center justify-between gap-3">
        <span class="text-[18px]/[1.4] font-bold text-af-chocolat">{{ prixFormate }}</span>
        <span class="min-w-0 truncate rounded bg-af-fond px-2 py-1 text-xs text-af-atone">
          {{ annonce.filiere?.nom ?? annonce.categorie }}
        </span>
      </div>

      <p v-if="annonce.vendeur_verifie" class="mt-2 flex items-center gap-1.5 text-xs font-semibold text-af-vert">
        <font-awesome-icon icon="fa-solid fa-circle-check" />
        {{ estDemande ? t('marche.carte.acheteur_verifie') : t('marche.carte.vendeur_verifie') }}
      </p>

      <!-- `mt-auto` : la date reste au bas de la carte quelle que soit la
           hauteur du titre, et donc alignée d'une carte à l'autre. -->
      <div class="mt-auto flex items-center gap-1.5 border-t border-af-bordure pt-3 text-xs text-af-atone">
        <font-awesome-icon icon="fa-solid fa-calendar-days" class="shrink-0" />
        {{ dateFormatee }}
      </div>
    </div>
  </NuxtLink>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { classeTypeEchange, useLibellesMarche, type AnnonceAPI } from '~/composables/useMarcheAfricain'

const props = withDefaults(
  defineProps<{
    annonce: AnnonceAPI
    estFavori?: boolean
  }>(),
  { estFavori: false },
)

const { t } = useI18n()
const { formaterDate } = useFormatLocale()
const { libelleTypeEchange, prixLocal } = useLibellesMarche()

const estDemande = computed(() => props.annonce.sens === 'demande')
// Pour une demande, le prix est un budget, et son absence n'est pas un don.
const prixFormate = computed(() => {
  if (!estDemande.value) return prixLocal(props.annonce.prix, props.annonce.devise)
  return props.annonce.prix > 0
    ? t('marche.carte.budget', { prix: prixLocal(props.annonce.prix, props.annonce.devise) })
    : t('marche.sens.sur_devis')
})
const dateFormatee = computed(() => formaterDate(props.annonce.created_at, { day: 'numeric', month: 'short', year: 'numeric' }))


const nomTerritoire = useNomTerritoire()
</script>
