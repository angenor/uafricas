<script setup lang="ts">
import type { GroupeResultats, ResultatRecherche } from '~/composables/useRecherche'
import { LONGUEUR_MIN_RECHERCHE } from '~/composables/useRecherche'

/**
 * Résultats complets de la recherche globale. La fenêtre ⌘K n'en montre que
 * quatre par rubrique : « Voir tout » et Entrée mènent ici.
 *
 * L'état vit dans l'adresse (`?q=` et `?type=`, `?page=`) : un lien copié
 * rouvre la même recherche, et le bouton Retour revient à l'onglet précédent.
 * « Tout » interroge chaque rubrique (3 résultats chacune) ; un onglet
 * interroge une seule rubrique, page par page.
 */
definePageMeta({ layout: false })

const { t } = useI18n()
const route = useRoute()
const router = useRouter()
const { rechercherPartout, interrogerSource, sourceParCle, sauvegarderRecherche } = useRecherche()

const PAR_PAGE = 20

const terme = computed(() => String(route.query.q ?? '').trim())
const type = computed(() => {
  const v = String(route.query.type ?? '')
  return sourceParCle(v) ? v : ''
})
const page = computed(() => Math.max(1, Number(route.query.page) || 1))

useHead({
  title: () => terme.value
    ? t('coquille.recherche.page.titre_avec_terme', { terme: terme.value })
    : t('coquille.recherche.page.titre'),
  meta: [{ name: 'robots', content: 'noindex' }],
})

// Champ : copie locale, poussée dans l'adresse à la validation
const saisie = ref(terme.value)
watch(terme, v => { saisie.value = v })

const valider = () => {
  const q = saisie.value.trim()
  if (q.length < LONGUEUR_MIN_RECHERCHE) return
  sauvegarderRecherche(q)
  router.push({ query: { q, ...(type.value ? { type: type.value } : {}) } })
}

const choisirType = (cle: string) => {
  router.push({ query: { q: terme.value, ...(cle ? { type: cle } : {}) } })
}

const allerPage = (p: number) => {
  router.push({ query: { ...route.query, page: p > 1 ? String(p) : undefined } })
  if (import.meta.client) window.scrollTo({ top: 0 })
}

// ── Données ──
// Chargées au rendu serveur (`useAsyncData`) : le client hydrate avec les
// mêmes résultats au lieu de les recevoir une seconde fois, en décalé.

/**
 * Vue « Tout » : un aperçu de chaque rubrique, qui donne aussi les décomptes
 * des onglets. Gardé à part (état partagé, transmis au client) : changer
 * d'onglet ou de page ne le recharge pas, seul un nouveau terme le fait.
 */
const cacheApercu = useState('recherche-apercu', () => ({ pour: '', groupes: [] as GroupeResultats[], echecs: 0 }))

interface PageRubrique {
  liste: ResultatRecherche[]
  totalListe: number
  erreurListe: boolean
}

const { data, status, refresh } = await useAsyncData<PageRubrique>(
  () => `recherche:${terme.value}:${type.value}:${page.value}`,
  async () => {
    if (terme.value.length < LONGUEUR_MIN_RECHERCHE) return { liste: [], totalListe: 0, erreurListe: false }
    const apercuAJour = cacheApercu.value.pour === terme.value
    const [rep, repListe] = await Promise.all([
      apercuAJour ? Promise.resolve(null) : rechercherPartout(terme.value, 3),
      type.value ? interrogerSource(sourceParCle(type.value)!, terme.value, page.value, PAR_PAGE) : Promise.resolve(null),
    ])
    if (rep) cacheApercu.value = { pour: terme.value, groupes: rep.groupes, echecs: rep.echecs }
    return {
      liste: repListe?.resultats ?? [],
      totalListe: repListe?.total ?? 0,
      erreurListe: !!type.value && repListe === null,
    }
  },
)

