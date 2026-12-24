<script setup lang="ts">
import { lienFile } from '~/utils/navigationAdmin'
import { useUserStore } from '~/stores/user'

/**
 * Accueil « Aujourd'hui » du back-office : il répond à la question du matin,
 * « qu'est-ce qui m'attend ? ». Les files de modération d'abord, chacune
 * ouvrant sa liste déjà filtrée ; puis la semaine en trois chiffres et les
 * rendez-vous à venir. Les totaux par module vivent sur /admin/statistiques.
 */
definePageMeta({ layout: 'admin', middleware: ['admin'] })
useHead({ title: "Aujourd'hui, Admin" })

interface RendezVous { genre: string, titre: string, quand: string, lien: string }
interface Aujourdhui {
  semaine: { inscriptions: number, inscriptions_precedente: number, parties: number, factchecks_publies: number }
  a_venir: RendezVous[]
}

const userStore = useUserStore()
const { adminFetch } = useAdmin()
const { estAdministrateur, espaces } = useAccesAdmin()
const { erreur: erreurFiles, rafraichir, total, enAttente, plusAncien, charge } = useAdminATraiter()

const jour = ref<Aujourdhui | null>(null)
const erreurJour = ref(false)

const chargerJour = async () => {
  // Chiffres de toute la plateforme : réservés aux administrateurs.
  if (!estAdministrateur.value) return
  erreurJour.value = false
  try {
    const r = await adminFetch<{ data: Aujourdhui | null }>('/api/admin/aujourdhui')
    jour.value = r.data
  }
  catch {
    erreurJour.value = true
  }
}

onMounted(() => {
  rafraichir(true)
  chargerJour()
})
// Le jeton arrive parfois après le montage (session restaurée).
watch(() => userStore.accessToken, (t) => { if (t && !jour.value) chargerJour() })

const maintenant = ref(Date.now())
let minuterie: ReturnType<typeof setInterval> | undefined
onMounted(() => { minuterie = setInterval(() => { maintenant.value = Date.now() }, 60_000) })
onBeforeUnmount(() => clearInterval(minuterie))

const SEUIL_RETARD_MS = 48 * 3_600_000
const enRetard = (iso: string | null) => !!iso && maintenant.value - new Date(iso).getTime() > SEUIL_RETARD_MS

/** Les tuiles : les plus anciennes d'abord, car ce sont elles qui pressent. */
const tuiles = computed(() =>
  [...enAttente.value].sort((a, b) => (a.file.plus_ancien ?? '9').localeCompare(b.file.plus_ancien ?? '9')),
)

const prenom = computed(() => userStore.user?.prenom || '')

const phrase = (n: number, attente?: [string, string]) =>
  `${n} ${attente ? (n > 1 ? attente[1] : attente[0]) : 'en attente'}`

// ── La semaine ─────────────────────────────────────────────
const evolution = computed(() => {
  const s = jour.value?.semaine
  if (!s || !s.inscriptions_precedente) return null
  const pct = Math.round(((s.inscriptions - s.inscriptions_precedente) / s.inscriptions_precedente) * 100)
  return `${pct > 0 ? '+' : ''}${pct} % sur la semaine d'avant`
})

const nombre = (n: number) => n.toLocaleString('fr-FR')

// ── À venir ────────────────────────────────────────────────
const ICONES: Record<string, string> = {
  journee: 'calendar-day',
  quiz: 'circle-question',
  direct: 'tower-broadcast',
  saison: 'trophy',
  concours: 'image',
  evenement: 'calendar',
}

