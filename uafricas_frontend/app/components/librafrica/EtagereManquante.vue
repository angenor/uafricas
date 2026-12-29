<script setup lang="ts">
/** Une étagère où il manque un livre. Retrouvé, il reprend sa place. Dessin repris de la maquette. */
const props = defineProps<{ id: string, genre: string, pays: string, retrouve?: boolean }>()
/** Fond, trait, ombre, deux couleurs de dos : celles de la maquette. */
const TEINTES: Record<string, [string, string, string, string, string]> = {
  etude: ['#FFC24B', '#8A3A0F', '#E9A92E', '#A74916', '#FFF1D6'],
  travail: ['#187A18', '#FFF1D6', '#126012', '#FFC24B', '#FFF1D6'],
  oeuvre: ['#2B2D6E', '#FFF1D6', '#22245C', '#FF8746', '#FFF1D6'],
}
const dessin = computed(() => {
  const [fond, trait, ombre, v1, v2] = TEINTES[props.genre] ?? TEINTES.travail!
  const n = (props.id.codePointAt(1) ?? 0) % 3
  const hauts = [[118, 96, 132], [104, 128, 92], [126, 110, 100]][n]!
  const larges = [26, 34, 24], dos = [v1, ombre, v2]
  const livres: { x: number, l: number, h: number, c: string, m: string, barre: boolean }[] = []
  const poser = (x: number, l: number, h: number, c: string, i: number) => livres.push({ x, l, h, c, m: c === v2 ? v1 : v2, barre: i % 2 === 1 })
  let x = 14, y = 386
  for (const i of [0, 1, 2]) { poser(x, larges[(i + n) % 3]!, hauts[i]!, dos[(i + n) % 3]!, i); x += larges[(i + n) % 3]! + 4 }
  for (const i of [2, 0, 1]) { const l = larges[(i + n + 1) % 3]!; y -= l + 4; poser(y, l, hauts[(i + 1) % 3]!, dos[(i + n + 1) % 3]!, i) }
  return { fond, trait, ombre, v1, v2, livres }
})
</script>

<template>
  <svg viewBox="0 0 400 214" preserveAspectRatio="xMidYMax slice" class="block aspect-[400/214] w-full" aria-hidden="true">
    <rect x="-200" y="-200" width="800" height="600" :fill="dessin.fond" /><circle cx="200" cy="112" r="104" :fill="dessin.ombre" opacity=".75" />
    <g v-for="(l, i) in dessin.livres" :key="i"><rect :x="l.x" :y="184 - l.h" :width="l.l" :height="l.h" rx="3" :fill="l.c" /><rect :x="l.x + l.l / 2 - 3.5" :y="198 - l.h" width="7" height="20" rx="1.5" :fill="l.m" opacity=".75" /><path v-if="l.barre" :d="`M${l.x} 172h${l.l}`" :stroke="l.m" stroke-width="3" opacity=".6" /></g>
    <rect x="-200" y="184" width="800" height="11" :fill="dessin.ombre" /><rect x="-200" y="195" width="800" height="60" :fill="dessin.ombre" opacity=".55" />
    <template v-if="retrouve">
      <rect x="146" y="38" width="108" height="146" rx="6" :fill="dessin.v1" /><rect x="146" y="38" width="9" height="146" rx="3" fill="#FFFFFF" opacity=".35" />
      <LibrafricaSilhouette :code="pays" x="164" y="68" width="74" height="74" :style="{ color: dessin.v2 }" />
      <circle cx="246" cy="44" r="19" fill="#FFFDF8" /><path d="M237 45l6 7 12-14" fill="none" stroke="#187A18" stroke-width="5" stroke-linecap="round" stroke-linejoin="round" />
    </template>
    <template v-else>
      <rect x="146" y="38" width="108" height="146" rx="6" :fill="dessin.fond" :stroke="dessin.trait" stroke-width="3.5" stroke-dasharray="9 8" />
      <LibrafricaSilhouette :code="pays" x="163" y="66" width="74" height="74" :style="{ color: dessin.trait }" opacity=".5" />
      <text x="200" y="128" text-anchor="middle" font-family="Young Serif" font-size="66" :fill="dessin.trait">?</text>
    </template>
  </svg>
</template>