const enChargement = computed(() => status.value === 'pending')
const apercu = computed(() => (cacheApercu.value.pour === terme.value ? cacheApercu.value.groupes : []))
const echecs = computed(() => (cacheApercu.value.pour === terme.value ? cacheApercu.value.echecs : 0))
const liste = computed(() => data.value?.liste ?? [])
const totalListe = computed(() => data.value?.totalListe ?? 0)
const erreurListe = computed(() => data.value?.erreurListe ?? false)
const charger = () => {
  cacheApercu.value.pour = ''
  refresh()
}

const totalGeneral = computed(() => apercu.value.reduce((s, g) => s + g.total, 0))
const onglets = computed(() => [
  { cle: '', libelle: t('coquille.recherche.page.tout'), total: totalGeneral.value },
  ...apercu.value.map(g => ({ cle: g.cle, libelle: t(g.categorie), total: g.total })),
])

const nombrePages = computed(() => Math.max(1, Math.ceil(totalListe.value / PAR_PAGE)))
const premier = computed(() => (page.value - 1) * PAR_PAGE + 1)
const dernier = computed(() => Math.min(page.value * PAR_PAGE, totalListe.value))
const libelleType = computed(() => (type.value ? t(`coquille.recherche.categories.${type.value}`) : ''))
</script>

