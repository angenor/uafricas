<script setup lang="ts">
import type { Zone } from '~/utils/goodways'
/** Choix du pays, rangé par nom dans la langue du lecteur. */
const props = defineProps<{ zone?: Zone }>()
const pays = defineModel<string>({ required: true })
const { t } = useI18n()
const { localeIntl } = useFormatLocale()
const { nomPays } = useEcranGoodways()
const liste = computed(() => (props.zone ? paysDeZone(props.zone) : PAYS_GOODWAYS)
  .map(id => ({ id, nom: nomPays(id) })).sort((a, b) => a.nom.localeCompare(b.nom, localeIntl.value)))
</script>

<template>
  <select v-model="pays" :aria-label="t('goodways.commun.pays')" class="min-h-[54px] w-full rounded-lg border border-af-bordure bg-af-surface px-4 py-2.5 text-lg focus:border-af-chocolat">
    <option value="" disabled>{{ t('goodways.commun.pays') }}</option>
    <option v-for="p in liste" :key="p.id" :value="p.id">{{ p.nom }}</option>
  </select>
</template>
