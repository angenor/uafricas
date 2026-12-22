<template>
  <!-- « Filtrer le fil » (inventaire § 3.10) : une entrée par application, le
       nombre de cartes de chacune, les applications sans carte masquées. -->
  <AfricansPanneau
    :titre="t('accueil.filtrer.titre')"
    icone="fa-solid fa-sliders"
    :action-libelle="modelValue ? t('accueil.fin.tout_revoir') : undefined"
    @action="choisir(null)"
  >
    <ul class="flex flex-col gap-0.5">
      <li>
        <button type="button" :class="classe(null)" :aria-pressed="modelValue === null" @click="choisir(null)">
          <font-awesome-icon icon="fa-solid fa-layer-group" class="size-4 shrink-0" aria-hidden="true" />
          <span class="min-w-0 flex-1 truncate">{{ t('accueil.filtrer.tout') }}</span>
        </button>
      </li>
      <li v-for="f in affiches" :key="f.id">
        <button type="button" :class="classe(f.id)" :aria-pressed="modelValue === f.id" @click="choisir(f.id)">
          <font-awesome-icon :icon="f.icone" class="size-4 shrink-0" aria-hidden="true" />
          <span class="min-w-0 flex-1 truncate">{{ f.nom }}</span>
          <span class="shrink-0 text-[12px] tabular-nums text-af-atone" :aria-label="t('accueil.envies.nb_cartes', { n: f.nombre }, f.nombre)">{{ f.nombre }}</span>
        </button>
      </li>
    </ul>
    <button
      v-if="disponibles.length > FILTRES_VISIBLES"
      type="button"
      class="mt-2 px-3 text-[14px] font-semibold text-af-chocolat hover:underline"
      :aria-expanded="deplie"
      @click="deplie = !deplie"
    >
      {{ deplie ? t('commun.actions.voir_moins') : t('accueil.filtrer.voir_autres', { n: disponibles.length - FILTRES_VISIBLES }, disponibles.length - FILTRES_VISIBLES) }}
    </button>
  </AfricansPanneau>
</template>

<script setup lang="ts">
import { FILTRES_FIL, FILTRES_VISIBLES } from '~/utils/filEnvies'
import { MODULES_AFRICANS } from '~/utils/navigation-modules'

const props = defineProps<{
  /** Application choisie (identifiant du menu), `null` pour tout le fil. */
  modelValue: string | null
  /** Cartes par application, servies par `GET /api/fil`. */
  parApplication: Record<string, number>
}>()
const emit = defineEmits<{ 'update:modelValue': [string | null] }>()
const { t } = useI18n()
const deplie = ref(false)

const APPS = new Map(MODULES_AFRICANS.flatMap(m => m.items.map(i => [i.id, i] as const)))

const disponibles = computed(() => FILTRES_FIL
  .map((id) => {
    const app = APPS.get(id)
    return {
      id,
      nom: app ? t(`${app.cle}.label`) : t('accueil.filtrer.jeux'),
      icone: app?.icon ?? 'fa-solid fa-gamepad',
      nombre: props.parApplication[id] ?? 0,
    }
  })
  // L'application choisie reste visible même vide : on doit pouvoir la quitter.
  .filter(f => f.nombre > 0 || f.id === props.modelValue))

const affiches = computed(() => {
  if (deplie.value) return disponibles.value
  const premiers = disponibles.value.slice(0, FILTRES_VISIBLES)
  const choisi = disponibles.value.find(f => f.id === props.modelValue)
  return choisi && !premiers.includes(choisi) ? [...premiers, choisi] : premiers
})

const classe = (id: string | null) => [
  'flex w-full items-center gap-3 rounded px-3 py-2 text-start text-[14px]/[1.4] transition-colors duration-200 ease-out',
  props.modelValue === id ? 'bg-af-fond font-semibold text-af-chocolat' : 'text-af-corps hover:bg-af-fond',
]

function choisir(id: string | null) {
  if (id !== props.modelValue) emit('update:modelValue', id)
}
</script>