<template>
  <NuxtLayout name="africans">
    <template #fil-ariane>
      <AfricansFilAriane :segments="[{ libelle: t('coquille.recherche.page.titre') }]" />
    </template>

    <div class="flex flex-col gap-6">
      <header class="flex flex-col gap-4">
        <h1 class="text-[28px] text-af-encre">
          <template v-if="terme">{{ t('coquille.recherche.page.titre_avec_terme', { terme }) }}</template>
          <template v-else>{{ t('coquille.recherche.page.titre') }}</template>
        </h1>
        <form class="flex gap-2" role="search" @submit.prevent="valider">
          <label class="flex min-w-0 flex-1 items-center gap-3 rounded border border-af-bordure bg-af-surface px-3 focus-within:border-af-chocolat">
            <font-awesome-icon icon="fa-solid fa-magnifying-glass" class="text-af-atone" />
            <span class="sr-only">{{ t('coquille.recherche.aria_terme') }}</span>
            <input
              v-model="saisie"
              type="search"
              enterkeyhint="search"
              autocomplete="off"
              :placeholder="t('coquille.recherche.placeholder')"
              class="h-11 min-w-0 flex-1 bg-transparent text-af-encre outline-none placeholder:text-af-atone-2"
            >
          </label>
          <button type="submit" class="h-11 shrink-0 rounded bg-af-chocolat px-4 font-semibold text-af-surface">
            {{ t('coquille.recherche.page.chercher') }}
          </button>
        </form>
      </header>

      <!-- Sans terme -->
      <p v-if="terme.length < LONGUEUR_MIN_RECHERCHE" class="text-af-corps">
        {{ t('coquille.recherche.page.consigne', { n: LONGUEUR_MIN_RECHERCHE }) }}
      </p>

      <template v-else>
        <!-- Rubriques -->
        <nav v-if="apercu.length" :aria-label="t('coquille.recherche.page.rubriques')" class="flex flex-wrap gap-2">
          <button
            v-for="o in onglets"
            :key="o.cle || 'tout'"
            type="button"
            class="rounded-full border px-3 py-1 text-sm"
            :class="type === o.cle
              ? 'border-af-encre bg-af-encre text-af-surface'
              : 'border-af-bordure bg-af-surface text-af-corps hover:border-af-encre'"
            :aria-current="type === o.cle ? 'page' : undefined"
            @click="choisirType(o.cle)"
          >
            {{ o.libelle }} <span class="tabular-nums opacity-80">{{ o.total }}</span>
          </button>
        </nav>

        <p v-if="echecs > 0 && apercu.length" class="text-sm text-af-atone">
          {{ t('coquille.recherche.echec_partiel', echecs) }}
        </p>

        <!-- Chargement -->
        <div v-if="enChargement && !apercu.length && !liste.length" class="flex flex-col gap-2" aria-hidden="true">
          <div v-for="n in 5" :key="n" class="h-16 animate-pulse rounded bg-af-bordure/60" />
        </div>

        <!-- Vue « Tout » -->
        <template v-else-if="!type">
          <div v-if="apercu.length" class="flex flex-col gap-6">
            <section v-for="g in apercu" :key="g.cle" class="rounded-lg border border-af-bordure bg-af-surface">
              <div class="flex items-baseline justify-between gap-3 border-b border-af-bordure px-4 py-3">
                <h2 class="text-[18px] text-af-encre">
                  {{ t(g.categorie) }} <span class="text-sm tabular-nums text-af-atone">· {{ g.total }}</span>
                </h2>
                <button
                  v-if="g.total > g.resultats.length"
                  type="button"
                  class="text-sm text-af-chocolat hover:underline"
                  @click="choisirType(g.cle)"
                >
                  {{ t('coquille.recherche.page.voir_n', { n: g.total }) }}
                </button>
              </div>
              <ul>
                <li v-for="r in g.resultats" :key="r.id" class="border-b border-af-bordure last:border-0">
                  <RechercheLigneResultat :resultat="r" :terme="terme" />
                </li>
              </ul>
            </section>
          </div>
          <div v-else-if="!enChargement" class="rounded-lg border border-af-bordure bg-af-surface px-5 py-10 text-center">
            <p class="text-af-encre">
              <i18n-t scope="global" keypath="coquille.recherche.aucun_resultat" tag="span">
                <template #terme><strong class="font-semibold">«&nbsp;{{ terme }}&nbsp;»</strong></template>
              </i18n-t>
            </p>
            <p class="mt-1 text-sm text-af-atone">{{ t('coquille.recherche.essayer_autres') }}</p>
          </div>
        </template>

        <!-- Vue d'une rubrique -->
        <template v-else>
          <div v-if="erreurListe" class="rounded-lg border border-af-bordure bg-af-surface px-5 py-10 text-center">
            <p class="text-af-encre">{{ t('coquille.recherche.erreur') }}</p>
            <button type="button" class="mt-3 rounded border border-af-encre px-3 py-1.5 text-sm text-af-encre" @click="charger">
              {{ t('coquille.recherche.reessayer') }}
            </button>
          </div>
          <section v-else-if="liste.length" class="rounded-lg border border-af-bordure bg-af-surface">
            <h2 class="sr-only">{{ libelleType }}</h2>
            <ul>
              <li v-for="r in liste" :key="r.id" class="border-b border-af-bordure last:border-0">
                <RechercheLigneResultat :resultat="r" :terme="terme" />
              </li>
            </ul>
            <div class="flex flex-wrap items-center justify-between gap-3 border-t border-af-bordure px-4 py-3 text-sm text-af-atone">
              <span class="tabular-nums">{{ t('coquille.recherche.page.plage', { premier, dernier, total: totalListe }) }}</span>
              <div v-if="nombrePages > 1" class="flex gap-2">
                <button
                  type="button"
                  class="rounded border border-af-bordure px-3 py-1 text-af-encre disabled:opacity-40"
                  :disabled="page <= 1"
                  @click="allerPage(page - 1)"
                >
                  {{ t('coquille.recherche.page.precedente') }}
                </button>
                <button
                  type="button"
                  class="rounded border border-af-bordure px-3 py-1 text-af-encre disabled:opacity-40"
                  :disabled="page >= nombrePages"
                  @click="allerPage(page + 1)"
                >
                  {{ t('coquille.recherche.page.suivante') }}
                </button>
              </div>
            </div>
          </section>
          <div v-else-if="!enChargement" class="rounded-lg border border-af-bordure bg-af-surface px-5 py-10 text-center text-af-corps">
            {{ t('coquille.recherche.page.vide_rubrique', { rubrique: libelleType }) }}
          </div>
        </template>
      </template>
    </div>
  </NuxtLayout>
</template>
