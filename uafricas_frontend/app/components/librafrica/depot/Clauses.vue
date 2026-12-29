<script setup lang="ts">
/** Le texte de l'accord, tel que le serveur le gardera, et la case à cocher. */
defineProps<{ clauses: string[] }>()
const accepte = defineModel<boolean>({ default: false })
const { t } = useI18n()
</script>

<template>
  <ul v-if="clauses.length" class="mb-[18px] grid gap-2.5 text-[17px] leading-[1.4]">
    <li v-for="c in clauses" :key="c" class="flex gap-3"><LibrafricaIcone nom="coche" class="mt-px size-[22px] text-af-vert" /><span>{{ c }}</span></li>
  </ul>
  <label class="mb-[22px] flex cursor-pointer items-center gap-3.5 rounded-lg border-2 px-5 py-4 text-[19px] has-focus-visible:outline-3 has-focus-visible:outline-offset-2 has-focus-visible:outline-af-chocolat" :class="accepte ? 'border-af-vert bg-af-vert/10' : 'border-af-or bg-af-sable'">
    <input v-model="accepte" type="checkbox" class="size-[26px] shrink-0 accent-af-vert focus:outline-none"><b class="font-semibold">{{ t('librafrica.depot.jai_lu') }}</b>
  </label>
</template>
