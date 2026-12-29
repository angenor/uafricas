<script setup lang="ts">
/** La petite route : départ en vert, arrivée en brun. Sans pays : toute l'Afrique. */
const props = defineProps<{ de?: string | null, vers?: string | null }>()
const { nom } = useMarche()
const { t } = useI18n({ useScope: 'global' })
const sur_place = computed(() => !!props.de && props.de === props.vers)
</script>

<template>
  <div v-if="sur_place" class="tra loc1">
    <span class="or"><MarcheAzmDrapeau :pays="de!" /><b>{{ nom(de) }}</b></span>
    <em>{{ t('afrozmarket.commun.dans_le_pays') }}</em>
  </div>
  <div v-else class="tra">
    <span class="or"><MarcheAzmDrapeau v-if="de" :pays="de" /><MarcheAzmIcone v-else nom="world" /><b>{{ de ? nom(de) : t('afrozmarket.commun.toute_afrique') }}</b></span>
    <svg viewBox="0 0 60 20" aria-hidden="true"><path d="M3 16Q30-6 57 16" /><circle cx="3" cy="16" r="3" class="ra" /><circle cx="57" cy="16" r="3" class="rb" /></svg>
    <span class="ar"><MarcheAzmDrapeau v-if="vers" :pays="vers" /><MarcheAzmIcone v-else nom="world" /><b>{{ vers ? nom(vers) : t('afrozmarket.commun.toute_afrique') }}</b></span>
  </div>
</template>
