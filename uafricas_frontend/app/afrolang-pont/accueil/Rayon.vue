<script setup lang="ts">
/**
 * Un rayon de couvertures que l'on fait glisser de côté. Au doigt, le geste
 * suffit ; à la souris, une flèche au bord ; au clavier, on passe d'une
 * couverture à l'autre, d'où des flèches tues aux lecteurs d'écran.
 */
defineProps<{ titre: string, compte: string, /** « Voir les 70 » ouvre la liste entière. */ voir?: boolean, grand?: boolean }>()
defineEmits<{ voir: [] }>()

const piste = useTemplateRef<HTMLElement>('piste')
const avant = ref(false)
const apres = ref(false)

function mesurer() {
  const e = piste.value
  if (!e) return
  // En arabe, `scrollLeft` est négatif.
  const x = Math.abs(e.scrollLeft)
  avant.value = x > 4
  apres.value = x + e.clientWidth < e.scrollWidth - 4
}
function glisser(sens: 1 | -1) {
  const e = piste.value!
  const lecture = getComputedStyle(e).direction === 'rtl' ? -1 : 1
  const calme = matchMedia('(prefers-reduced-motion: reduce)').matches
  e.scrollBy({ left: sens * lecture * e.clientWidth * 0.8, behavior: calme ? 'auto' : 'smooth' })
}

let taille: ResizeObserver | null = null
onMounted(() => {
  taille = new ResizeObserver(mesurer)
  taille.observe(piste.value!)
})
onUpdated(mesurer)
onBeforeUnmount(() => taille?.disconnect())
</script>

<template>
  <section class="ac-rayon" :class="{ 'ac-grand': grand }">
    <h3>
      <button v-if="voir" type="button" @click="$emit('voir')"><span>{{ titre }}</span><span class="ac-voir">{{ compte }}</span></button>
      <template v-else><span>{{ titre }}</span><span>{{ compte }}</span></template>
    </h3>
    <div class="ac-glisse">
      <ul ref="piste" @scroll.passive="mesurer"><slot /></ul>
      <button v-if="avant" type="button" class="ac-avant" tabindex="-1" aria-hidden="true" @click="glisser(-1)">
        <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"><path d="M15 6l-6 6 6 6" /></svg>
      </button>
      <button v-if="apres" type="button" class="ac-apres" tabindex="-1" aria-hidden="true" @click="glisser(1)">
        <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"><path d="M9 6l6 6-6 6" /></svg>
      </button>
    </div>
  </section>
</template>
