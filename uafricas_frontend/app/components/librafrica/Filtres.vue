<script setup lang="ts">
/** Quel type, quel territoire, quel domaine, pour quel métier. */
import type { FiltreLibrafrica } from '~/composables/useLibrafrica'

const props = defineProps<{ filtres: Record<FiltreLibrafrica, string> }>()
const emit = defineEmits<{ poser: [Partial<Record<FiltreLibrafrica, string>>] }>()
const { t } = useI18n()
const { classement, nommer } = useLibrafrica()

const familles = computed(() => (classement.value?.familles ?? [])
  .filter(f => !props.filtres.rayon || f.rayon === props.filtres.rayon)
  .map(f => ({ ...f, types: classement.value!.types.filter(x => x.famille === f.cle) })))
/** Un second clic enlève le filtre. */
const basculer = (cle: FiltreLibrafrica, v: string, avec: Partial<Record<FiltreLibrafrica, string>> = {}) =>
  emit('poser', { ...avec, [cle]: props.filtres[cle] === v ? '' : v })
</script>

<template>
  <div class="rounded-lg bg-af-surface p-[22px] text-af-encre [&_h2]:mb-2 [&_h2]:font-(family-name:--font-af-titre) [&_h2]:text-[20px] [&_h2]:text-af-chocolat-fonce [&_h2:not(:first-child)]:mt-5">
    <h2>{{ t('librafrica.filtres.type') }}</h2>
    <div v-for="f in familles" :key="f.cle">
      <button type="button" class="flex min-h-11 w-full items-center gap-3 text-start font-semibold hover:text-af-chocolat aria-pressed:text-af-chocolat" :aria-pressed="filtres.famille === f.cle" @click="basculer('famille', f.cle, { type: '' })">
        <i class="flex h-6 w-[34px] shrink-0 overflow-hidden rounded border border-af-bordure"><span v-for="c in new Set(f.types.map(x => x.fond))" :key="c" class="flex-1" :style="{ background: c }" /></i>
        {{ nommer('familles', f.cle) }}
      </button>
      <div v-if="filtres.famille === f.cle" class="flex flex-wrap gap-2 pt-1 pb-2.5">
        <button v-for="x in f.types" :key="x.cle" type="button" class="min-h-10 rounded-full border border-af-bordure px-3 text-[15px] font-semibold hover:border-af-chocolat aria-pressed:border-af-chocolat aria-pressed:bg-af-chocolat aria-pressed:text-af-surface" :aria-pressed="filtres.type === x.cle" @click="basculer('type', x.cle)">{{ nommer('types', x.cle) }}</button>
      </div>
    </div>

    <template v-for="g in [
      { cle: 'echelle', titre: 'territoire', liste: ECHELLES_LIBRAFRICA.map(c => ({ c, nom: t(`librafrica.echelles.${c}`), icone: `echelle-${c}` })) },
      { cle: 'domaine', titre: 'domaine', liste: (classement?.domaines ?? []).map(d => ({ c: d.cle, nom: nommer('domaines', d.cle), icone: d.cle })) },
    ] as const" :key="g.cle">
      <h2>{{ t(`librafrica.filtres.${g.titre}`) }}</h2>
      <div class="flex flex-wrap gap-2 lg:block">
        <button v-for="x in g.liste" :key="x.c" type="button" class="group flex min-h-11 items-center gap-2.5 rounded-lg border border-af-bordure px-3 py-1 text-start leading-tight hover:text-af-chocolat aria-pressed:bg-af-chocolat aria-pressed:text-af-surface lg:w-full lg:border-0 lg:px-0 lg:aria-pressed:px-2.5" :aria-pressed="filtres[g.cle] === x.c" @click="basculer(g.cle, x.c)">
          <LibrafricaIcone :nom="x.icone" class="box-content size-5 rounded-full bg-af-or p-1.5 text-af-chocolat-fonce" />{{ x.nom }}
        </button>
      </div>
    </template>

    <h2>{{ t('librafrica.filtres.metier') }}</h2>
    <div class="grid grid-cols-2 gap-2 sm:grid-cols-4 lg:grid-cols-2">
      <button v-for="m in classement?.metiers" :key="m.cle" type="button" class="grid justify-items-center gap-1.5 rounded-lg bg-af-fond px-1 pt-2.5 pb-2 text-center text-[15px] leading-tight font-semibold hover:bg-af-sable-fonce aria-pressed:bg-af-chocolat aria-pressed:text-af-surface" :aria-pressed="filtres.metier === m.cle" @click="basculer('metier', m.cle)">
        <LibrafricaIcone :nom="m.cle" disque />{{ nommer('metiers', m.cle) }}
      </button>
    </div>
  </div>
</template>
