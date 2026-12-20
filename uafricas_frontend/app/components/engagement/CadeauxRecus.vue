<script setup lang="ts">
/**
 * Cadeaux reçus par un contenu ou un profil, Tailwind v4 pur.
 *
 * **Aucun montant en argent n'est affiché**, et l'API n'en renvoie aucun : ce
 * que le public voit, c'est la reconnaissance reçue, pas ce qu'elle a coûté.
 * Seul le bénéficiaire connaît le cumul, sur sa cagnotte.
 */
import { onMounted, ref, watch } from 'vue'
import { useCadeaux, type CadeauxContenu } from '~/composables/useCadeaux'

const props = withDefaults(defineProps<{
  typeObjet: string
  objetId: string
  /** Version réduite : uniquement les pastilles et le total. */
  compact?: boolean
  /** Palette claire sur fond sombre : les 4 pages médias sont en `neutral-950`. */
  sombre?: boolean
}>(), { compact: false, sombre: false })

const { t } = useI18n()
const { formaterDate: formaterDateLocale } = useFormatLocale()
const { obtenirCadeauxContenu } = useCadeaux()
const cadeaux = ref<CadeauxContenu | null>(null)
const chargement = ref(true)

const charger = async () => {
  if (!props.objetId) return
  chargement.value = true
  try {
    cadeaux.value = await obtenirCadeauxContenu(props.typeObjet, props.objetId)
  } catch {
    cadeaux.value = null
  } finally {
    chargement.value = false
  }
}

watch(() => [props.typeObjet, props.objetId], charger)
onMounted(charger)

/** Rechargement à la demande, après qu'un cadeau vient d'être offert. */
defineExpose({ rafraichir: charger })

const formaterDate = (iso: string) =>
  formaterDateLocale(iso, { day: '2-digit', month: 'short', year: 'numeric' })
</script>

<template>
  <!-- Rien plutôt qu'un « 0 cadeau » : un contenu sans cadeau n'a pas à
       exhiber son absence de soutien. -->
  <section v-if="!chargement && cadeaux && cadeaux.total > 0" class="space-y-3">
    <header class="flex flex-wrap items-baseline justify-between gap-2">
      <h3 class="font-oswald text-base font-bold" :class="sombre ? 'text-white' : 'text-af-encre'">
        <font-awesome-icon icon="fa-solid fa-gift" class="me-1.5 text-custom-chocolat" />
        {{ t('engagement.cadeaux_recus.titre') }}
      </h3>
      <span class="text-xs" :class="sombre ? 'text-af-atone' : 'text-af-atone'">
        {{ t('engagement.commun.cadeaux', cadeaux.total) }}
      </span>
    </header>

    <!-- Résumé par type -->
    <ul class="flex flex-wrap gap-2">
      <li
        v-for="r in cadeaux.resume"
        :key="r.code"
        class="inline-flex items-center gap-1.5 rounded-full px-3 py-1.5 text-xs"
        :class="sombre ? 'bg-white/10 text-af-atone-2' : 'bg-af-fond text-af-corps'"
        :title="`${r.nombre} × ${r.libelle}`"
      >
        <font-awesome-icon
          :icon="`fa-solid fa-${r.icone || 'gift'}`"
          class="text-custom-chocolat"
        />
        <span class="font-medium">{{ r.libelle }}</span>
        <span class="font-oswald font-bold" :class="sombre ? 'text-white' : 'text-af-encre'">×{{ r.nombre }}</span>
      </li>
    </ul>

    <!-- Derniers offreurs -->
    <ul v-if="!compact && cadeaux.derniers.length > 0" class="space-y-1.5">
      <li
        v-for="(d, i) in cadeaux.derniers"
        :key="`${d.offreur.id}-${d.created_at}-${i}`"
        class="flex items-start gap-2 text-xs"
        :class="sombre ? 'text-af-atone-2' : 'text-af-corps'"
      >
        <font-awesome-icon
          :icon="`fa-solid fa-${d.cadeau.icone || 'gift'}`"
          class="mt-0.5 shrink-0 text-custom-chocolat"
        />
        <span class="min-w-0">
          <NuxtLink
            :to="`/profil/${d.offreur.id}`"
            class="font-medium transition hover:text-custom-chocolat"
            :class="sombre ? 'text-af-surface' : 'text-af-encre'"
          >{{ d.offreur.nom_affiche }}</NuxtLink> <AfricansPointIdentification :membre="d.offreur.id" />
          {{ t('engagement.cadeaux_recus.a_offert', { cadeau: d.cadeau.libelle.toLowerCase() }) }}
          <span class="text-af-atone">· {{ formaterDate(d.created_at) }}</span>
          <em v-if="d.message" class="mt-0.5 block truncate text-af-atone">« {{ d.message }} »</em>
        </span>
      </li>
    </ul>
  </section>
</template>
