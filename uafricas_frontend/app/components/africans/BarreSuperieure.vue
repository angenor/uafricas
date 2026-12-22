<template>
  <!-- Barre supérieure de la maquette : 89 px, blanche. Le logo est aligné sur
       le bord GAUCHE du conteneur (x=174 dans Figma), pas sur celui du viewport.
       ÉCART ASSUMÉ : elle était non collante au lot 1, comme le dessin. Le fil
       d'actualité est devenu la racine et défile sans fin ; le profil, les
       notifications et la recherche partaient hors d'atteinte. Elle est donc
       `sticky`, avec un filet qui la détache du contenu qui passe dessous.
       `z-50` et non davantage : les modales montent à `z-100` et doivent
       continuer de la recouvrir. -->
  <header class="sticky top-0 z-50 h-af-barre border-b border-af-bordure bg-af-surface">
    <div class="mx-auto flex h-full max-w-af-conteneur items-center gap-3 px-2.5 sm:px-4 md:gap-6 md:px-6">
      <!-- Trois zones, dont DEUX ÉLASTIQUES de part et d'autre. C'est ce qui
           centre réellement la recherche : un simple `mx-auto` la centrerait
           dans l'espace RESTANT, et se décalerait donc dès que le logo et les
           contrôles de droite n'ont pas la même largeur, ce qui est le cas ici.
           C'est la zone du LOGO qui cède quand la place manque (`min-w-0`) ;
           celle de droite est bornée à son contenu, voir plus bas. -->
      <!-- `overflow-hidden` est un FILET, pas une décoration : la zone de
           droite est en `justify-end`, donc son débordement part vers la
           GAUCHE et venait se poser sur le logo. Rogner vaut mieux que
           superposer. Le logo est dimensionné pour ne jamais l'atteindre. -->
      <div class="flex min-w-0 flex-1 items-center overflow-hidden">
        <NuxtLink to="/" class="shrink-0">
          <img src="/logos/logo-africans.png" alt="AfricanS" class="h-10 w-auto md:h-[59px]" />
        </NuxtLink>
      </div>

      <!-- Recherche globale. C'est un BOUTON déguisé en champ, pas un champ :
           la saisie et les résultats vivent dans la fenêtre de recherche, qui
           les groupe par nature et se pilote au clavier. Deux champs, l'un dans
           la barre et l'autre dans la fenêtre qu'il ouvre, obligeraient à
           retaper ce qu'on vient d'écrire.

           Largeur FIXE, et `shrink-0` : c'est l'élément du milieu, et un
           élément central qui se comprime n'est plus centré sur la même chose
           d'un écran à l'autre. 320 px suffisent à sa phrase.

           Seuil à 64rem, et non 48 : à 768 px, marges (48) + logo (148) +
           champ (320) + gouttières (48) laissaient 204 px aux contrôles de
           droite, qui en demandent ~300 connecté comme visiteur — le champ
           passait donc PAR-DESSUS eux, `shrink-0` l'empêchant de céder. En
           dessous, la loupe remplace le champ.

           Elle est posée entre les deux zones élastiques, pas poussée par
           une marge : c'est la seule façon qu'elle reste au milieu quand le
           nom affiché à droite s'allonge. -->
      <button
        type="button"
        class="hidden h-11 w-80 shrink-0 items-center gap-3 rounded-lg border border-af-bordure bg-af-fond px-4 text-start transition hover:border-af-chocolat focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-af-chocolat lg:flex"
        :aria-label="t('coquille.barre.rechercher')"
        @click="rechercheOuverte = true"
      >
        <font-awesome-icon icon="fa-solid fa-magnifying-glass" class="shrink-0 text-af-atone-2" />
        <span class="min-w-0 flex-1 truncate text-[14px]/[1.4] text-af-atone-2">{{ t('coquille.barre.rechercher_placeholder') }}</span>
        <kbd class="hidden shrink-0 rounded border border-af-bordure bg-af-surface px-1.5 py-0.5 text-[11px] text-af-atone lg:inline">
          {{ raccourci }}
        </kbd>
      </button>

      <!-- `min-w-fit` et non `min-w-0` : `flex-1` vaut `flex: 1 1 0%`, donc les
           deux zones élastiques reçoivent la MÊME largeur quel que soit leur
           contenu. Celle de droite en demande davantage que celle qui ne porte
           qu'un logo ; à la moitié exacte de l'espace libre elle débordait, et
           comme elle est en `justify-end` son débordement partait vers la
           gauche, sur le champ de recherche. Bornée à son contenu, c'est la
           zone du logo qui cède l'écart : la recherche reste centrée tant qu'il
           y a de la place, et glisse au lieu d'être recouverte. -->
      <div class="flex min-w-fit flex-1 items-center justify-end gap-2 sm:gap-3 md:gap-4">
        <!-- Langue de l'interface (feature 015-i18n) : globe + code, ~60 px,
             visible à tous les paliers. Masqué seul s'il n'y a qu'une langue. -->
        <CommonSelecteurLangue />

        <!-- Repli sous 64rem, où le champ disparaît. Hors de la branche
             « connecté » comme le champ lui-même : la racine sert le fil à
             tout le monde, un visiteur doit pouvoir chercher aussi. -->
        <button
          type="button"
          class="grid size-6 shrink-0 place-items-center text-af-chocolat transition hover:opacity-70 lg:hidden"
          :aria-label="t('coquille.barre.rechercher')"
          @click="rechercheOuverte = true"
        >
          <font-awesome-icon icon="fa-solid fa-magnifying-glass" class="text-xl" />
        </button>

        <template v-if="estConnecte">
          <!-- Cloche : le composant existait déjà, complet (compteur de non-lus,
               liste, marquage lu, navigation vers l'objet) : il n'était monté
               nulle part depuis la refonte. Les trois icônes de la maquette
               étaient des `<button>` sans gestionnaire : décoratives. -->
          <LayoutClocheNotifications />

          <!-- Menu du compte : profil, engagement, ami(e)s, contributions,
               administration, déconnexion. Ces entrées que portait l'ancienne
               navigation n'avaient plus de porte d'entrée depuis la refonte. -->
          <div ref="menuRef" class="relative">
            <!-- Avatar ET menu en un seul contrôle. Ils faisaient double
                 emploi : l'avatar menait au profil, l'engrenage ouvrait un
                 menu dont la PREMIÈRE entrée est « Mon profil ». Deux points
                 d'entrée pour la même destination, à deux endroits différents
                 de la barre.

                 Le profil reste donc atteignable, en une entrée nommée plutôt
                 qu'en devinant qu'une photo est cliquable. -->
            <button
              type="button"
              class="flex items-center gap-2 rounded-full pe-2 transition hover:bg-af-fond focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-af-chocolat"
              :aria-expanded="menuOuvert"
              aria-haspopup="true"
              :aria-label="t('coquille.barre.mon_compte')"
              @click="menuOuvert = !menuOuvert"
            >
              <img
                v-if="photo"
                :src="photo"
                :alt="''"
                class="size-9 shrink-0 rounded-full object-cover md:size-11"
              />
              <span v-else class="grid size-9 shrink-0 place-items-center rounded-full bg-af-chocolat/15 text-af-chocolat md:size-11">
                <font-awesome-icon icon="fa-solid fa-user" />
              </span>
              <span class="hidden max-w-40 truncate text-base font-bold lg:inline">{{ nomAffiche }}</span>
              <font-awesome-icon
                icon="fa-solid fa-chevron-down"
                class="shrink-0 text-sm text-af-corps transition-transform"
                :class="menuOuvert && 'rotate-180'"
              />
            </button>

            <div
              v-if="menuOuvert"
              class="absolute end-0 z-50 mt-3 w-[300px] max-w-[calc(100vw-24px)] overflow-hidden rounded-lg border border-af-bordure bg-af-surface shadow-md"
            >
              <!-- En-tête : qui est connecté, et sa page telle que les autres la voient. -->
              <div class="flex items-center gap-3 border-b border-af-bordure px-4 py-3.5">
                <img v-if="photo" :src="photo" alt="" class="size-12 shrink-0 rounded-full object-cover" />
                <span v-else class="grid size-12 shrink-0 place-items-center rounded-full bg-af-sable text-af-chocolat">
                  <AfricansIconeMenu nom="user" class="size-6" />
                </span>
                <div class="min-w-0">
                  <p class="flex items-center gap-1.5 text-[16px]/[1.3] font-bold text-af-encre">
                    <span class="truncate">{{ nomAffiche }}</span>
                    <AfricansPointIdentification v-if="userStore.user?.id" :membre="userStore.user.id" />
                  </p>
                  <NuxtLink
                    v-if="userStore.user?.id"
                    :to="`/profil/${userStore.user.id}`"
                    class="text-[13px]/[1.4] font-semibold text-af-chocolat hover:underline"
                    @click="menuOuvert = false"
                  >
                    {{ t('coquille.barre.voir_ma_page') }}
                  </NuxtLink>
                </div>
              </div>

              <nav :aria-label="t('coquille.barre.mon_compte')" class="py-1.5">
                <NuxtLink
                  v-for="lien in liensCompte"
                  :key="lien.vers"
                  :to="lien.vers"
                  class="group flex items-center gap-3 px-3 py-2 transition-colors duration-150 ease-out hover:bg-af-fond"
                  :class="route.path.startsWith(lien.vers) && 'bg-af-sable/40'"
                  :aria-current="route.path.startsWith(lien.vers) ? 'page' : undefined"
                  @click="menuOuvert = false"
                >
                  <span
                    class="grid size-10 shrink-0 place-items-center rounded-full"
                    :style="{ background: lien.clair ?? '#EAD3BF', color: lien.fonce ?? '#6B4226' }"
                  >
                    <AfricansIconeMenu v-if="lien.dessin" :nom="lien.dessin" class="size-5" />
                    <font-awesome-icon v-else :icon="lien.icone" class="size-4" />
                  </span>
                  <span class="min-w-0 flex-1">
                    <span class="block truncate text-[15px]/[1.3] font-semibold text-af-encre">{{ t(lien.cle) }}</span>
                    <span v-if="lien.aide" class="block truncate text-[12.5px]/[1.35] text-af-atone">{{ t(lien.aide) }}</span>
                  </span>
                  <AfricansIconeMenu nom="chevron-right" class="size-4 shrink-0 text-af-atone opacity-0 transition-opacity duration-150 ease-out group-hover:opacity-100 rtl:-scale-x-100" />
                </NuxtLink>
              </nav>

              <button
                type="button"
                class="flex w-full items-center gap-3 border-t border-af-bordure bg-af-fond px-4 py-3 text-start text-[14px]/[1.4] font-semibold text-af-corps transition-colors duration-150 ease-out hover:text-af-faux"
                @click="seDeconnecter"
              >
                <AfricansIconeMenu nom="logout" class="size-5 shrink-0 rtl:-scale-x-100" />
                {{ t('commun.actions.se_deconnecter') }}
              </button>
            </div>
          </div>
        </template>

        <template v-else>
          <NuxtLink
            to="/login"
            class="shrink-0 whitespace-nowrap rounded-lg bg-af-degrade px-4 py-2 text-sm font-bold text-white transition hover:opacity-90 md:px-6 md:py-2.5 md:text-base"
          >
            {{ t('commun.actions.se_connecter') }}
          </NuxtLink>
        </template>
      </div>
    </div>

    <LayoutRecherchePopup :ouvert="rechercheOuverte" @fermer="rechercheOuverte = false" />
  </header>
</template>

<script setup lang="ts">
import { useUserStore } from '~/stores/user'
import { NAV_COMPTE } from '~/utils/navigation-compte'

const userStore = useUserStore()
const route = useRoute()
const { logout } = useAuth()
const { t } = useI18n()

const estConnecte = computed(() => userStore.isAuthenticated)
// La maquette affiche le nom complet (« Wade Warren »), pas le seul prénom.
const nomAffiche = computed(() => userStore.fullName || userStore.displayName || t('coquille.barre.mon_compte'))
// `urlMedia` et non le chemin brut : le backend renvoie du relatif, servi
// sur SON port. Voir `utils/media.ts`.
const photo = computed(() => urlMedia(userStore.user?.photo_url))

const menuOuvert = ref(false)
const menuRef = ref<HTMLElement | null>(null)

// ── Recherche globale ─────────────────────────────────────────────────────
// Le composant `LayoutRecherchePopup` était complet (résultats groupés,
// navigation au clavier, recherches récentes) mais n'était monté que par
// l'ancienne barre : les pages du gabarit n'avaient aucune recherche.
const rechercheOuverte = ref(false)

// Affiché tel quel dans la pastille : `⌘K` sur macOS, `Ctrl K` ailleurs.
// Le calcul est CLIENT uniquement — `navigator` n'existe pas au rendu serveur.
const raccourci = ref('Ctrl K')

const surRaccourciRecherche = (e: KeyboardEvent) => {
  if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'k') {
    e.preventDefault()
    rechercheOuverte.value = true
  }
}

