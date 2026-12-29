<script setup lang="ts">
/**
 * Le tampon rond du carnet. `route` : une route ouverte par deux membres.
 * `zlecaf` : où en est la ratification d'un pays (encre pleine si ratifié).
 */
const props = defineProps<{ haut: string, bas: string, centre: string, sous?: string, filiere?: string | null, pale?: boolean, dit: string }>()
const id = useId()
const corps = computed(() => (props.centre.length > 8 ? 'tg petit' : 'tg'))
</script>

<template>
  <svg class="tam" :class="{ non: pale, tz: !filiere }" viewBox="0 0 200 200" role="img" :aria-label="dit">
    <defs>
      <path :id="`${id}h`" d="M100 100m-74 0a74 74 0 1 1 148 0a74 74 0 1 1-148 0" />
      <path :id="`${id}b`" d="M100 100m-84 0a84 84 0 0 0 168 0" />
    </defs>
    <circle cx="100" cy="100" r="95" /><circle cx="100" cy="100" r="64" />
    <text><textPath :href="`#${id}h`" startOffset="25%" text-anchor="middle">{{ haut }}</textPath></text>
    <text><textPath :href="`#${id}b`" startOffset="50%" text-anchor="middle">{{ bas }}</textPath></text>
    <svg v-if="filiere" x="76" y="46" width="48" height="48" viewBox="0 0 24 24"><MarcheAzmIcone :filiere="filiere" /></svg>
    <text x="100" :y="filiere ? 122 : 98" text-anchor="middle" :class="corps">{{ centre }}</text>
    <text v-if="sous" x="100" :y="filiere ? 143 : 123" text-anchor="middle">{{ sous }}</text>
  </svg>
</template>
