<template>
  <Teleport to="body">
    <Transition
      enter-active-class="transition-opacity duration-200 ease-out motion-reduce:transition-none"
      enter-from-class="opacity-0"
      leave-active-class="transition-opacity duration-150 ease-out motion-reduce:transition-none"
      leave-to-class="opacity-0"
    >
      <div
        v-if="ouvert"
        class="fixed inset-0 z-[60] flex items-start justify-center bg-af-encre/40 px-3 pt-[8vh] sm:px-4 sm:pt-[12vh]"
        @click.self="emit('fermer')"
      >
        <div
          class="flex max-h-[80vh] w-full max-w-2xl flex-col overflow-hidden rounded-lg border border-af-bordure bg-af-surface shadow-md"
          role="dialog"
          aria-modal="true"
          :aria-label="t('coquille.recherche.aria_dialogue')"
        >
          <!-- Champ -->
          <form class="flex items-center gap-3 border-b border-af-bordure px-4 py-3 sm:px-5" role="search" @submit.prevent="valider">
            <font-awesome-icon icon="fa-solid fa-magnifying-glass" class="shrink-0 text-af-atone" />
            <input
              ref="champRecherche"
              v-model="termeRecherche"
              type="search"
              role="combobox"
              :aria-expanded="entrees.length > 0"
              aria-controls="recherche-liste"
              aria-autocomplete="list"
              :aria-activedescendant="indexActif >= 0 ? `recherche-option-${indexActif}` : undefined"
              :placeholder="t('coquille.recherche.placeholder')"
              :aria-label="t('coquille.recherche.aria_terme')"
              class="min-w-0 flex-1 bg-transparent text-lg text-af-encre outline-none placeholder:text-af-atone-2 [&::-webkit-search-cancel-button]:hidden"
              autocomplete="off"
              enterkeyhint="search"
              @keydown.down.prevent="deplacer(1)"
              @keydown.up.prevent="deplacer(-1)"
            />
            <font-awesome-icon v-if="enChargement" icon="fa-solid fa-spinner" class="shrink-0 animate-spin text-af-atone" />
            <button
              v-if="termeRecherche"
              type="button"
              class="shrink-0 rounded-sm p-1 text-af-atone hover:text-af-encre"
              :aria-label="t('coquille.recherche.effacer_recherche')"
              @click="effacer"
            >
              <font-awesome-icon icon="fa-solid fa-xmark" />
            </button>
            <button
              type="button"
              class="shrink-0 rounded-sm border border-af-bordure px-1.5 py-0.5 text-xs text-af-atone hover:text-af-encre"
              :aria-label="t('coquille.recherche.fermer')"
              @click="emit('fermer')"
            >
              <span class="hidden sm:inline">{{ t('coquille.recherche.touche_echap') }}</span>
              <font-awesome-icon icon="fa-solid fa-xmark" class="sm:hidden" />
            </button>
          </form>

          <!-- Contenu -->
          <div id="recherche-liste" role="listbox" :aria-label="t('coquille.recherche.aria_dialogue')" class="min-h-0 flex-1 overflow-y-auto py-2">
            <!-- Sans terme : récentes puis raccourcis -->
            <template v-if="!termeSaisi">
              <section v-if="recherchesRecentes.length" class="pb-2" role="group" :aria-label="t('coquille.recherche.recentes')">
                <div class="flex items-center justify-between px-4 pb-1 pt-2 sm:px-5">
                  <h3 class="text-[13px] font-semibold text-af-atone">{{ t('coquille.recherche.recentes') }}</h3>
                  <button type="button" class="text-[13px] text-af-atone hover:text-af-chocolat hover:underline" @click="viderRecherchesRecentes">
                    {{ t('commun.actions.effacer') }}
                  </button>
                </div>
                <div
                  v-for="e in entreesDe('recente')"
                  :id="`recherche-option-${e.index}`"
                  :key="e.cle"
                  role="option"
                  :aria-selected="indexActif === e.index"
                  class="group flex cursor-pointer items-center gap-3 px-4 py-2 sm:px-5"
                  :class="indexActif === e.index ? 'bg-af-fond' : 'hover:bg-af-fond'"
                  @click="activer(e)"
                  @mouseenter="indexActif = e.index"
                >
                  <font-awesome-icon icon="fa-solid fa-clock-rotate-left" class="w-4 text-sm text-af-atone" />
                  <span class="flex-1 truncate text-af-corps">{{ e.libelle }}</span>
                  <button
                    type="button"
                    class="rounded-sm p-1 text-af-atone-2 hover:text-af-encre"
                    :aria-label="t('coquille.recherche.retirer_recente', { terme: e.libelle })"
                    @click.stop="retirerRecherche(e.libelle)"
                  >
                    <font-awesome-icon icon="fa-solid fa-xmark" class="text-xs" />
                  </button>
                </div>
              </section>

              <section role="group" :aria-label="t('coquille.recherche.acces_rapide')">
                <h3 class="px-4 pb-1 pt-2 text-[13px] font-semibold text-af-atone sm:px-5">{{ raccourcisTitre ?? t('coquille.recherche.acces_rapide') }}</h3>
                <div class="grid grid-cols-1 sm:grid-cols-2">
                  <div
                    v-for="e in entreesDe('raccourci')"
                    :id="`recherche-option-${e.index}`"
                    :key="e.cle"
                    role="option"
                    :aria-selected="indexActif === e.index"
                    class="flex cursor-pointer items-center gap-3 px-4 py-2 sm:px-5"
                    :class="indexActif === e.index ? 'bg-af-fond' : 'hover:bg-af-fond'"
                    @click="activer(e)"
                    @mouseenter="indexActif = e.index"
                  >
                    <font-awesome-icon :icon="e.icone" class="w-4 text-sm text-af-chocolat" />
                    <span class="flex-1 truncate text-af-corps">{{ e.libelle }}</span>
                    <span v-if="e.sousTexte" class="shrink-0 text-xs text-af-atone tabular-nums">{{ e.sousTexte }}</span>
                  </div>
                </div>
              </section>
            </template>

            <!-- Une seule lettre -->
            <p v-else-if="termeTropCourt" class="px-5 py-8 text-center text-af-atone">
              {{ t('coquille.recherche.min_caracteres', { n: LONGUEUR_MIN_RECHERCHE }) }}
            </p>

            <!-- Résultats -->
            <template v-else-if="resultatsGroupes.length || ecransTrouves.length">
              <section v-if="ecransTrouves.length" class="pb-1" role="group" :aria-label="ecransTitre">
                <h3 class="px-4 pb-1 pt-2 text-[13px] font-semibold text-af-atone sm:px-5">{{ ecransTitre }}</h3>
                <div
                  v-for="e in entreesDe('ecran')"
                  :id="`recherche-option-${e.index}`"
                  :key="e.cle"
                  role="option"
                  :aria-selected="indexActif === e.index"
                  class="flex cursor-pointer items-center gap-3 px-4 py-2 sm:px-5"
                  :class="indexActif === e.index ? 'bg-af-fond' : 'hover:bg-af-fond'"
                  @click="activer(e)"
                  @mouseenter="indexActif = e.index"
                >
                  <font-awesome-icon :icon="e.icone" class="w-4 shrink-0 text-sm text-af-chocolat" />
                  <div class="min-w-0 flex-1">
                    <p class="truncate text-af-encre">
                      <template v-for="(m, i) in decouperSurlignage(e.libelle, termeRecherche)" :key="i">
                        <mark v-if="m.surligne" class="bg-transparent font-semibold text-af-chocolat">{{ m.texte }}</mark>
                        <template v-else>{{ m.texte }}</template>
                      </template>
                    </p>
                    <p v-if="e.sousTexte" class="truncate text-[13px] text-af-atone">{{ e.sousTexte }}</p>
                  </div>
                  <font-awesome-icon
                    icon="fa-solid fa-arrow-right"
                    class="shrink-0 text-xs"
                    :class="indexActif === e.index ? 'text-af-chocolat' : 'invisible'"
                  />
                </div>
              </section>
              <section
                v-for="groupe in resultatsGroupes"
                :key="groupe.cle"
                class="pb-1"
                role="group"
                :aria-label="t(groupe.categorie)"
              >
                <div class="flex items-baseline justify-between gap-3 px-4 pb-1 pt-2 sm:px-5">
                  <h3 class="text-[13px] font-semibold text-af-atone">
                    {{ t(groupe.categorie) }}
                    <span class="font-normal tabular-nums">· {{ groupe.total }}</span>
                  </h3>
                  <NuxtLink
                    v-if="groupe.total > groupe.resultats.slice(0, PAR_GROUPE).length"
                    :to="lienPage(groupe.cle)"
                    class="text-[13px] text-af-chocolat hover:underline"
                    @click="allerVersPage"
                  >
                    {{ t('coquille.recherche.voir_tout') }}
                  </NuxtLink>
                </div>
                <div
                  v-for="e in entreesDuGroupe(groupe.cle)"
                  :id="`recherche-option-${e.index}`"
                  :key="e.cle"
                  role="option"
                  :aria-selected="indexActif === e.index"
                  class="flex cursor-pointer items-center gap-3 px-4 py-2 sm:px-5"
                  :class="indexActif === e.index ? 'bg-af-fond' : 'hover:bg-af-fond'"
                  @click="activer(e)"
                  @mouseenter="indexActif = e.index"
                >
                  <font-awesome-icon :icon="e.icone" class="w-4 shrink-0 text-sm text-af-atone" />
                  <div class="min-w-0 flex-1">
                    <p class="truncate text-af-encre">
                      <template v-for="(m, i) in decouperSurlignage(e.libelle, termeRecherche)" :key="i">
                        <mark v-if="m.surligne" class="bg-transparent font-semibold text-af-chocolat">{{ m.texte }}</mark>
                        <template v-else>{{ m.texte }}</template>
                      </template>
                    </p>
                    <p v-if="e.sousTexte" class="truncate text-[13px] text-af-atone">{{ e.sousTexte }}</p>
                  </div>
                  <font-awesome-icon
                    icon="fa-solid fa-arrow-right"
                    class="shrink-0 text-xs"
                    :class="indexActif === e.index ? 'text-af-chocolat' : 'invisible'"
                  />
                </div>
              </section>
            </template>

            <!-- Première recherche en cours -->
            <p v-else-if="enChargement" class="px-5 py-8 text-center text-af-atone">
              {{ t('coquille.recherche.en_cours') }}
            </p>

            <!-- Rien ne répond -->
            <div v-else-if="sourcesEnEchec > 0 && sourcesEnEchec >= nombreSourcesDistantes" class="px-5 py-8 text-center">
              <p class="text-af-encre">{{ t('coquille.recherche.erreur') }}</p>
              <button type="button" class="mt-3 rounded border border-af-encre px-3 py-1.5 text-sm text-af-encre" @click="relancer">
                {{ t('coquille.recherche.reessayer') }}
              </button>
            </div>

            <!-- Aucun résultat -->
            <div v-else class="px-5 py-8 text-center">
              <p class="text-af-encre">
                <i18n-t scope="global" keypath="coquille.recherche.aucun_resultat" tag="span">
                  <template #terme><strong class="font-semibold">«&nbsp;{{ termeRecherche.trim() }}&nbsp;»</strong></template>
                </i18n-t>
              </p>
              <p class="mt-1 text-sm text-af-atone">{{ t('coquille.recherche.essayer_autres') }}</p>
            </div>

            <!-- Lien vers la page complète, aussi au clavier -->
            <div
              v-for="e in entreesDe('tout')"
              :id="`recherche-option-${e.index}`"
              :key="e.cle"
              role="option"
              :aria-selected="indexActif === e.index"
              class="mx-4 mt-1 flex cursor-pointer items-center gap-3 rounded border-t border-af-bordure px-1 py-2.5 sm:mx-5"
              :class="indexActif === e.index ? 'bg-af-fond' : 'hover:bg-af-fond'"
              @click="activer(e)"
              @mouseenter="indexActif = e.index"
            >
              <font-awesome-icon icon="fa-solid fa-magnifying-glass" class="w-4 text-sm text-af-chocolat" />
              <span class="flex-1 font-semibold text-af-chocolat">{{ e.libelle }}</span>
            </div>
          </div>

          <!-- Pied -->
          <div class="flex items-center justify-between gap-3 border-t border-af-bordure bg-af-fond px-4 py-2 text-xs text-af-atone sm:px-5">
            <div class="hidden items-center gap-4 sm:flex">
              <span class="flex items-center gap-1"><kbd class="rounded-sm border border-af-bordure bg-af-surface px-1.5">↑↓</kbd>{{ t('coquille.recherche.naviguer') }}</span>
              <span class="flex items-center gap-1"><kbd class="rounded-sm border border-af-bordure bg-af-surface px-1.5">↵</kbd>{{ t('coquille.recherche.ouvrir') }}</span>
            </div>
            <span v-if="sourcesEnEchec > 0 && resultatsGroupes.length" class="truncate">
              {{ t('coquille.recherche.echec_partiel', sourcesEnEchec) }}
            </span>
            <span v-else-if="resultatsGroupes.length && !enChargement" class="tabular-nums">
              {{ t('commun.compteurs.resultats', nombreTotalResultats) }}
            </span>
          </div>
        </div>
      </div>
    </Transition>
  </Teleport>
