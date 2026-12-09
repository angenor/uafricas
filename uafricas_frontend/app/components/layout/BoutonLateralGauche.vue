<template>
  <div>
    <!-- Barre latérale -->
    <div
      :class="state.show ? 'left-5' : '-left-24'"
      class="fixed top-40 z-60 transition-all duration-300 rounded-full border border-white bg-custom-chocolat/80 h-100 w-24 whitespace-nowrap leading-none"
    >
      <!-- Bouton toggle -->
      <button
        @click="toggleSidebar"
        :class="state.show ? 'ml-6 w-12 h-12' : 'ml-20 w-14 h-14 rotate-180'"
        class="rounded-full hover:text-indigo-800 bg-gray-500/40 -mt-4 cursor-pointer transition-all duration-300 flex items-center justify-center"
        :aria-label="state.show ? t('coquille.lateral.fermer') : t('coquille.lateral.ouvrir')"
      >
        <font-awesome-icon
          :icon="state.show ? 'fa-solid fa-minus' : 'fa-solid fa-angle-left'"
          class="text-white text-xl"
        />
      </button>

      <!-- Menu items -->
      <LayoutSidebarItem
        v-for="item in menuItems"
        :key="item.id"
        :item="item"
        :active="state.pointer === item.id"
        @toggle="togglePointer(item.id)"
      />

      <!-- Soumettre un projet (lien direct) -->
      <NuxtLink to="/soumettre-projet" @click="state.pointer = null">
        <div class="text-white mt-6 whitespace-normal cursor-pointer hover:scale-110 transition-transform text-center">
          <img class="w-10 h-10 mx-auto" src="/icons/soumettre.png" :alt="t('coquille.lateral.soumettre_alt')" />
          <div class="text-xs mt-1 px-1 leading-tight">{{ t('coquille.lateral.soumettre') }}</div>
        </div>
      </NuxtLink>
    </div>

    <!-- Popups -->
    <Transition
      v-for="item in menuItems"
      :key="'popup-' + item.id"
      enter-active-class="transition-all duration-200 ease-out"
      enter-from-class="opacity-0 -translate-x-2 scale-95"
      enter-to-class="opacity-100 translate-x-0 scale-100"
      leave-active-class="transition-all duration-150 ease-in"
      leave-from-class="opacity-100 translate-x-0 scale-100"
      leave-to-class="opacity-0 -translate-x-2 scale-95"
    >
      <div
        v-if="state.show && state.pointer === item.id"
        :ref="(el) => { if (el) enregistrerPopup(el as HTMLElement) }"
        class="fixed left-30 z-70 w-72 rounded-xl shadow-xl border border-gray-100 overflow-hidden bg-white"
        :style="{ top: item.popupTop }"
      >
        <!-- En-tête avec gradient -->
        <div class="relative overflow-hidden" :class="item.gradient">
          <img
            v-if="item.image"
            :src="item.image"
            :alt="t(item.label)"
            class="absolute inset-0 w-full h-full object-cover opacity-30"
          />
          <div class="absolute inset-0 bg-black/10" />
          <div class="relative p-3.5 z-10">
            <p class="text-white font-bold text-sm drop-shadow-sm">{{ t(item.label) }}</p>
            <p class="text-white/80 text-[11px] mt-0.5 leading-snug">{{ t(item.description) }}</p>
          </div>
        </div>

        <!-- Liens -->
        <div data-liens class="p-1.5">
          <NuxtLink
            v-for="link in item.links"
            :key="link.to"
            :to="link.to"
            class="group flex items-start gap-3 px-3 py-2 rounded-lg hover:bg-gray-50 transition-all duration-150"
            @click="state.pointer = null"
          >
            <div class="shrink-0 w-7 h-7 rounded-md bg-orange-50 text-custom-chocolat flex items-center justify-center mt-0.5 group-hover:bg-green-50 group-hover:text-custom-green transition-colors duration-150">
              <font-awesome-icon :icon="link.icon" class="text-xs" />
            </div>
            <div class="min-w-0">
              <p class="text-sm font-medium text-gray-800 group-hover:text-custom-green transition-colors duration-150">
                {{ t(link.label) }}
              </p>
              <p class="text-[11px] text-gray-400 mt-0.5 leading-snug">{{ t(link.description) }}</p>
            </div>
          </NuxtLink>
        </div>
      </div>
    </Transition>
  </div>
</template>

<script setup lang="ts">
const route = useRoute()
const { t } = useI18n()
const isMobile = ref(false)

