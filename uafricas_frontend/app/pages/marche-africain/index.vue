<script setup lang="ts">
/**
 * Entrée d'AfroZmarket (`/marche-africain`), volet ZLECAf : la carte des filières de chaque pays et
 * l'annuaire des acteurs du commerce africain (autorités, chambres de
 * commerce, organismes de filière, normes, vendeurs, transporteurs,
 * transitaires). Un clic sur un pays ouvre sa page.
 *
 * Elle était sous `/marche-africain/zlecaf`, derrière les annonces : on
 * entrait par une liste vide. L'ancienne adresse redirige ici.
 *
 * Étape 2 de la refonte : une seule barre de filtres (filière, pays, type
 * d'acteur) au-dessus de la carte, qui règle la carte ET l'annuaire ; les
 * filières les plus répandues en vignettes ; une légende dans la carte ; les
 * pays d'une filière en tuiles (drapeau, rang de la filière dans le pays).
 */
import {
  useZlecaf, TYPES_ACTEUR, FAMILLES_FILIERE, ICONES_FAMILLE,
  type ActeurAPI, type FiliereAPI, type PaysCarteAPI,
} from '~/composables/useZlecaf'

definePageMeta({ layout: false })
useHead({
  title: 'AfroZmarket : filières et annuaire de la ZLECAf | AfricanS',
  meta: [{
    name: 'description',
    content: 'Les filières de chaque pays d’Afrique et l’annuaire des acteurs du commerce continental : autorités, chambres de commerce, normes, vendeurs, transporteurs et transitaires.',
  }],
})

const { listerFilieres, carte, listerActeurs, mesPaysReferent } = useZlecaf()
const userStore = useUserStore()
const { redirigerVersConnexion } = useAuth()

const filieres = ref<FiliereAPI[]>([])
const pays = ref<PaysCarteAPI[]>([])
const route = useRoute()
const filiere = ref(typeof route.query.filiere === 'string' ? route.query.filiere : '')

const acteurs = ref<ActeurAPI[]>([])
const total = ref(0)
const page = ref(1)
const chargement = ref(true)
const filtres = reactive({ type_acteur: '', pays: '', recherche: '' })

const inscriptionOuverte = ref(false)
const decouverteOuverte = ref(false)
const confirmation = ref(false)

const parIso = computed(() => Object.fromEntries(pays.value.map(p => [p.code_iso2.toLowerCase(), p])))
const filiereChoisie = computed(() => filieres.value.find(f => f.slug === filiere.value))

const chargerCarte = async () => {
  pays.value = (await carte(filiere.value || undefined)) ?? []
}

const chargerActeurs = async () => {
  chargement.value = true
  try {
    const res = await listerActeurs({ ...filtres, filiere: filiere.value, page: page.value })
    acteurs.value = res?.acteurs ?? []
    total.value = res?.total ?? 0
  }
  finally {
    chargement.value = false
  }
}

const paysOuverts = computed(() => pays.value.filter(p => p.lancement === 'ouvert'))
const estReferent = ref(false)

onMounted(async () => {
  if (userStore.isAuthenticated) {
    mesPaysReferent().then(p => { estReferent.value = Boolean(p?.length) }).catch(() => {})
  }
  // La carte ne montre que ce que des pays produisent : les filières seulement
  // achetées (céréales, médicaments…) vivent sur leurs pages et au guichet.
  filieres.value = ((await listerFilieres()) ?? []).filter(f => f.nb_pays > 0)
  await Promise.all([chargerCarte(), chargerActeurs()])
})

// La recherche du bandeau peut viser une filière alors qu'on est déjà ici.
watch(() => route.query.filiere, (valeur) => {
  const v = typeof valeur === 'string' ? valeur : ''
  if (v !== filiere.value) filiere.value = v
})

watch(filiere, (valeur) => {
  // L'URL garde la filière : on partage « où trouve-t-on le cacao ? ».
  navigateTo({ query: valeur ? { filiere: valeur } : {} }, { replace: true })
  page.value = 1
  chargerCarte()
  chargerActeurs()
})

let minuterie: ReturnType<typeof setTimeout> | undefined
watch(() => [filtres.type_acteur, filtres.pays], () => {
  page.value = 1
  chargerActeurs()
})
watch(() => filtres.recherche, () => {
  clearTimeout(minuterie)
  minuterie = setTimeout(() => {
    page.value = 1
    chargerActeurs()
  }, 300)
})
watch(page, chargerActeurs)

const totalPages = computed(() => Math.max(1, Math.ceil(total.value / 20)))

