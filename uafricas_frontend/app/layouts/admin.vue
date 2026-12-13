<template>
  <div class="drawer lg:drawer-open">
    <input id="admin-drawer" v-model="tiroirOuvert" type="checkbox" class="drawer-toggle" />

    <!-- Contenu principal -->
    <div class="drawer-content flex flex-col min-h-screen bg-base-100">
      <!-- Top bar mobile + desktop -->
      <header class="navbar bg-base-100 border-b border-base-200 sticky top-0 z-30 px-4 lg:px-6">
        <!-- Bouton hamburger mobile -->
        <div class="flex-none lg:hidden">
          <label for="admin-drawer" class="btn btn-square btn-ghost btn-sm">
            <font-awesome-icon :icon="['fas', 'bars']" class="w-5 h-5" />
          </label>
        </div>

        <!-- Fil d'Ariane tiré de la navigation (`useAdminFilAriane`) -->
        <nav class="min-w-0 flex-1 ms-2 lg:ms-0" aria-label="Fil d'Ariane">
          <ol class="flex min-w-0 items-center gap-1.5 text-sm">
            <li class="hidden shrink-0 sm:block">
              <NuxtLink to="/admin" class="text-base-content/60 hover:text-primary">Admin</NuxtLink>
            </li>
            <li
              v-for="(m, i) in filAriane"
              :key="i"
              class="flex min-w-0 items-center gap-1.5"
              :class="classeMaillon(i)"
            >
              <span class="shrink-0 text-base-content/30" :class="classeSeparateur(i)" aria-hidden="true">
                <font-awesome-icon :icon="['fas', 'chevron-right']" class="size-2.5" />
              </span>
              <NuxtLink v-if="m.vers" :to="m.vers" class="truncate text-base-content/60 hover:text-primary">{{ m.libelle }}</NuxtLink>
              <span v-else class="truncate" :class="i === filAriane.length - 1 ? 'font-semibold' : 'text-base-content/60'" :aria-current="i === filAriane.length - 1 ? 'page' : undefined">{{ m.libelle }}</span>
            </li>
          </ol>
        </nav>

        <!-- Actions header. Alignées sur celles du site : mêmes composants,
             pas une seconde implémentation. La barre du back-office portait
             une cloche DÉCORATIVE — un `<button>` sans gestionnaire, avec une
             pastille toujours allumée quel qu'en soit le nombre — et un menu
             dont l'entrée « Paramètres » menait à `/admin`, la page où l'on
             se trouvait déjà. -->
        <div class="flex-none flex items-center gap-2">
          <!-- Recherche globale, la même fenêtre que sur le site : un
               administrateur cherche les mêmes contenus que les autres, il n'a
               pas à repasser côté public pour cela. -->
          <button
            type="button"
            class="hidden md:flex h-9 w-56 xl:w-64 shrink-0 items-center gap-2 rounded border border-base-300 bg-base-200 px-3 text-start transition-colors hover:border-primary"
            aria-label="Aller à un écran ou rechercher"
            @click="rechercheOuverte = true"
          >
            <font-awesome-icon :icon="['fas', 'magnifying-glass']" class="w-3.5 h-3.5 shrink-0 text-base-content/40" />
            <span class="min-w-0 flex-1 truncate text-sm text-base-content/50">Aller à… ou rechercher</span>
            <kbd class="kbd kbd-xs">{{ raccourci }}</kbd>
          </button>

          <button
            type="button"
            class="btn btn-ghost btn-circle btn-sm md:hidden"
            aria-label="Rechercher"
            @click="rechercheOuverte = true"
          >
            <font-awesome-icon :icon="['fas', 'magnifying-glass']" class="w-4 h-4" />
          </button>

          <!-- Cloche RÉELLE : compteur de non-lus, liste, marquage lu. -->
          <LayoutClocheNotifications />

          <!-- Menu du compte : la photo et le nom du membre connecté, et les
               mêmes entrées que la barre du site, plus le retour au site. -->
          <div class="dropdown dropdown-end">
            <div tabindex="0" role="button" class="btn btn-ghost btn-sm gap-2 px-2">
              <img
                v-if="photo"
                :src="photo"
                :alt="''"
                class="size-7 shrink-0 rounded-full object-cover"
              />
              <span v-else class="grid size-7 shrink-0 place-items-center rounded-full bg-primary/10 text-primary">
                <font-awesome-icon :icon="['fas', 'user']" class="w-3 h-3" />
              </span>
              <span class="hidden max-w-32 truncate text-sm font-medium lg:inline">{{ nomAffiche }}</span>
              <font-awesome-icon :icon="['fas', 'chevron-down']" class="w-3 h-3 opacity-60" />
            </div>
            <ul tabindex="0" class="dropdown-content menu bg-base-100 rounded-box z-[1] w-56 p-2 shadow-md border border-base-300 mt-2">
              <li v-for="lien in liensCompte" :key="lien.vers">
                <NuxtLink :to="lien.vers" class="flex items-center gap-2">
                  <font-awesome-icon :icon="lien.icone" class="w-3.5 h-3.5 opacity-60" />
                  {{ lien.libelle }}
                </NuxtLink>
              </li>
              <li class="border-t border-base-200 mt-1 pt-1">
                <NuxtLink to="/" class="flex items-center gap-2">
                  <font-awesome-icon :icon="['fas', 'earth-africa']" class="w-3.5 h-3.5 opacity-60" />
                  Retour au site
                </NuxtLink>
              </li>
              <li>
                <button type="button" class="flex items-center gap-2 text-error" @click="seDeconnecter">
                  <font-awesome-icon :icon="['fas', 'right-from-bracket']" class="w-3.5 h-3.5 opacity-60" />
                  Se déconnecter
                </button>
              </li>
            </ul>
          </div>
        </div>
      </header>

      <!-- Contenu de la page -->
      <main class="flex-1 p-4 lg:p-6">
        <slot />
      </main>
    </div>

    <LayoutRecherchePopup
      :ouvert="rechercheOuverte"
      :ecrans="ecransRecherche"
      ecrans-titre="Écrans du back-office"
      :raccourcis="raccourcisRecherche"
      :raccourcis-titre="raccourcisRecherche.length ? 'À traiter' : undefined"
      @fermer="rechercheOuverte = false"
    />

    <!-- Sidebar (drawer) -->
    <div class="drawer-side z-40">
      <label for="admin-drawer" aria-label="Fermer le menu" class="drawer-overlay"></label>
      <div class="h-full w-72 transition-[width] duration-200 ease-out motion-reduce:transition-none" :class="{ 'lg:w-16': replie }">
        <AdminSidebar :replie="replie && estGrandEcran" @basculer="basculerMenu" />
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { useUserStore } from '~/stores/user'
import { NAV_COMPTE } from '~/utils/navigation-compte'
import { ENTREES_ADMIN } from '~/utils/navigationAdmin'