const isHomeRoute = computed(() =>
  route.name === 'index' || route.path === '/' || route.path === '/home'
)

const state = reactive({
  show: false,
  pointer: null as string | null,
})

const checkMobile = () => {
  isMobile.value = window.innerWidth < 768
}

onMounted(() => {
  checkMobile()
  window.addEventListener('resize', onResize)
  // Sur desktop + page d'accueil : ouvrir automatiquement
  state.show = isHomeRoute.value && !isMobile.value
})

onUnmounted(() => {
  window.removeEventListener('resize', onResize)
})

watch(isHomeRoute, (val) => {
  state.show = val && !isMobile.value
})

watch(isMobile, (mobile) => {
  if (mobile) {
    state.show = false
    state.pointer = null
  } else if (isHomeRoute.value) {
    state.show = true
  }
})

const toggleSidebar = () => {
  state.show = !state.show
  if (!state.show) state.pointer = null
}

const togglePointer = (id: string) => {
  state.pointer = state.pointer === id ? null : id
}

const MARGE = 16
const popupElRef = ref<HTMLElement | null>(null)

const recalculerPosition = () => {
  const el = popupElRef.value
  if (!el || !state.pointer) return

  const item = menuItems.find(m => m.id === state.pointer)
  if (!item) return

  // Reset styles avant mesure
  el.style.top = item.popupTop
  const liensDiv = el.querySelector('[data-liens]') as HTMLElement | null
  if (liensDiv) {
    liensDiv.style.maxHeight = ''
    liensDiv.style.overflowY = ''
  }

  requestAnimationFrame(() => {
    const rect = el.getBoundingClientRect()
    const hauteurDispo = window.innerHeight - 2 * MARGE

    if (rect.height > hauteurDispo) {
      // Mesurer la hauteur de l'en-tête avant de repositionner
      const headerHeight = liensDiv ? liensDiv.getBoundingClientRect().top - rect.top : 0
      el.style.top = `${MARGE}px`
      if (liensDiv) {
        liensDiv.style.maxHeight = `${hauteurDispo - headerHeight}px`
        liensDiv.style.overflowY = 'auto'
      }
    } else {
      const depassement = rect.bottom - window.innerHeight + MARGE
      if (depassement > 0) {
        el.style.top = `${Math.max(MARGE, rect.top - depassement)}px`
      }
    }
  })
}

const enregistrerPopup = (el: HTMLElement) => {
  popupElRef.value = el
  recalculerPosition()
}

const onResize = () => {
  checkMobile()
  if (popupElRef.value && state.pointer) {
    recalculerPosition()
  }
}

watch(() => state.pointer, (val) => {
  if (!val) popupElRef.value = null
})

interface MenuLink {
  label: string
  to: string
  description: string
  icon: string
}

interface MenuItem {
  id: string
  icon?: string
  iconImg?: string
  label: string
  description: string
  popupTop: string
  gradient: string
  image?: string
  links: MenuLink[]
}