/** Sans filière : teinte selon que le pays a des filières. Avec : celles qui l'ont ressortent. */
const couleur = (_v: number, iso: string): string => {
  const p = parIso.value[iso]
  if (!p) return 'var(--color-af-bordure)'
  if (filiere.value) return p.a_filiere ? 'var(--color-af-chocolat)' : 'var(--color-af-bordure)'
  return p.nb_filieres > 0 ? 'var(--color-af-atone-2)' : 'var(--color-af-bordure)'
}
const libelleBulle = (_v: number, iso: string): string => {
  const p = parIso.value[iso]
  if (!p) return ''
  const n = p.nb_acteurs
  return `${p.nb_filieres} filière${p.nb_filieres > 1 ? 's' : ''} · ${n} acteur${n > 1 ? 's' : ''}`
}
const estCliquable = (iso: string) => Boolean(parIso.value[iso])
const ouvrirPays = (iso: string) => navigateTo(`/marche-africain/zlecaf/${iso.toLowerCase()}`)

const filieresParFamille = computed(() => {
  const groupes: Record<string, FiliereAPI[]> = {}
  for (const f of filieres.value) (groupes[f.famille] ??= []).push(f)
  return Object.entries(FAMILLES_FILIERE)
    .filter(([cle]) => groupes[cle]?.length)
    .map(([cle, libelle]) => ({ cle, libelle, filieres: groupes[cle]! }))
})

/** Les pays de la filière choisie, de celui où elle compte le plus au moins. */
const paysAvecFiliere = computed(() =>
  pays.value
    .filter(p => p.a_filiere)
    .sort((a, b) => (a.rang_filiere ?? 99) - (b.rang_filiere ?? 99) || a.nom.localeCompare(b.nom)))

/** Les 8 filières présentes dans le plus de pays : l'entrée la plus courte. */
const filieresVedettes = computed(() =>
  [...filieres.value].sort((a, b) => b.nb_pays - a.nb_pays || a.nom.localeCompare(b.nom)).slice(0, 8))
const basculerFiliere = (slug: string) => { filiere.value = filiere.value === slug ? '' : slug }

const paysChoisi = computed(() => pays.value.find(p => p.code_iso2 === filtres.pays))
const legende = computed(() => {
  if (filiereChoisie.value) {
    const n = paysAvecFiliere.value.length
    return `En brun, ${n} pays où « ${filiereChoisie.value.nom} » compte parmi les principales filières.`
  }
  return 'En gris foncé, les pays dont les filières sont renseignées.'
})

const reinitialiser = () => {
  filtres.type_acteur = ''
  filtres.pays = ''
  filtres.recherche = ''
  filiere.value = ''
}

const sInscrire = () => {
  if (!userStore.isAuthenticated) return redirigerVersConnexion()
  inscriptionOuverte.value = true
}
const onEnregistre = () => {
  inscriptionOuverte.value = false
  confirmation.value = true
}
</script>