const route = useRoute()
const userStore = useUserStore()
const { logout } = useAuth()

const nomAffiche = computed(() => userStore.fullName || userStore.displayName || 'Mon compte')
// `urlMedia` et non le chemin brut : le backend renvoie du relatif, servi sur
// SON port.
const photo = computed(() => urlMedia(userStore.user?.photo_url))

// La même source que la barre du site : deux listes auraient divergé.
const liensCompte = computed(() => NAV_COMPTE.filter(e => e.dansLeMenu))

const seDeconnecter = async () => {
  await logout()
}

// ── Recherche globale ─────────────────────────────────────────────────────
const rechercheOuverte = ref(false)
const raccourci = ref('Ctrl K')

const surRaccourciRecherche = (e: KeyboardEvent) => {
  if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'k') {
    e.preventDefault()
    rechercheOuverte.value = true
  }
}

onMounted(() => {
  document.addEventListener('keydown', surRaccourciRecherche)
  if (/Mac|iPhone|iPad/.test(navigator.platform || navigator.userAgent)) {
    raccourci.value = '⌘K'
  }
})
onBeforeUnmount(() => document.removeEventListener('keydown', surRaccourciRecherche))

// ── Fil d'Ariane, compteurs, menu replié ───────────────────────────────────
const filAriane = useAdminFilAriane()
// Écran étroit : la page d'abord, puis son entrée du menu, puis l'espace.
const classeMaillon = (i: number) => {
  const dernier = filAriane.value.length - 1
  if (i === dernier) return 'min-w-0'
  if (i === dernier - 1) return 'hidden md:flex min-w-0 max-w-[40%]'
  return 'hidden xl:flex shrink-0'
}
// Le séparateur suit la visibilité de ce qui le précède (« Admin » dès 640 px).
const classeSeparateur = (i: number) => {
  if (i === 0) return 'hidden sm:inline'
  return i - 1 === filAriane.value.length - 2 ? 'hidden md:inline' : 'hidden xl:inline'
}
const { rafraichir, enAttente, nombre } = useAdminATraiter()

// Les compteurs sont relus à chaque écran : on en change souvent après avoir
// traité un élément (au plus toutes les 30 s, cf. `useAdminATraiter`).
// Sur téléphone, le menu se referme une fois l'écran choisi.
const tiroirOuvert = ref(false)
watch(() => route.path, () => {
  tiroirOuvert.value = false
  rafraichir()
}, { immediate: true })
onMounted(() => rafraichir(true))
watch(() => userStore.accessToken, jeton => { if (jeton) rafraichir(true) })

const CLE_REPLIE = 'admin-menu-replie'
const replie = ref(false)
const estGrandEcran = ref(true)
let requeteEcran: MediaQueryList | null = null
const surEcran = () => { estGrandEcran.value = !!requeteEcran?.matches }
const basculerMenu = () => {
  replie.value = !replie.value
  localStorage.setItem(CLE_REPLIE, replie.value ? '1' : '0')
}
onMounted(() => {
  replie.value = localStorage.getItem(CLE_REPLIE) === '1'
  requeteEcran = window.matchMedia('(min-width: 1024px)')
  surEcran()
  requeteEcran.addEventListener('change', surEcran)
})
onBeforeUnmount(() => requeteEcran?.removeEventListener('change', surEcran))

// ── ⌘K : les écrans d'abord, puis les contenus du site ────────────────────
const ecransRecherche = computed(() =>
  ENTREES_ADMIN.map(e => ({
    libelle: e.libelle,
    lien: e.route,
    icone: `fa-solid fa-${e.icone}`,
    sousTexte: nombre(e.file) > 0 ? `${e.espace.libelle} · ${nombre(e.file)} en attente` : `${e.espace.libelle} · ${e.groupe.libelle}`,
    motsCles: [e.groupe.libelle, ...(e.motsCles ?? [])].join(' '),
  })),
)
// Fenêtre vide : les files qui attendent, plutôt que les rubriques du site.
const raccourcisRecherche = computed(() =>
  enAttente.value.slice(0, 6).map(({ entree, file }) => ({
    libelle: entree.libelle,
    lien: entree.route,
    icone: `fa-solid fa-${entree.icone}`,
    sousTexte: String(file.nombre),
  })),
)
</script>