</template>

<script setup lang="ts">
import { LONGUEUR_MIN_RECHERCHE, applicationNommee } from '~/composables/useRecherche'
import type { LienRecherche } from '~/utils/rechercheTexte'

const props = defineProps<{
  ouvert: boolean
  /** Écrans cherchés par leur nom, en tête des résultats (back-office). */
  ecrans?: LienRecherche[]
  ecransTitre?: string
  /** Remplacent les accès rapides du site quand la fenêtre est vide. */
  raccourcis?: LienRecherche[]
  raccourcisTitre?: string
}>()

/** Écrans montrés au plus, avant les contenus. */
const MAX_ECRANS = 5
const emit = defineEmits<{ fermer: [] }>()

const router = useRouter()
const { t } = useI18n()
const champRecherche = ref<HTMLInputElement | null>(null)

/** Résultats montrés par groupe dans la fenêtre ; le reste est sur /recherche. */
const PAR_GROUPE = 4

const {
  termeRecherche,
  resultatsGroupes,
  enChargement,
  nombreTotalResultats,
  sourcesEnEchec,
  recherchesRecentes,
  sources,
  viderRecherche,
  viderRecherchesRecentes,
  retirerRecherche,
  sauvegarderRecherche,
} = useRecherche()

const nombreSourcesDistantes = sources.filter(s => s.endpoint).length
const termeSaisi = computed(() => termeRecherche.value.trim().length > 0)
const termeTropCourt = computed(() => termeSaisi.value && termeRecherche.value.trim().length < LONGUEUR_MIN_RECHERCHE)

