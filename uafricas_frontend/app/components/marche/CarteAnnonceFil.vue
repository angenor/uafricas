<template>
  <!-- Annonce AfroZmarket dans le fil. La carte de la vitrine
       (`MarcheAnnonceCard`) est un `NuxtLink` qui enveloppe tout : elle ne
       peut pas porter la barre d'interactions du fil, dont les boutons
       seraient des liens imbriqués. D'où cette carte-ci, sur la coque
       partagée, comme Africonnect fait déjà pour ses avis. -->
  <AfricansCartePublication
    :auteur="auteur"
    :titre="annonce.titre"
    :texte="annonce.description"
    :etiquettes="etiquettes"
    :images="photo ? [photo] : undefined"
    :actions="['partager']"
    :quand="t('marche.fil.publie', { quand: dateRelative })"
    @partager="$emit('partager')"
  >
    <template #bandeau>
      <p class="flex items-center gap-2 px-4 py-2 text-[13px]/[1.4] font-bold text-white" :class="tonBandeau">
        <font-awesome-icon icon="fa-solid fa-store" />
        {{ annonce.sens === 'demande' ? t('marche.sens.demande_achat') : t('marche.fil.bandeau', { type: libelleTypeEchange(annonce.type_echange) }) }}
      </p>
    </template>

    <template #actions>
      <NuxtLink
        :to="`/marche-africain/${annonce.id}`"
        class="flex items-center gap-2 text-af-chocolat transition hover:opacity-70"
      >
        <font-awesome-icon icon="fa-solid fa-circle-info" />
        {{ t('marche.fil.voir_annonce') }}
      </NuxtLink>
    </template>
  </AfricansCartePublication>
</template>

<script setup lang="ts">
import { useLibellesMarche, type AnnonceAPI } from '~/composables/useMarcheAfricain'

const props = defineProps<{ annonce: AnnonceAPI }>()
defineEmits<{ partager: [] }>()

const { t } = useI18n()
const { formaterRelatif } = useFormatLocale()
const { libelleTypeEchange, prixLocal } = useLibellesMarche()

const photo = computed(() => urlMedia(props.annonce.photo_url))

const auteur = computed(() => ({
  nom: `${props.annonce.user.prenom ?? ''} ${props.annonce.user.nom ?? ''}`.trim() || t('marche.fil.un_membre'),
  action: t('marche.fil.action'),
  id: props.annonce.user.uid,
}))

/**
 * Le prix ouvre la liste : c'est la première chose qu'on cherche sur une
 * annonce. Un don ou un troc n'en a pas, la mention le dit plutôt que
 * d'afficher « 0 ».
 */
const nomTerritoire = useNomTerritoire()
const etiquettes = computed(() => [
  // Une demande d'achat porte un budget, ou rien : « sur devis ».
  props.annonce.sens === 'demande'
    ? (props.annonce.prix > 0
        ? t('marche.carte.budget', { prix: prixLocal(props.annonce.prix, props.annonce.devise) })
        : t('marche.sens.sur_devis'))
    : props.annonce.type_echange === 'Vente' || props.annonce.type_echange === "Opportunité d'investissement"
    ? prixLocal(props.annonce.prix, props.annonce.devise)
    : t('marche.fil.sans_contrepartie'),
  props.annonce.categorie,
  [props.annonce.ville, props.annonce.pays ? nomTerritoire(props.annonce.pays) : null].filter(Boolean).join(', ') || null,
].filter(Boolean) as string[])

// Plein pour ce qui engage de l'argent, vert pour le reste : la même règle
// que la pastille de type d'échange des cartes de la vitrine.
const tonBandeau = computed(() =>
  props.annonce.type_echange === 'Don' || props.annonce.type_echange === 'Troc'
    ? 'bg-af-vert'
    : 'bg-af-degrade')

const dateRelative = computed(() => formaterRelatif(props.annonce.created_at))
</script>
