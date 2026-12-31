<script setup lang="ts">
/** Une carte qu'on approche par paliers, puis qu'on fait glisser. Le centre reste au centre. */
defineProps<{ zoom?: boolean }>()
const { x } = useAfroconnect()
const z = ref(1)
const cadre = ref<HTMLElement | null>(null)
const approcher = async (pas: number) => {
  const c = cadre.value
  const avant = c ? [(c.scrollLeft + c.clientWidth / 2) / c.scrollWidth, (c.scrollTop + c.clientHeight / 2) / c.scrollHeight] : [0.5, 0.5]
  z.value = Math.min(4, Math.max(1, z.value + pas))
  await nextTick()
  if (c) c.scrollTo(avant[0]! * c.scrollWidth - c.clientWidth / 2, avant[1]! * c.scrollHeight - c.clientHeight / 2)
}
</script>

<template>
  <div ref="cadre" class="cadre" :class="{ pres: z > 1 }" :style="{ '--z': z }" :tabindex="z > 1 ? 0 : undefined" :role="z > 1 ? 'region' : undefined" :aria-label="z > 1 ? x('carte.titre') : undefined"><slot /></div>
  <div v-if="zoom" class="loupe"><button type="button" :aria-label="x('carte.plus')" :title="x('carte.plus')" :disabled="z >= 4" @click="approcher(1)">+</button><button type="button" :aria-label="x('carte.moins')" :title="x('carte.moins')" :disabled="z <= 1" @click="approcher(-1)">−</button></div>
</template>
