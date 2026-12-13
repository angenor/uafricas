<script setup lang="ts">
import { ESPACES_ADMIN, FILES_ADMIN, lienFile } from '~/utils/navigationAdmin'

definePageMeta({ layout: 'admin', middleware: ['admin'] })
useHead({ title: 'À traiter, Admin' })

const { files, erreur, rafraichir, total, enAttente, plusAncien, charge } = useAdminATraiter()
onMounted(() => rafraichir(true))

// Une montre qui avance : « depuis 3 h » reste juste si la page reste ouverte.
const maintenant = ref(Date.now())
let minuterie: ReturnType<typeof setInterval> | undefined
onMounted(() => { minuterie = setInterval(() => { maintenant.value = Date.now() }, 60_000) })
onBeforeUnmount(() => clearInterval(minuterie))

/** Plus de 48 h d'attente : la file passe en tête de sa section, en couleur. */
const SEUIL_RETARD_MS = 48 * 3_600_000
const enRetard = (iso: string | null) => !!iso && maintenant.value - new Date(iso).getTime() > SEUIL_RETARD_MS

const sections = computed(() =>
  ESPACES_ADMIN
    .map(espace => ({
      espace,
      lignes: enAttente.value
        .filter(x => x.entree.espace.cle === espace.cle)
        .sort((a, b) => (a.file.plus_ancien ?? '').localeCompare(b.file.plus_ancien ?? '')),
    }))
    .filter(s => s.lignes.length),
)

const aJour = computed(() => {
  const vides = new Set(files.value.filter(f => f.nombre === 0).map(f => f.cle))
  return FILES_ADMIN.filter(e => vides.has(e.file))
})

const phrase = (n: number, attente?: [string, string]) => `${n} ${attente ? (n > 1 ? attente[1] : attente[0]) : 'en attente'}`
</script>

<template>
  <div class="mx-auto max-w-4xl space-y-6">
    <header class="flex flex-wrap items-end justify-between gap-3">
      <div>
        <h1 class="font-display text-2xl">À traiter</h1>
        <p v-if="!charge" class="mt-1 text-base-content/60">Lecture des files…</p>
        <p v-else-if="total > 0" class="mt-1 text-base-content/70">
          <span class="font-semibold text-base-content tabular-nums">{{ total }}</span>
          {{ total > 1 ? 'éléments attendent' : 'élément attend' }} une décision ;
          le plus ancien attend {{ ageAttente(plusAncien, maintenant) }}.
        </p>
        <p v-else class="mt-1 text-base-content/70">Toutes les files sont à jour.</p>
      </div>
      <button type="button" class="btn btn-sm btn-outline" @click="rafraichir(true)">
        <font-awesome-icon :icon="['fas', 'arrows-rotate']" class="size-3.5" />
        Actualiser
      </button>
    </header>

    <div v-if="erreur" role="alert" class="alert alert-error">
      <span>Les files n'ont pas pu être lues.</span>
      <button type="button" class="btn btn-sm" @click="rafraichir(true)">Réessayer</button>
    </div>

    <!-- Squelette au premier chargement -->
    <div v-if="!charge && !erreur" class="space-y-2">
      <div v-for="n in 4" :key="n" class="h-14 animate-pulse rounded-box bg-base-200" />
    </div>

    <section v-for="s in sections" :key="s.espace.cle" class="rounded-box border border-base-300 bg-base-100">
      <h2 class="flex items-center gap-2 border-b border-base-300 px-4 py-2.5 text-sm font-semibold text-base-content/70">
        <font-awesome-icon :icon="['fas', s.espace.icone]" class="size-3.5" />
        {{ s.espace.libelle }}
      </h2>
      <ul class="divide-y divide-base-300">
        <li v-for="{ entree, file } in s.lignes" :key="entree.route">
          <NuxtLink :to="lienFile(entree)" class="group flex items-center gap-4 px-4 py-3 transition-colors hover:bg-base-200">
            <span class="grid size-9 shrink-0 place-items-center rounded bg-primary/10 text-primary">
              <font-awesome-icon :icon="['fas', entree.icone]" class="size-4" />
            </span>
            <span class="min-w-0 flex-1">
              <span class="block font-semibold">{{ phrase(file.nombre, entree.attente) }}</span>
              <span class="block text-sm text-base-content/60">{{ entree.groupe.libelle }} · {{ entree.libelle }}</span>
              <span class="block text-sm sm:hidden" :class="enRetard(file.plus_ancien) ? 'font-semibold text-error' : 'text-base-content/60'">
                {{ ageAttente(file.plus_ancien, maintenant) }}
              </span>
            </span>
            <span
              class="hidden shrink-0 text-sm tabular-nums sm:inline"
              :class="enRetard(file.plus_ancien) ? 'font-semibold text-error' : 'text-base-content/60'"
            >
              <font-awesome-icon v-if="enRetard(file.plus_ancien)" :icon="['fas', 'clock']" class="me-1 size-3" />
              {{ ageAttente(file.plus_ancien, maintenant) }}
            </span>
            <font-awesome-icon :icon="['fas', 'chevron-right']" class="size-3 shrink-0 text-base-content/30 group-hover:text-primary" />
          </NuxtLink>
        </li>
      </ul>
    </section>

    <section v-if="charge && aJour.length" class="text-sm text-base-content/60">
      <h2 class="mb-2 font-semibold">À jour</h2>
      <ul class="flex flex-wrap gap-x-4 gap-y-1">
        <li v-for="e in aJour" :key="e.route">
          <NuxtLink :to="e.route" class="hover:text-primary hover:underline">
            <font-awesome-icon :icon="['fas', 'check']" class="me-1 size-3 text-success" />{{ e.libelle }}
          </NuxtLink>
        </li>
      </ul>
    </section>
  </div>
</template>
