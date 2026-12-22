<template>
  <!-- Pourquoi cette carte est là (note du fil v2, partie 6 ; inventaire § 3.2).
       Une puce courte, la phrase entière au survol et pour les lecteurs
       d'écran. Une carte simplement récente, en direct ou qui se termine n'en
       porte pas : la carte le dit déjà. -->
  <p v-if="libelle" class="flex items-center gap-1.5 text-[13px]/[1.3] text-af-atone">
    <span class="inline-flex items-center gap-1.5 rounded-sm border border-af-bordure bg-af-surface px-2 py-0.5" :title="phrase">
      <font-awesome-icon :icon="icone" class="size-3 text-af-chocolat" aria-hidden="true" />
      <span aria-hidden="true">{{ libelle }}</span>
      <span class="sr-only">{{ phrase }}</span>
    </span>
  </p>
</template>

<script setup lang="ts">
import type { RaisonCarteFil } from '~/composables/useFil'

const props = defineProps<{ raison?: RaisonCarteFil }>()
const { t } = useI18n()
const nomTerritoire = useNomTerritoire()

const ICONES: Record<string, string> = {
  ici: 'fa-solid fa-location-dot',
  region: 'fa-solid fa-earth-africa',
  pays: 'fa-solid fa-flag',
  langue: 'fa-solid fa-language',
  ami: 'fa-solid fa-user-group',
  ailleurs: 'fa-solid fa-compass',
}

const valeurLisible = computed(() => {
  const r = props.raison
  if (!r?.valeur) return ''
  if (r.cle === 'ici' || r.cle === 'pays') return nomTerritoire(r.valeur)
  if (r.cle === 'region') return t(`accueil.raisons.regions.${r.valeur}`)
  if (r.cle === 'langue') return r.nom ?? r.valeur
  return r.valeur
})

const libelle = computed(() => {
  const cle = props.raison?.cle
  if (!cle || !(cle in ICONES)) return ''
  return cle === 'ami'
    ? t('accueil.raisons.court.ami', { nom: valeurLisible.value })
    : t(`accueil.raisons.court.${cle}`)
})

const phrase = computed(() => {
  const r = props.raison
  if (!r) return ''
  const avecValeur = ['ici', 'region', 'pays', 'langue', 'ami'].includes(r.cle)
  if (avecValeur && !valeurLisible.value) return t('accueil.raisons.phrase.recent')
  return t(`accueil.raisons.phrase.${r.cle}`, { valeur: valeurLisible.value })
})

const icone = computed(() => ICONES[props.raison?.cle ?? ''] ?? 'fa-solid fa-circle-info')
</script>