/** `label` et `description` sont des CLÉS de traduction, traduites à l'affichage. */
const menuItems: MenuItem[] = [
  {
    id: 'attout',
    icon: 'fa-solid fa-table-cells-large',
    label: 'coquille.lateral.attout.label',
    description: 'coquille.lateral.attout.description',
    popupTop: '11rem',
    gradient: 'bg-linear-to-br from-amber-700 to-orange-900',
    image: '/images/danse-afrique.jpg',
    links: [
      { label: 'coquille.lateral.attout.liens.codi_moi.label', to: '/codi-moi', description: 'coquille.lateral.attout.liens.codi_moi.description', icon: 'fa-solid fa-book-open' },
      { label: 'coquille.lateral.attout.liens.afrolang.label', to: '/afrolang', description: 'coquille.lateral.attout.liens.afrolang.description', icon: 'fa-solid fa-language' },
      { label: 'coquille.lateral.attout.liens.liste.label', to: '/evenements/liste', description: 'coquille.lateral.attout.liens.liste.description', icon: 'fa-solid fa-calendar-days' },
      { label: 'coquille.lateral.attout.liens.centres.label', to: '/centres', description: 'coquille.lateral.attout.liens.centres.description', icon: 'fa-solid fa-earth-africa' },
      { label: 'coquille.lateral.attout.liens.marche_africain.label', to: '/marche-africain', description: 'coquille.lateral.attout.liens.marche_africain.description', icon: 'fa-solid fa-store' },
      { label: 'coquille.lateral.attout.liens.experts.label', to: '/experts', description: 'coquille.lateral.attout.liens.experts.description', icon: 'fa-solid fa-user-tie' },
      { label: 'coquille.lateral.attout.liens.opportunite_afrique.label', to: '/opportunite-afrique', description: 'coquille.lateral.attout.liens.opportunite_afrique.description', icon: 'fa-solid fa-briefcase' },
      { label: 'coquille.lateral.attout.liens.echanges_sabbatiques.label', to: '/echanges-sabbatiques', description: 'coquille.lateral.attout.liens.echanges_sabbatiques.description', icon: 'fa-solid fa-plane' },
      { label: 'coquille.lateral.attout.liens.numerique.label', to: '/bibliotheque/numerique', description: 'coquille.lateral.attout.liens.numerique.description', icon: 'fa-solid fa-display' },
      { label: 'coquille.lateral.attout.liens.mindshiftlab.label', to: '/mindshiftlab', description: 'coquille.lateral.attout.liens.mindshiftlab.description', icon: 'fa-solid fa-graduation-cap' },
      { label: 'coquille.lateral.attout.liens.gouvernance.label', to: '/universite/gouvernance', description: 'coquille.lateral.attout.liens.gouvernance.description', icon: 'fa-solid fa-scale-balanced' },
      { label: 'coquille.lateral.attout.liens.medias.label', to: '/medias', description: 'coquille.lateral.attout.liens.medias.description', icon: 'fa-solid fa-tv' },
      { label: 'coquille.lateral.attout.liens.africantives.label', to: '/africantives', description: 'coquille.lateral.attout.liens.africantives.description', icon: 'fa-solid fa-rocket' },
      { label: 'coquille.lateral.attout.liens.retrouve_amis.label', to: '/retrouve-amis', description: 'coquille.lateral.attout.liens.retrouve_amis.description', icon: 'fa-solid fa-users' },
      { label: 'coquille.lateral.attout.liens.arbre_genealogique.label', to: '/arbre-genealogique', description: 'coquille.lateral.attout.liens.arbre_genealogique.description', icon: 'fa-solid fa-tree' },
    ],
  },
  {
    id: 'engager',
    iconImg: '/icons/engage.png',
    label: 'coquille.lateral.engager.label',
    description: 'coquille.lateral.engager.description',
    popupTop: '15.5rem',
    gradient: 'bg-linear-to-br from-teal-600 to-cyan-800',
    image: '/images/fiche-opportunite.jpg',
    links: [
      { label: 'coquille.lateral.engager.liens.devenir_expert.label', to: '/devenir-expert', description: 'coquille.lateral.engager.liens.devenir_expert.description', icon: 'fa-solid fa-hand-holding-heart' },
      { label: 'coquille.lateral.engager.liens.financer_projet.label', to: '/financer-projet', description: 'coquille.lateral.engager.liens.financer_projet.description', icon: 'fa-solid fa-coins' },
      { label: 'coquille.lateral.engager.liens.partager_innovation.label', to: '/partager-innovation', description: 'coquille.lateral.engager.liens.partager_innovation.description', icon: 'fa-solid fa-lightbulb' },
      { label: 'coquille.lateral.engager.liens.devenir_partenaire.label', to: '/devenir-partenaire', description: 'coquille.lateral.engager.liens.devenir_partenaire.description', icon: 'fa-solid fa-handshake' },
    ],
  },
  {
    id: 'reseautage',
    iconImg: '/icons/innovation.png',
    label: 'coquille.lateral.reseautage.label',
    description: 'coquille.lateral.reseautage.description',
    popupTop: '21rem',
    gradient: 'bg-linear-to-br from-violet-700 to-purple-900',
    image: '/images/education.png',
    links: [
      { label: 'coquille.lateral.reseautage.liens.retrouver_profil.label', to: '/retrouver-profil', description: 'coquille.lateral.reseautage.liens.retrouver_profil.description', icon: 'fa-solid fa-magnifying-glass' },
      { label: 'coquille.lateral.reseautage.liens.experts.label', to: '/experts', description: 'coquille.lateral.reseautage.liens.experts.description', icon: 'fa-solid fa-users' },
      { label: 'coquille.lateral.reseautage.liens.marche_africain.label', to: '/marche-africain', description: 'coquille.lateral.reseautage.liens.marche_africain.description', icon: 'fa-solid fa-briefcase' },
    ],
  },
]
</script>
