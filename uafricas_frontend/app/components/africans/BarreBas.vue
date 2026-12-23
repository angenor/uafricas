<template>
  <!-- Barre du bas sur téléphone (maquette du fil v2, capture 02) : Fil, Se
       divertir, Publier, S'engager, Moi. Le menu d'icônes de gauche cède sa
       place sous 768 px ; « Publier » est la seule tuile pleine. -->
  <nav
    class="fixed inset-x-0 bottom-0 z-[940] border-t border-af-bordure bg-af-surface pb-[env(safe-area-inset-bottom)] md:hidden"
    :aria-label="t('menu.bas.aria')"
  >
    <ul class="grid grid-cols-5">
      <li v-for="e in ENTREES" :key="e.id">
        <component
          :is="e.vers ? NuxtLink : 'button'"
          :to="e.vers"
          :type="e.vers ? undefined : 'button'"
          class="flex h-16 w-full flex-col items-center justify-center gap-1 text-[11.5px]/[1.1] font-semibold transition-colors duration-150 ease-out"
          :class="actif(e.id) ? 'text-af-chocolat' : 'text-af-corps'"
          :aria-current="actif(e.id) ? 'page' : undefined"
          @click="e.action?.()"
        >
          <span v-if="e.id === 'publier'" class="grid h-8 w-12 place-items-center rounded bg-af-chocolat text-af-surface">
            <svg viewBox="0 0 24 24" class="size-5 fill-none stroke-current" stroke-width="2.2" stroke-linecap="round" aria-hidden="true"><path d="M12 5v14M5 12h14" /></svg>
          </span>
          <AfricansIconeMenu v-else :nom="e.dessin!" class="size-6" />
          <span class="whitespace-nowrap text-[11px] tracking-tight">{{ t(e.cle) }}</span>
        </component>
      </li>
    </ul>
  </nav>
</template>

<script setup lang="ts">
import { useUserStore } from '~/stores/user'

const { t } = useI18n()
const route = useRoute()
const router = useRouter()
const userStore = useUserStore()
const { engagerOuvert, ouvrirEngager } = useEngager()
const NuxtLink = resolveComponent('NuxtLink')

interface Entree { id: string, cle: string, dessin?: string, vers?: string, action?: () => void }
const ENTREES = computed<Entree[]>(() => [
  { id: 'fil', cle: 'menu.bas.fil', dessin: 'home', vers: '/' },
  { id: 'divertir', cle: 'menu.bas.divertir', dessin: 'device-gamepad-2', vers: '/activites' },
  { id: 'publier', cle: 'menu.bas.publier', action: () => router.push({ path: '/', query: { publier: '1' } }) },
  { id: 'engager', cle: 'menu.bas.engager', dessin: 'heart', action: ouvrirEngager },
  { id: 'moi', cle: 'menu.bas.moi', dessin: 'user', vers: userStore.user?.id ? `/profil/${userStore.user.id}` : '/login' },
])

const actif = (id: string) => {
  if (engagerOuvert.value) return id === 'engager'
  if (id === 'fil') return route.path === '/'
  if (id === 'divertir') return route.path.startsWith('/activites')
  if (id === 'moi') return route.path.startsWith('/profil/') || route.path.startsWith('/mon-compte')
  return false
}
</script>
