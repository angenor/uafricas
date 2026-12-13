<script setup lang="ts">
// Badge de statut d'engagement : Tailwind pur (réutilisable : profil + sous contenus)
import { computed, ref, watch, onMounted } from 'vue'
import { useEngagement, type NiveauInfo } from '~/composables/useEngagement'

const props = withDefaults(defineProps<{
  /** Niveau déjà connu (évite un appel réseau) */
  niveau?: NiveauInfo | null
  /** Sinon, l'id du membre dont on récupère le niveau */
  utilisateurId?: string
  /** Taille du badge */
  taille?: 'sm' | 'md'
}>(), {
  niveau: null,
  utilisateurId: '',
  taille: 'md',
})

const { t } = useI18n()
const { obtenirNiveau } = useEngagement()
const niveauLocal = ref<NiveauInfo | null>(props.niveau)

const chargerSiBesoin = async () => {
  if (!niveauLocal.value && props.utilisateurId) {
    try {
      niveauLocal.value = await obtenirNiveau(props.utilisateurId)
    } catch {
      niveauLocal.value = null
    }
  }
}

watch(() => props.niveau, (v) => { if (v) niveauLocal.value = v })
watch(() => props.utilisateurId, chargerSiBesoin)
onMounted(chargerSiBesoin)

// Mapping couleur (jeton libre en base : gray / amber / yellow / slate…) → classes
// Tailwind. Le libellé, la couleur et l'icône viennent TOUS de l'API : aucun nom
// de statut n'est écrit en dur ici, sans quoi renommer « Premium » en
// back-office ne changerait rien à l'écran (FR-032).
//
// Les quatre statuts livrés : Membre Africans (gray), Premium (amber),
// Gold (yellow), Platinum (slate), ne sont qu'un paramétrage parmi d'autres :
// en ajouter un cinquième ne demande aucune livraison, seulement un jeton connu
// de cette table.
const CLASSES: Record<string, string> = {
  gray: 'bg-af-fond text-af-corps ring-af-bordure',
  amber: 'bg-af-or/15 text-af-chocolat ring-af-or/40',
  yellow: 'bg-af-or/15 text-af-chocolat ring-af-or',
  slate: 'bg-af-encre text-white ring-af-atone',
  green: 'bg-custom-green/10 text-custom-green ring-custom-green/40',
  rose: 'bg-af-faux/10 text-af-faux ring-af-faux/30',
  sky: 'bg-af-indigo/10 text-af-indigo ring-af-indigo/30',
  violet: 'bg-af-indigo/10 text-af-indigo ring-af-indigo/30',
}

const classesCouleur = computed(() =>
  CLASSES[niveauLocal.value?.badge_couleur || 'gray'] || CLASSES.gray,
)
const classesTaille = computed(() =>
  props.taille === 'sm' ? 'text-[11px] px-2 py-0.5 gap-1' : 'text-xs px-2.5 py-1 gap-1.5',
)
const icone = computed(() => `fa-solid fa-${niveauLocal.value?.badge_icone || 'user'}`)
</script>

<template>
  <span
    v-if="niveauLocal"
    class="inline-flex items-center font-semibold rounded-full ring-1"
    :class="[classesCouleur, classesTaille]"
    :title="t('engagement.badge_statut.titre', { libelle: niveauLocal.libelle })"
  >
    <font-awesome-icon :icon="icone" />
    {{ niveauLocal.libelle }}
  </span>
</template>
