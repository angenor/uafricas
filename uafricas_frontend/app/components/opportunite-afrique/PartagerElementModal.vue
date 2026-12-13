<script setup lang="ts">
import type { TypeObjetElement } from '~/composables/useOpportuniteAfrique'

/** Partage d'un sous-objet d'une fiche territoire (site, recette, secteur…). */
const props = defineProps<{
  isOpen: boolean
  /** Titre lisible du sous-objet (nom, titre, nom complet). */
  titre: string
  /** Libellé du type affiché dans l'en-tête (ex. « ce secteur »). */
  typeLabel: string
  typeObjet: TypeObjetElement
  objetId: string
  estConnecte?: boolean
}>()

defineEmits<{ (e: 'close'): void }>()

const { t } = useI18n()
const { partagerElement } = useOpportuniteAfrique()

const coquille = ref<{
  setLoading: (v: boolean) => void
  setError: (m: string) => void
  setSuccess: () => void
} | null>(null)

/**
 * L'appel est porté ICI, et non par les quatre pages de détail.
 *
 * La coquille `AfricansModalePartage` se contente de ré-émettre `submit` ; un
 * `@submit` non branché ne produit aucune erreur, ni au build ni à l'exécution
 * — le bouton « Partager » reste inerte en silence. Ce composant a `typeObjet`
 * et `objetId`, les deux seuls arguments dont `partagerElement` a besoin.
 */
const soumettre = async (legende: string) => {
  coquille.value?.setLoading(true)
  const res = await partagerElement(props.typeObjet, props.objetId, legende || undefined)
  if (res) coquille.value?.setSuccess()
  else coquille.value?.setError(t('opportunite.fiche.erreur_partage'))
}
</script>

<template>
  <AfricansModalePartage
    ref="coquille"
    :is-open="isOpen"
    :est-connecte="estConnecte !== false"
    :titre="t('opportunite.partage.titre_element', { type: typeLabel })"
    :texte-partage="t('opportunite.partage.texte', { nom: titre })"
    :type-objet="typeObjet"
    :objet-id="objetId"
    @close="$emit('close')"
    @submit="soumettre"
  >
    <i18n-t scope="global" keypath="opportunite.partage.vous_partagez" tag="span">
      <template #nom>
        <strong class="font-bold text-af-encre">{{ titre }}</strong>
      </template>
    </i18n-t>
  </AfricansModalePartage>
</template>
