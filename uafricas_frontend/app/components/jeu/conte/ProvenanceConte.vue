<script setup lang="ts">
/**
 * D'où vient le conte (FR-006) : peuple, langue, pays, source, conteur,
 * licence, contexte du récit, formules, et qui l'a relu. Affiché avant de
 * commencer et accessible pendant toute la lecture : garder la source fait
 * partie de l'activité, pas de ses mentions légales.
 */
import type { ProvenanceAPI } from '~/composables/useContes'
import { LIBELLES_LICENCE, LIBELLES_REGION, LIBELLES_SOURCE } from '~/composables/useContes'

const props = defineProps<{
  provenance: ProvenanceAPI
  relecture: { relecteur: string, qualite: string, date: string } | null
  /** Version courte : peuple, langue, pays et source seulement. */
  compacte?: boolean
}>()

const pays = computed(() => props.provenance.pays.map(p => p.nom).join(', ')
  || (props.provenance.region ? LIBELLES_REGION[props.provenance.region] : ''))
const dateRelecture = computed(() =>
  props.relecture ? new Date(props.relecture.date).toLocaleDateString('fr-FR', { day: 'numeric', month: 'long', year: 'numeric' }) : '')
</script>

<template>
  <div class="flex flex-col gap-4">
    <dl class="grid gap-x-6 gap-y-3 text-[14px]/[1.45] sm:grid-cols-2">
      <div v-if="provenance.peuple">
        <dt class="text-af-atone">Peuple</dt>
        <dd class="text-af-encre">{{ provenance.peuple }}</dd>
      </div>
      <div v-if="provenance.langue">
        <dt class="text-af-atone">Langue</dt>
        <dd class="text-af-encre">{{ provenance.langue }}</dd>
      </div>
      <div v-if="pays">
        <dt class="text-af-atone">Terroir</dt>
        <dd class="text-af-encre">{{ pays }}</dd>
      </div>
      <div v-if="provenance.type_source">
        <dt class="text-af-atone">Source</dt>
        <dd class="text-af-encre">{{ LIBELLES_SOURCE[provenance.type_source] }}</dd>
      </div>
      <template v-if="!compacte">
        <div v-if="provenance.conteur">
          <dt class="text-af-atone">Conteur</dt>
          <dd class="text-af-encre">{{ provenance.conteur }}</dd>
        </div>
        <div v-if="provenance.collecteur">
          <dt class="text-af-atone">Recueilli par</dt>
          <dd class="text-af-encre">
            {{ provenance.collecteur }}<template v-if="provenance.date_collecte">, {{ new Date(provenance.date_collecte).toLocaleDateString('fr-FR', { month: 'long', year: 'numeric' }) }}</template>
          </dd>
        </div>
        <div v-if="provenance.auteur_reecriture">
          <dt class="text-af-atone">Texte</dt>
          <dd class="text-af-encre">{{ provenance.auteur_reecriture }}</dd>
        </div>
        <div v-if="provenance.licence_texte">
          <dt class="text-af-atone">Licence du texte</dt>
          <dd class="text-af-encre">{{ LIBELLES_LICENCE[provenance.licence_texte] ?? provenance.licence_texte }}</dd>
        </div>
      </template>
    </dl>

    <template v-if="!compacte">
      <div v-if="provenance.contexte_recit" class="flex flex-col gap-1">
        <p class="text-[12px] font-semibold tracking-[0.08em] text-af-atone uppercase">Quand le raconte-t-on ?</p>
        <p class="text-[15px]/[1.5] text-af-corps">{{ provenance.contexte_recit }}</p>
      </div>
      <div v-if="provenance.references_sources" class="flex flex-col gap-1">
        <p class="text-[12px] font-semibold tracking-[0.08em] text-af-atone uppercase">Sources consultées</p>
        <p class="text-[14px]/[1.5] whitespace-pre-line text-af-corps">{{ provenance.references_sources }}</p>
      </div>
      <p v-if="relecture" class="flex items-start gap-2 text-[14px]/[1.45] text-af-corps">
        <font-awesome-icon icon="fa-solid fa-circle-check" class="mt-0.5 text-af-vert" />
        <span>Relu par {{ relecture.relecteur }} ({{ relecture.qualite }}), le {{ dateRelecture }}.</span>
      </p>
    </template>
  </div>
</template>
