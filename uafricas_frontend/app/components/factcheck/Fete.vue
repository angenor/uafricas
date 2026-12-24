<script setup lang="ts">
/** La scène de victoire : rayons en aplats et confettis de tissu. */
defineProps<{ gagne: boolean }>()
/** Vingt rayons pleins, un sur deux. */
const rayons = Array.from({ length: 20 }, (_, i) => {
  const p = (d: number) => `${100 + 160 * Math.cos(d * Math.PI / 180)} ${100 + 160 * Math.sin(d * Math.PI / 180)}`
  return `M100 100L${p(i * 18)}L${p(i * 18 + 9)}Z`
}).join('')
const COULEURS = ['bg-af-chocolat', 'bg-af-vert', 'bg-af-tampon', 'bg-af-surface', 'bg-af-orange']
const confettis = Array.from({ length: 18 }, (_, i) => ({
  classe: COULEURS[i % COULEURS.length],
  style: { left: `${(i * 37 + 6) % 97}%`, width: `${10 + (i * 7) % 14}px`, height: `${9 + (i * 5) % 12}px`, animationDelay: `${-((i * 0.63) % 5)}s`, animationDuration: `${4.5 + (i % 4)}s` },
}))
</script>

<template>
  <section class="relative grid min-h-[640px] place-items-center overflow-hidden px-3 py-10 md:min-h-[720px]" :class="gagne ? 'bg-af-or' : 'bg-af-fond'">
    <template v-if="gagne">
      <svg viewBox="0 0 200 200" preserveAspectRatio="xMidYMid slice" class="absolute inset-0 size-full text-af-surface opacity-30" aria-hidden="true"><path :d="rayons" fill="currentColor" /></svg>
      <div class="pluie pointer-events-none absolute inset-0" aria-hidden="true">
        <i v-for="(c, i) in confettis" :key="i" class="absolute -top-8 rounded-sm" :class="c.classe" :style="c.style" />
      </div>
    </template>
    <div class="relative w-full"><slot /></div>
  </section>
</template>

<style scoped>
.pluie i { animation: tombe 5s linear infinite; }
@keyframes tombe {
  50% { transform: translate(26px, 420px) rotate(260deg); }
  100% { transform: translate(-10px, 860px) rotate(520deg); }
}
@media (prefers-reduced-motion: reduce) { .pluie { display: none; } }
</style>