<template>
  <NuxtLayout name="africans">
    <template #bandeau>
      <MarcheBandeau @aide="decouverteOuverte = true" />
    </template>

    <template #fil-ariane>
      <AfricansFilAriane :segments="[{ libelle: 'AfroZmarket' }]">
        <template #centre><MarcheVolets /></template>
        <template #action>
          <AfricansBouton icone="fa-solid fa-plus" @click="sInscrire">Inscrire mon organisation</AfricansBouton>
        </template>
      </AfricansFilAriane>
    </template>

    <div class="flex flex-col gap-10">
      <section class="flex flex-col gap-3" aria-labelledby="titre-guichet">
        <h2 id="titre-guichet" class="text-[22px]/[1.3] text-af-encre">Commercer d’un pays à l’autre</h2>
        <MarchePhraseGuichet compact />
      </section>

      <section class="flex flex-col gap-4" aria-labelledby="titre-carte">
        <div>
          <h2 id="titre-carte" class="text-[22px]/[1.3] text-af-encre">La carte des filières</h2>
          <p class="mt-1 max-w-prose text-[14px]/[1.5] text-af-corps">
            Ce que chaque pays produit et exporte. Choisissez une filière pour voir où elle se trouve,
            ou un pays pour ouvrir sa page.
          </p>
        </div>

        <!-- Une seule barre : elle règle la carte et l'annuaire. -->
        <div class="grid grid-cols-1 gap-3 sm:grid-cols-3">
          <label class="flex min-w-0 flex-col gap-1">
            <span class="text-[12px]/[1.4] font-semibold text-af-atone uppercase">Filière</span>
            <select
              v-model="filiere"
              class="w-full min-w-0 h-10 rounded border border-af-bordure bg-af-surface px-3 text-[14px]/[1.4] focus:outline-2 focus:outline-af-chocolat"
            >
              <option value="">Toutes les filières</option>
              <optgroup v-for="g in filieresParFamille" :key="g.cle" :label="g.libelle">
                <option v-for="f in g.filieres" :key="f.slug" :value="f.slug">{{ f.nom }} ({{ f.nb_pays }})</option>
              </optgroup>
            </select>
          </label>
          <label class="flex min-w-0 flex-col gap-1">
            <span class="text-[12px]/[1.4] font-semibold text-af-atone uppercase">Pays</span>
            <select
              v-model="filtres.pays"
              class="w-full min-w-0 h-10 rounded border border-af-bordure bg-af-surface px-3 text-[14px]/[1.4] focus:outline-2 focus:outline-af-chocolat"
            >
              <option value="">Tous les pays</option>
              <option v-for="p in pays" :key="p.id" :value="p.code_iso2">{{ p.nom }}</option>
            </select>
          </label>
          <label class="flex min-w-0 flex-col gap-1">
            <span class="text-[12px]/[1.4] font-semibold text-af-atone uppercase">Type d’acteur</span>
            <select
              v-model="filtres.type_acteur"
              class="w-full min-w-0 h-10 rounded border border-af-bordure bg-af-surface px-3 text-[14px]/[1.4] focus:outline-2 focus:outline-af-chocolat"
            >
              <option value="">Tous les acteurs</option>
              <option v-for="ta in TYPES_ACTEUR" :key="ta.valeur" :value="ta.valeur">{{ ta.pluriel }}</option>
            </select>
          </label>
        </div>

        <!-- Les filières les plus répandues, à portée d'un clic -->
        <ul class="grid grid-cols-2 gap-2 sm:grid-cols-4" aria-label="Filières les plus répandues">
          <li v-for="f in filieresVedettes" :key="f.slug">
            <button
              type="button"
              class="flex w-full items-center gap-3 rounded border px-3 py-2.5 text-start transition focus-visible:outline-2 focus-visible:outline-af-chocolat"
              :class="filiere === f.slug ? 'border-af-chocolat bg-af-chocolat text-af-surface' : 'border-af-bordure bg-af-surface text-af-encre hover:border-af-chocolat'"
              :aria-pressed="filiere === f.slug"
              @click="basculerFiliere(f.slug)"
            >
              <font-awesome-icon :icon="ICONES_FAMILLE[f.famille] ?? 'fa-solid fa-seedling'" class="size-4 shrink-0" :class="filiere === f.slug ? '' : 'text-af-chocolat'" />
              <span class="min-w-0">
                <span class="block truncate text-[14px]/[1.3] font-semibold">{{ f.nom }}</span>
                <span class="block text-[12px]/[1.3] tabular-nums" :class="filiere === f.slug ? '' : 'text-af-atone'">{{ f.nb_pays }} pays</span>
              </span>
            </button>
          </li>
        </ul>

        <figure class="rounded-lg border border-af-bordure bg-af-surface p-4">
          <CommonCarteAfriqueValeurs
            :comptes="{}"
            :selected-iso="paysChoisi ? paysChoisi.code_iso2.toLowerCase() : null"
            :couleur="couleur"
            :libelle-bulle="libelleBulle"
            :est-cliquable="estCliquable"
            bulle-vide=""
            @select="ouvrirPays"
          />
          <figcaption class="mt-3 flex flex-wrap items-center gap-x-4 gap-y-1 border-t border-af-bordure pt-3 text-[13px]/[1.4] text-af-corps">
            <span class="inline-flex items-center gap-2">
              <span class="size-3 shrink-0 rounded-sm" :class="filiereChoisie ? 'bg-af-chocolat' : 'bg-af-atone-2'" aria-hidden="true" />
              {{ legende }}
            </span>
            <span class="text-af-atone">Touchez un pays pour ouvrir sa page.</span>
          </figcaption>
        </figure>

        <div v-if="filiereChoisie" class="flex flex-col gap-3">
          <div class="flex flex-wrap items-baseline justify-between gap-2">
            <h3 class="text-[16px]/[1.3] text-af-encre">{{ filiereChoisie.nom }} : où la trouver</h3>
            <NuxtLink
              :to="`/marche-africain/filieres/${filiereChoisie.slug}`"
              class="text-[14px]/[1.4] font-semibold text-af-chocolat hover:underline"
            >Qui l’achète, qui la travaille</NuxtLink>
          </div>
          <ul v-if="paysAvecFiliere.length" class="grid grid-cols-2 gap-2 sm:grid-cols-3 lg:grid-cols-4">
            <li v-for="p in paysAvecFiliere" :key="p.id">
              <NuxtLink
                :to="`/marche-africain/zlecaf/${p.code_iso2.toLowerCase()}`"
                class="flex items-center gap-3 rounded border border-af-bordure bg-af-surface px-3 py-2.5 transition hover:border-af-chocolat"
              >
                <img :src="`https://flagcdn.com/${p.code_iso2.toLowerCase()}.svg`" alt="" class="h-5 w-7 shrink-0 rounded-sm border border-af-bordure object-cover" />
                <span class="min-w-0">
                  <span class="block truncate text-[14px]/[1.3] font-semibold text-af-encre">{{ p.nom }}</span>
                  <span v-if="p.rang_filiere" class="block text-[12px]/[1.3] tabular-nums text-af-atone">
                    {{ p.rang_filiere === 1 ? '1ʳᵉ filière du pays' : `${p.rang_filiere}ᵉ filière du pays` }}
                  </span>
                </span>
              </NuxtLink>
            </li>
          </ul>
          <p v-else class="text-[14px]/[1.5] text-af-corps">Aucun pays pour l’instant.</p>
        </div>

        <p class="text-[12px]/[1.4] text-af-atone">
          Principales exportations de chaque pays d’après l’Observatoire de la complexité économique (OEC) et la CNUCED,
          relevées en décembre 2026, corrigées par l’équipe.
        </p>
      </section>

      <section class="flex flex-col gap-4" aria-labelledby="titre-annuaire">
        <div>
          <h2 id="titre-annuaire" class="text-[22px]/[1.3] text-af-encre">L’annuaire des acteurs</h2>
          <p class="mt-1 max-w-prose text-[14px]/[1.5] text-af-corps">
            Les institutions publiques sont relevées par l’équipe d’après leurs sources ; les autres fiches
            sont inscrites par l’organisation elle-même, puis vérifiées. La barre au-dessus de la carte filtre aussi cette liste.
          </p>
        </div>

        <label class="relative block">
          <span class="sr-only">Rechercher un acteur</span>
          <font-awesome-icon icon="fa-solid fa-magnifying-glass" class="pointer-events-none absolute top-1/2 start-4 -translate-y-1/2 text-af-atone-2" />
          <input
            v-model="filtres.recherche"
            type="search"
            placeholder="Nom, produit, activité…"
            class="h-11 w-full rounded border border-af-bordure bg-af-surface pe-4 ps-11 text-[14px]/[1.4] placeholder:text-af-atone-2 focus:outline-2 focus:outline-af-chocolat"
          />
        </label>

        <p class="text-[14px]/[1.4] text-af-atone">
          <span class="font-semibold text-af-encre tabular-nums">{{ total }}</span> acteur{{ total > 1 ? 's' : '' }}
        </p>

        <div v-if="chargement" class="grid gap-5 sm:grid-cols-2">
          <div v-for="n in 4" :key="n" class="h-56 animate-pulse rounded-lg bg-af-bordure" />
        </div>

        <div v-else-if="acteurs.length" class="grid gap-5 sm:grid-cols-2">
          <MarcheZlecafCarteActeur v-for="a in acteurs" :key="a.id" :acteur="a" />
        </div>

        <div v-else class="rounded-lg border border-af-bordure bg-af-surface p-10 text-center">
          <font-awesome-icon icon="fa-solid fa-building" class="text-3xl text-af-atone-2" />
          <p class="mt-4 text-[16px]/[1.4] font-semibold text-af-encre">Aucun acteur ne correspond</p>
          <p class="mx-auto mt-2 max-w-prose text-[14px]/[1.5] text-af-corps">
            L’annuaire se remplit au fil des inscriptions. Vous représentez une chambre de commerce,
            une coopérative ou un transporteur ? Inscrivez-la.
          </p>
          <div class="mt-6 flex flex-wrap justify-center gap-3">
            <AfricansBouton icone="fa-solid fa-plus" @click="sInscrire">Inscrire mon organisation</AfricansBouton>
            <AfricansBouton variante="secondaire" icone="fa-solid fa-rotate-left" @click="reinitialiser">Effacer les filtres</AfricansBouton>
          </div>
        </div>

        <nav v-if="totalPages > 1" class="flex items-center justify-center gap-3" aria-label="Pages">
          <AfricansBoutonIcone
            icone="fa-solid fa-chevron-left"
            libelle="Page précédente"
            :desactive="page === 1"
            @click="page--"
          />
          <span class="text-[14px]/[1.4] tabular-nums text-af-corps">{{ page }} / {{ totalPages }}</span>
          <AfricansBoutonIcone
            icone="fa-solid fa-chevron-right"
            libelle="Page suivante"
            :desactive="page === totalPages"
            @click="page++"
          />
        </nav>
      </section>
    </div>

    <template #rail>
      <AfricansPanneau titre="Qu’est-ce que la ZLECAf ?" icone="fa-solid fa-earth-africa">
        <p class="text-[14px]/[1.5] text-af-corps">
          La Zone de libre-échange continentale africaine réunit les pays de l’Union africaine en un
          marché unique : moins de droits de douane entre eux, des règles communes. Encore faut-il
          savoir qui produit quoi, qui contrôle et qui transporte : c’est l’objet de cet annuaire.
        </p>
      </AfricansPanneau>

      <AfricansPanneau titre="Par produit" icone="fa-solid fa-layer-group">
        <p class="mb-3 text-[14px]/[1.5] text-af-corps">Pour chaque produit, qui le produit et qui l’achète en Afrique.</p>
        <AfricansBouton variante="secondaire" icone="fa-solid fa-layer-group" vers="/marche-africain/filieres">
          Toutes les filières
        </AfricansBouton>
      </AfricansPanneau>

      <AfricansPanneau titre="Pays ouverts" icone="fa-solid fa-user-check">
        <p class="mb-3 text-[14px]/[1.5] text-af-corps">
          AfroZmarket ouvre pays par pays : un référent sur place y vérifie les fiches de l’annuaire.
        </p>
        <ul v-if="paysOuverts.length" class="flex flex-wrap gap-2">
          <li v-for="p in paysOuverts" :key="p.id">
            <NuxtLink
              :to="`/marche-africain/zlecaf/${p.code_iso2.toLowerCase()}`"
              class="flex items-center gap-1.5 rounded border border-af-bordure px-2 py-1 text-[13px]/[1.3] text-af-encre hover:border-af-chocolat"
            >
              <img :src="`https://flagcdn.com/w20/${p.code_iso2.toLowerCase()}.png`" alt="" class="h-3 w-4 rounded-sm object-cover" />
              {{ p.nom }}
            </NuxtLink>
          </li>
        </ul>
        <p v-else class="text-[13px]/[1.4] text-af-atone">Les premiers pays ouvrent bientôt.</p>
      </AfricansPanneau>

      <AfricansPanneau v-if="userStore.isAuthenticated" titre="Mon espace" icone="fa-solid fa-store">
        <div class="flex flex-col gap-3">
          <AfricansBouton variante="secondaire" icone="fa-solid fa-list" vers="/marche-africain/zlecaf/mes-fiches">
            Mes fiches
          </AfricansBouton>
          <AfricansBouton v-if="estReferent" variante="secondaire" icone="fa-solid fa-user-check" vers="/marche-africain/referent">
            Espace référent
          </AfricansBouton>
        </div>
      </AfricansPanneau>
    </template>

    <AfricansModale
      v-model="inscriptionOuverte"
      titre="Inscrire mon organisation"
      sous-titre="Annuaire AfroZmarket de la ZLECAf"
      icone="fa-solid fa-plus"
      taille="large"
    >
      <MarcheZlecafFormulaireActeur
        v-if="inscriptionOuverte"
        :pays-iso="filtres.pays || undefined"
        @enregistre="onEnregistre"
        @annuler="inscriptionOuverte = false"
      />
    </AfricansModale>

    <MarcheDecouverteModale v-model="decouverteOuverte" />

    <AfricansModale v-model="confirmation" titre="Fiche envoyée" icone="fa-solid fa-circle-check">
      <div class="flex flex-col gap-4">
        <p class="text-[14px]/[1.5] text-af-corps">
          Votre fiche est entre les mains de l’équipe, qui vérifie les informations avant de la publier.
          Vous suivez son état dans « Mes fiches ».
        </p>
        <div class="flex justify-end gap-3">
          <AfricansBouton variante="secondaire" @click="confirmation = false">Fermer</AfricansBouton>
          <AfricansBouton vers="/marche-africain/zlecaf/mes-fiches">Mes fiches</AfricansBouton>
        </div>
      </div>
    </AfricansModale>
  </NuxtLayout>
</template>
