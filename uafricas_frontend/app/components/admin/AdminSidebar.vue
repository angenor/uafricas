<template>
  <aside class="flex h-full flex-col border-e border-base-300 bg-base-200 text-base-content">
    <!-- Marque et repli -->
    <div class="flex h-16 shrink-0 items-center gap-3 border-b border-base-300" :class="replie ? 'justify-center px-2' : 'px-4'">
      <NuxtLink to="/admin" class="flex min-w-0 items-center gap-3" :title="replie ? 'Accueil du back-office' : undefined">
        <span class="grid size-9 shrink-0 place-items-center rounded bg-primary font-display text-base text-primary-content">UA</span>
        <span v-if="!replie" class="min-w-0">
          <span class="block font-display text-lg leading-tight">AfricanS</span>
          <span class="block text-xs text-base-content/60">Administration</span>
        </span>
      </NuxtLink>
      <button
        v-if="!replie"
        type="button"
        class="btn btn-ghost btn-xs btn-square ms-auto hidden lg:inline-flex"
        aria-label="Replier le menu"
        title="Replier le menu"
        @click="emit('basculer')"
      >
        <font-awesome-icon :icon="['fas', 'angles-left']" class="size-3.5" />
      </button>
    </div>

    <nav class="flex-1 overflow-y-auto py-3 scrollbar-thin" :class="replie ? 'px-2' : 'px-3'" aria-label="Back-office">
      <!-- Accueil et À traiter -->
      <ul class="space-y-0.5">
        <li>
          <NuxtLink to="/admin" :class="classeLien(estAccueil)" :title="replie ? 'Accueil' : undefined">
            <font-awesome-icon :icon="['fas', 'gauge-high']" class="size-4 shrink-0" />
            <span v-if="!replie" class="flex-1">Accueil</span>
          </NuxtLink>
        </li>
        <li>
          <NuxtLink to="/admin/a-traiter" :class="classeLien(route.path === '/admin/a-traiter')" :title="replie ? `À traiter (${total})` : undefined">
            <span class="relative shrink-0">
              <font-awesome-icon :icon="['fas', 'inbox']" class="size-4" />
              <span v-if="replie && total > 0" class="absolute -end-2 -top-1.5 size-2 rounded-full bg-primary" />
            </span>
            <template v-if="!replie">
              <span class="flex-1">À traiter</span>
              <span v-if="total > 0" class="rounded-full bg-primary px-1.5 text-xs font-semibold leading-5 text-primary-content tabular-nums">{{ total }}</span>
            </template>
          </NuxtLink>
        </li>
      </ul>

      <!-- Épinglés -->
      <section v-if="epingles.length" class="mt-4">
        <h2 v-if="!replie" class="px-3 pb-1 text-xs font-semibold text-base-content/50">Épinglés</h2>
        <div v-else class="mx-2 mb-2 border-t border-base-300" />
        <ul class="space-y-0.5">
          <li v-for="e in epingles" :key="`ep-${e.route}`" class="group relative">
            <NuxtLink :to="e.route" :class="classeLien(estActive(e.route))" :title="replie ? e.libelle : undefined">
              <font-awesome-icon :icon="['fas', e.icone]" class="size-3.5 shrink-0" />
              <template v-if="!replie">
                <span class="flex-1 truncate">{{ e.libelle }}</span>
                <CompteurFile :nombre="nombre(e.file)" />
              </template>
            </NuxtLink>
          </li>
        </ul>
      </section>

      <!-- Espaces -->
      <section v-for="espace in ESPACES_ADMIN" :key="espace.cle" class="mt-4">
        <!-- Menu replié : une icône par espace, qui le déplie dans le menu. -->
        <button
          v-if="replie"
          type="button"
          :class="classeLien(espaceActif === espace.cle)"
          :title="`${espace.libelle}${compteEspace(espace) ? ` (${compteEspace(espace)})` : ''}`"
          @click="ouvrirDepuisReplie(espace.cle)"
        >
          <span class="relative shrink-0">
            <font-awesome-icon :icon="['fas', espace.icone]" class="size-4" />
            <span v-if="compteEspace(espace) > 0" class="absolute -end-2 -top-1.5 size-2 rounded-full bg-primary" />
          </span>
        </button>

        <template v-else>
          <button
            type="button"
            class="flex w-full items-center gap-2.5 rounded px-3 py-1.5 text-start text-sm font-semibold text-base-content/80 transition-colors hover:bg-base-300/60"
            :aria-expanded="ouverts.has(espace.cle)"
            @click="basculerEspace(espace.cle)"
          >
            <font-awesome-icon :icon="['fas', espace.icone]" class="size-3.5 shrink-0 text-base-content/50" />
            <span class="flex-1">{{ espace.libelle }}</span>
            <span v-if="compteEspace(espace) > 0" class="text-xs font-semibold text-primary tabular-nums">{{ compteEspace(espace) }}</span>
            <font-awesome-icon
              :icon="['fas', 'chevron-down']"
              class="size-2.5 text-base-content/40 transition-transform duration-150"
              :class="{ '-rotate-90': !ouverts.has(espace.cle) }"
            />
          </button>

          <div v-show="ouverts.has(espace.cle)" class="mt-1 space-y-2">
            <div v-for="groupe in espace.groupes" :key="groupe.libelle">
              <p v-if="espace.groupes.length > 1" class="px-3 pb-0.5 pt-1 text-xs text-base-content/50">{{ groupe.libelle }}</p>
              <ul class="space-y-0.5">
                <li v-for="e in groupe.entrees" :key="e.route" class="group relative">
                  <NuxtLink :to="e.route" :class="classeLien(estActive(e.route), true)">
                    <font-awesome-icon :icon="['fas', e.icone]" class="size-3.5 shrink-0 opacity-70" />
                    <span class="flex-1 truncate">{{ e.libelle }}</span>
                    <CompteurFile :nombre="nombre(e.file)" />
                  </NuxtLink>
                  <button
                    type="button"
                    class="absolute end-1 top-1/2 -translate-y-1/2 rounded p-1 text-base-content/40 opacity-0 transition-opacity hover:text-primary focus-visible:opacity-100 group-hover:opacity-100"
                    :class="{ '!opacity-100 text-primary': estEpingle(e.route) }"
                    :aria-label="estEpingle(e.route) ? `Détacher ${e.libelle}` : `Épingler ${e.libelle}`"
                    :title="estEpingle(e.route) ? 'Détacher' : 'Épingler en tête du menu'"
                    @click.prevent="basculerEpingle(e.route)"
                  >
                    <font-awesome-icon :icon="['fas', 'thumbtack']" class="size-3" />
                  </button>
                </li>
              </ul>
            </div>
          </div>
        </template>
      </section>
    </nav>

    <div class="shrink-0 border-t border-base-300 p-2">
      <button
        v-if="replie"
        type="button"
        :class="classeLien(false)"
        aria-label="Déplier le menu"
        title="Déplier le menu"
        @click="emit('basculer')"
      >
        <font-awesome-icon :icon="['fas', 'angles-right']" class="size-4" />
      </button>
      <NuxtLink to="/" :class="classeLien(false)" :title="replie ? 'Retour au site' : undefined">
        <font-awesome-icon :icon="['fas', 'earth-africa']" class="size-4 shrink-0" />
        <span v-if="!replie">Retour au site</span>
      </NuxtLink>
    </div>
  </aside>