// ── Raccourcis sans saisie (`cle` = catégorie, libellé traduit) ──
const RACCOURCIS = [
  { cle: 'opportunites', to: '/opportunite-afrique', icone: 'fa-solid fa-earth-africa' },
  { cle: 'activites', to: '/activites', icone: 'fa-solid fa-gamepad' },
  { cle: 'factcheck', to: '/universite/gouvernance/factcheck', icone: 'fa-solid fa-scale-balanced' },
  { cle: 'proverbes', to: '/codi-moi', icone: 'fa-solid fa-feather' },
  { cle: 'marche', to: '/marche-africain', icone: 'fa-solid fa-store' },
  { cle: 'evenements', to: '/evenements', icone: 'fa-solid fa-calendar' },
]

const ecransTrouves = computed<LienRecherche[]>(() => {
  const terme = normaliserRecherche(termeRecherche.value.trim())
  if (!props.ecrans?.length || terme.length < LONGUEUR_MIN_RECHERCHE) return []
  return props.ecrans
    .filter(e => normaliserRecherche(`${e.libelle} ${e.sousTexte ?? ''} ${e.motsCles ?? ''}`).includes(terme))
    .sort((a, b) => rangPertinence(a.libelle, terme) - rangPertinence(b.libelle, terme))
    .slice(0, MAX_ECRANS)
})