const quand = (iso: string, genre: string) => {
  const d = new Date(iso)
  const auj = new Date(maintenant.value)
  const memeJour = (a: Date, b: Date) => a.toDateString() === b.toDateString()
  const demain = new Date(auj); demain.setDate(auj.getDate() + 1)
  const heure = d.toLocaleTimeString('fr-FR', { hour: '2-digit', minute: '2-digit' }).replace(':', ' h ')
  // Une journée dure tout le jour : pas d'heure.
  const avecHeure = genre !== 'journee'
  if (memeJour(d, auj)) return avecHeure ? `aujourd'hui à ${heure}` : "aujourd'hui"
  if (memeJour(d, demain)) return avecHeure ? `demain à ${heure}` : 'demain'
  const date = d.toLocaleDateString('fr-FR', { weekday: 'long', day: 'numeric', month: 'long' })
  return avecHeure ? `${date} à ${heure}` : date
}
</script>

<template>
  <div class="mx-auto max-w-5xl space-y-8">
    <!-- Ce qui attend -->
    <header>
      <h1 class="font-display text-2xl">
        {{ prenom ? `Bonjour ${prenom},` : 'Bonjour,' }}
        <template v-if="charge && total > 0">
          <span class="tabular-nums">{{ nombre(total) }}</span>
          {{ total > 1 ? 'éléments vous attendent' : 'élément vous attend' }}
        </template>
        <template v-else-if="charge">
          rien ne vous attend
        </template>
      </h1>
      <p class="mt-1 text-base-content/70">
        <template v-if="!charge && !erreurFiles">Lecture des files…</template>
        <template v-else-if="total > 0">
          Le plus ancien attend {{ ageAttente(plusAncien, maintenant) }}.
        </template>
        <template v-else-if="charge">
          Toutes les files de modération sont à jour.
        </template>
      </p>
    </header>

    <div v-if="erreurFiles" role="alert" class="alert alert-error">
      <span>Les files à traiter n'ont pas pu être lues.</span>
      <button type="button" class="btn btn-sm" @click="rafraichir(true)">Réessayer</button>
    </div>

    <section aria-labelledby="titre-files">
      <h2 id="titre-files" class="sr-only">Files à traiter</h2>

      <div v-if="!charge && !erreurFiles" class="grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
        <div v-for="n in 6" :key="n" class="skeleton h-20" />
      </div>

      <ul v-else-if="tuiles.length" class="grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
        <li v-for="{ entree, file } in tuiles" :key="entree.route">
          <NuxtLink
            :to="lienFile(entree)"
            class="flex h-full items-start gap-3 rounded-box border border-base-300 bg-base-100 p-4 transition-colors hover:border-primary"
          >
            <span class="grid size-9 shrink-0 place-items-center rounded bg-primary/10 text-primary">
              <font-awesome-icon :icon="['fas', entree.icone]" class="size-4" />
            </span>
            <span class="min-w-0">
              <span class="block font-semibold leading-snug">{{ phrase(file.nombre, entree.attente) }}</span>
              <span
                v-if="file.plus_ancien"
                class="mt-0.5 block text-sm"
                :class="enRetard(file.plus_ancien) ? 'text-error' : 'text-base-content/60'"
              >
                {{ ageAttente(file.plus_ancien, maintenant) }}
              </span>
            </span>
          </NuxtLink>
        </li>
      </ul>

      <p v-else-if="charge" class="rounded-box border border-base-300 bg-base-100 px-4 py-6 text-center text-base-content/70">
        <font-awesome-icon icon="check" class="me-1 text-success" />
        Aucune décision en attente.
      </p>

      <p v-if="tuiles.length" class="mt-3 text-sm">
        <NuxtLink to="/admin/a-traiter" class="link link-hover text-primary">Voir toutes les files, par espace</NuxtLink>
      </p>
    </section>

    <!-- Modérateur d'un module : ses écrans, à la place des chiffres généraux -->
    <section v-if="!estAdministrateur" aria-labelledby="titre-ecrans">
      <h2 id="titre-ecrans" class="text-sm font-semibold text-base-content/70">Vos écrans</h2>
      <ul class="mt-3 grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
        <template v-for="espace in espaces" :key="espace.cle">
          <template v-for="groupe in espace.groupes" :key="groupe.libelle">
            <li v-for="e in groupe.entrees" :key="e.route">
              <NuxtLink
                :to="e.route"
                class="flex h-full items-center gap-3 rounded-box border border-base-300 bg-base-100 p-4 transition-colors hover:border-primary"
              >
                <font-awesome-icon :icon="['fas', e.icone]" class="size-4 shrink-0 text-primary" />
                <span class="min-w-0">
                  <span class="block font-semibold leading-snug">{{ e.libelle }}</span>
                  <span class="block text-sm text-base-content/60">{{ groupe.libelle }}</span>
                </span>
              </NuxtLink>
            </li>
          </template>
        </template>
      </ul>
    </section>

    <div v-else class="grid gap-6 lg:grid-cols-2">
      <!-- Cette semaine -->
      <section class="rounded-box border border-base-300 bg-base-100 p-5" aria-labelledby="titre-semaine">
        <h2 id="titre-semaine" class="text-sm font-semibold text-base-content/70">Ces 7 derniers jours</h2>

        <div v-if="erreurJour" class="mt-3 text-sm text-error">
          Chiffres indisponibles.
          <button type="button" class="link" @click="chargerJour">Réessayer</button>
        </div>
        <div v-else-if="!jour" class="mt-3 space-y-2">
          <div v-for="n in 3" :key="n" class="skeleton h-6" />
        </div>
        <dl v-else class="mt-3 divide-y divide-base-300">
          <div class="flex items-baseline justify-between gap-3 py-2">
            <dt>Inscriptions</dt>
            <dd class="text-end">
              <span class="font-semibold tabular-nums">{{ nombre(jour.semaine.inscriptions) }}</span>
              <span v-if="evolution" class="block text-xs text-base-content/60">{{ evolution }}</span>
            </dd>
          </div>
          <div class="flex items-baseline justify-between gap-3 py-2">
            <dt>Parties jouées</dt>
            <dd class="font-semibold tabular-nums">{{ nombre(jour.semaine.parties) }}</dd>
          </div>
          <div class="flex items-baseline justify-between gap-3 py-2">
            <dt>Afrofactcheck publiés</dt>
            <dd class="font-semibold tabular-nums">{{ nombre(jour.semaine.factchecks_publies) }}</dd>
          </div>
        </dl>
        <NuxtLink to="/admin/statistiques" class="link link-hover mt-3 inline-block text-sm text-primary">
          Toutes les statistiques
        </NuxtLink>
      </section>

      <!-- À venir -->
      <section class="rounded-box border border-base-300 bg-base-100 p-5" aria-labelledby="titre-venir">
        <h2 id="titre-venir" class="text-sm font-semibold text-base-content/70">À venir, sur deux semaines</h2>

        <div v-if="!jour && !erreurJour" class="mt-3 space-y-2">
          <div v-for="n in 3" :key="n" class="skeleton h-6" />
        </div>
        <p v-else-if="jour && !jour.a_venir.length" class="mt-3 text-base-content/70">
          Aucun rendez-vous programmé.
          <NuxtLink to="/admin/activites/journees" class="link link-hover text-primary">Programmer une journée</NuxtLink>
        </p>
        <ul v-else-if="jour" class="mt-2 divide-y divide-base-300">
          <li v-for="r in jour.a_venir" :key="`${r.lien}-${r.quand}`">
            <NuxtLink :to="r.lien" class="-mx-2 flex items-start gap-3 rounded px-2 py-2 hover:bg-base-200">
              <font-awesome-icon :icon="['fas', ICONES[r.genre] || 'calendar']" class="mt-1 size-3.5 shrink-0 text-base-content/50" />
              <span class="min-w-0">
                <span class="block truncate">{{ r.titre }}</span>
                <span class="block text-sm text-base-content/60">{{ quand(r.quand, r.genre) }}</span>
              </span>
            </NuxtLink>
          </li>
        </ul>
      </section>
    </div>
  </div>
</template>