</template>

<script setup lang="ts">
import { ESPACES_ADMIN, ENTREES_ADMIN, entreePourChemin, type EspaceAdmin } from '~/utils/navigationAdmin'

const props = defineProps<{ replie?: boolean }>()
const emit = defineEmits<{ basculer: [] }>()

const route = useRoute()
const { nombre, total } = useAdminATraiter()

// Pastille d'une entrée : rien quand la file est à jour.
const CompteurFile = defineComponent({
  props: { nombre: { type: Number, default: 0 } },
  setup: p => () =>
    p.nombre > 0
      ? h('span', { class: 'rounded-full bg-primary/10 px-1.5 text-xs font-semibold leading-5 text-primary tabular-nums' }, String(p.nombre))
      : null,
})

const estAccueil = computed(() => route.path === '/admin' || route.path === '/admin/')
const entreeActive = computed(() => entreePourChemin(route.path))
const estActive = (r: string) => entreeActive.value?.route === r
const espaceActif = computed(() => entreeActive.value?.espace.cle ?? null)

const classeLien = (actif: boolean, enfant = false) => [
  'flex w-full items-center gap-3 rounded text-sm transition-colors duration-150',
  props.replie ? 'justify-center px-0 py-2' : enfant ? 'py-1.5 ps-3 pe-7' : 'px-3 py-2',
  actif ? 'bg-primary/10 font-semibold text-primary' : 'text-base-content/80 hover:bg-base-300/60 hover:text-base-content',
]

const compteEspace = (espace: EspaceAdmin) =>
  espace.groupes.reduce((s, g) => s + g.entrees.reduce((t, e) => t + nombre(e.file), 0), 0)

// ── Espaces ouverts, gardés sur l'appareil ─────────────────────────────────
const CLE_OUVERTS = 'admin-menu-espaces'
const ouverts = ref<Set<string>>(new Set())

const enregistrerOuverts = () => localStorage.setItem(CLE_OUVERTS, JSON.stringify([...ouverts.value]))
const basculerEspace = (cle: string) => {
  const s = new Set(ouverts.value)
  if (s.has(cle)) s.delete(cle)
  else s.add(cle)
  ouverts.value = s
  enregistrerOuverts()
}
const ouvrirDepuisReplie = (cle: string) => {
  ouverts.value = new Set([...ouverts.value, cle])
  enregistrerOuverts()
  emit('basculer')
}

// L'espace de la page affichée est toujours ouvert.
watch(espaceActif, cle => {
  if (cle && !ouverts.value.has(cle)) ouverts.value = new Set([...ouverts.value, cle])
})

// ── Épingles ───────────────────────────────────────────────────────────────
const CLE_EPINGLES = 'admin-menu-epingles'
const MAX_EPINGLES = 6
const routesEpinglees = ref<string[]>([])
const epingles = computed(() =>
  routesEpinglees.value.map(r => ENTREES_ADMIN.find(e => e.route === r)).filter(e => !!e),
)
const estEpingle = (r: string) => routesEpinglees.value.includes(r)
const basculerEpingle = (r: string) => {
  routesEpinglees.value = estEpingle(r)
    ? routesEpinglees.value.filter(x => x !== r)
    : [...routesEpinglees.value, r].slice(-MAX_EPINGLES)
  localStorage.setItem(CLE_EPINGLES, JSON.stringify(routesEpinglees.value))
}

const lire = (cle: string): string[] => {
  try {
    const v = JSON.parse(localStorage.getItem(cle) ?? '[]')
    return Array.isArray(v) ? v.filter((x): x is string => typeof x === 'string') : []
  } catch {
    return []
  }
}

onMounted(() => {
  ouverts.value = new Set(lire(CLE_OUVERTS))
  if (espaceActif.value) ouverts.value.add(espaceActif.value)
  routesEpinglees.value = lire(CLE_EPINGLES).filter(r => ENTREES_ADMIN.some(e => e.route === r))
})
</script>

<style scoped>
.scrollbar-thin {
  scrollbar-width: thin;
  scrollbar-color: color-mix(in oklab, var(--color-base-content) 15%, transparent) transparent;
}
</style>