// ── Liste navigable : une seule suite d'entrées pour la souris et le clavier ──
interface Entree {
  index: number
  cle: string
  type: 'recente' | 'raccourci' | 'ecran' | 'resultat' | 'tout'
  libelle: string
  sousTexte?: string
  icone?: string
  groupe?: string
  lien?: string
}

const entrees = computed<Entree[]>(() => {
  const liste: Omit<Entree, 'index'>[] = []
  if (!termeSaisi.value) {
    for (const r of recherchesRecentes.value) liste.push({ cle: `r-${r}`, type: 'recente', libelle: r })
    if (props.raccourcis) {
      for (const r of props.raccourcis) {
        liste.push({ cle: `a-${r.lien}`, type: 'raccourci', libelle: r.libelle, sousTexte: r.sousTexte, icone: r.icone, lien: r.lien })
      }
    }
    else {
      for (const r of RACCOURCIS) {
        liste.push({ cle: `a-${r.to}`, type: 'raccourci', libelle: t(`coquille.recherche.categories.${r.cle}`), icone: r.icone, lien: r.to })
      }
    }
  }
  else if (!termeTropCourt.value && (resultatsGroupes.value.length || ecransTrouves.value.length)) {
    for (const e of ecransTrouves.value) {
      liste.push({ cle: `e-${e.lien}`, type: 'ecran', libelle: e.libelle, sousTexte: e.sousTexte, icone: e.icone, lien: e.lien })
    }
    for (const g of resultatsGroupes.value) {
      for (const r of g.resultats.slice(0, PAR_GROUPE)) {
        liste.push({ cle: `${g.cle}-${r.id}`, type: 'resultat', libelle: r.titre, sousTexte: r.sousTexte, icone: r.icone, groupe: g.cle, lien: r.lien })
      }
    }
    liste.push({ cle: 'tout', type: 'tout', libelle: t('coquille.recherche.tous_resultats', { terme: termeRecherche.value.trim() }) })
  }
  return liste.map((e, index) => ({ ...e, index }))
})