// Le menu déroulant offre un RACCOURCI, pas l'espace entier : huit entrées
// surplombant chaque page ne seraient plus un raccourci. Le rail des pages de
// compte, lui, les donne toutes. Une seule source les décrit.
const liensCompte = computed(() => [
  ...NAV_COMPTE.filter(e => e.dansLeMenu),
  ...(userStore.accesAdmin
    ? [{ libelle: 'Administration', cle: 'coquille.barre.administration', aide: 'coquille.compte.aide.administration', vers: '/admin', icone: 'fa-solid fa-shield-halved', dessin: 'shield-check', clair: '#E7E2DA', fonce: '#3B2A1E' }]
    : []),
])

const seDeconnecter = async () => {
  menuOuvert.value = false
  await logout()
}

// Fermeture au clic extérieur ET à Échap : un menu qu'on ne peut refermer que
// par le bouton qui l'a ouvert piège l'utilisateur.
const surClicExterieur = (e: MouseEvent) => {
  if (menuOuvert.value && menuRef.value && !menuRef.value.contains(e.target as Node)) {
    menuOuvert.value = false
  }
}
const surEchap = (e: KeyboardEvent) => {
  if (e.key === 'Escape') menuOuvert.value = false
}

onMounted(() => {
  document.addEventListener('click', surClicExterieur)
  document.addEventListener('keydown', surEchap)
  document.addEventListener('keydown', surRaccourciRecherche)
  if (/Mac|iPhone|iPad/.test(navigator.platform || navigator.userAgent)) {
    raccourci.value = '⌘K'
  }
})
onBeforeUnmount(() => {
  document.removeEventListener('click', surClicExterieur)
  document.removeEventListener('keydown', surEchap)
  document.removeEventListener('keydown', surRaccourciRecherche)
})
</script>
