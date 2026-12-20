<template>
  <!-- Posé après le nom, jamais sur l'avatar : là, un point vert se lirait
       « en ligne ». Le sens est dans le libellé, la couleur ne fait qu'aider. -->
  <span
    v-if="niveau"
    class="inline-flex shrink-0 items-center gap-1.5 align-middle"
    :title="avecLibelle ? undefined : libelle"
  >
    <span
      class="inline-block size-2 shrink-0 rounded-full"
      :class="COULEURS[niveau]"
      :role="avecLibelle ? undefined : 'img'"
      :aria-label="avecLibelle ? undefined : libelle"
    />
    <span v-if="avecLibelle" class="text-[12px]/[1.4] font-normal text-af-atone">{{ libelle }}</span>
  </span>
</template>

<script setup lang="ts">
import type { NiveauIdentification } from '~/composables/useNiveauxIdentification'

const props = defineProps<{
  /** Identifiant du membre ; absent ou inconnu, rien ne s'affiche */
  membre?: string | null
  /** Écrit le niveau en toutes lettres (fiche d'un membre, son propre compte) */
  avecLibelle?: boolean
}>()

const COULEURS: Record<NiveauIdentification, string> = {
  1: 'bg-af-atone-2',
  2: 'bg-af-orange',
  3: 'bg-af-vert',
}

const { t } = useI18n()
const { niveaux, demander } = useNiveauxIdentification()
onMounted(() => demander(props.membre))
watch(() => props.membre, demander)

const niveau = computed(() => (props.membre ? niveaux.value[props.membre] ?? null : null))
const libelle = computed(() => (niveau.value ? t(`profil.identification.niveau_${niveau.value}`) : ''))
</script>