const entreesDe = (type: Entree['type']) => entrees.value.filter(e => e.type === type)
const entreesDuGroupe = (cle: string) => entrees.value.filter(e => e.type === 'resultat' && e.groupe === cle)

const indexActif = ref(-1)
watch(entrees, () => { indexActif.value = -1 })

const deplacer = (pas: number) => {
  const n = entrees.value.length
  if (!n) return
  indexActif.value = indexActif.value < 0 ? (pas > 0 ? 0 : n - 1) : (indexActif.value + pas + n) % n
  nextTick(() => document.getElementById(`recherche-option-${indexActif.value}`)?.scrollIntoView({ block: 'nearest' }))
}

// ── Actions ──
const lienPage = (type?: string) => ({
  path: '/recherche',
  query: { q: termeRecherche.value.trim(), ...(type ? { type } : {}) },
})

const allerVersPage = () => {
  sauvegarderRecherche(termeRecherche.value)
  emit('fermer')
}

const activer = (e: Entree) => {
  if (e.type === 'recente') {
    termeRecherche.value = e.libelle
    champRecherche.value?.focus()
    return
  }
  if (e.type === 'tout') {
    allerVersPage()
    router.push(lienPage())
    return
  }
  if (e.type === 'resultat') sauvegarderRecherche(termeRecherche.value)
  emit('fermer')
  if (e.lien) router.push(e.lien)
}

/**
 * Entrée : l'option choisie au clavier, sinon l'application dont c'est le nom,
 * sinon la page de résultats. Au back-office (`ecrans`), ses écrans priment.
 */
const valider = () => {
  const e = entrees.value[indexActif.value]
  if (e) return activer(e)
  const application = props.ecrans ? null : applicationNommee(termeRecherche.value, t)
  if (application) {
    allerVersPage()
    router.push(application)
    return
  }
  if (termeRecherche.value.trim().length >= LONGUEUR_MIN_RECHERCHE) {
    allerVersPage()
    router.push(lienPage())
  }
}

const effacer = () => {
  viderRecherche()
  champRecherche.value?.focus()
}

const relancer = () => {
  const terme = termeRecherche.value
  termeRecherche.value = ''
  nextTick(() => { termeRecherche.value = terme })
}

// ── Ouverture, fermeture ──
const surTouche = (ev: KeyboardEvent) => {
  if (ev.key === 'Escape') {
    ev.preventDefault()
    emit('fermer')
  }
}

watch(() => props.ouvert, (ouvert) => {
  if (!import.meta.client) return
  document.body.style.overflow = ouvert ? 'hidden' : ''
  if (ouvert) {
    document.addEventListener('keydown', surTouche)
    indexActif.value = -1
    nextTick(() => champRecherche.value?.focus())
  }
  else {
    document.removeEventListener('keydown', surTouche)
    viderRecherche()
  }
})

onUnmounted(() => {
  if (!import.meta.client) return
  document.body.style.overflow = ''
  document.removeEventListener('keydown', surTouche)
})
</script>
