<script setup lang="ts">
/**
 * Entrée d'AfroZMarket (`/marche-africain`), volet ZLECAf : la carte des filières de chaque pays et
 * l'annuaire des acteurs du commerce africain (autorités, chambres de
 * commerce, organismes de filière, normes, vendeurs, transporteurs,
 * transitaires). Un clic sur un pays ouvre sa page.
 *
 * Elle était sous `/marche-africain/zlecaf`, derrière les annonces : on
 * entrait par une liste vide. L'ancienne adresse redirige ici.
 */
import {
  useZlecaf, TYPES_ACTEUR, FAMILLES_FILIERE,
  type ActeurAPI, type FiliereAPI, type PaysCarteAPI,
} from '~/composables/useZlecaf'

definePageMeta({ layout: false })
useHead({
  title: 'AfroZMarket : filières et annuaire de la ZLECAf | AfricanS',
  meta: [{
    name: 'description',
    content: 'Les filières de chaque pays d’Afrique et l’annuaire des acteurs du commerce continental : autorités, chambres de commerce, normes, vendeurs, transporteurs et transitaires.',
  }],
})

const { listerFilieres, carte, listerActeurs } = useZlecaf()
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

onMounted(async () => {
  filieres.value = (await listerFilieres()) ?? []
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

const paysAvecFiliere = computed(() => pays.value.filter(p => p.a_filiere))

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
      <AfricansFilAriane :segments="[{ libelle: 'AfroZMarket' }]">
        <template #centre><MarcheVolets /></template>
        <template #action>
          <AfricansBouton icone="fa-solid fa-plus" @click="sInscrire">Inscrire mon organisation</AfricansBouton>
        </template>
      </AfricansFilAriane>
    </template>

    <div class="flex flex-col gap-10">
      <section class="flex flex-col gap-4" aria-labelledby="titre-carte">
        <div class="flex flex-wrap items-end justify-between gap-4">
          <div>
            <h2 id="titre-carte" class="text-[22px]/[1.3] text-af-encre">La carte des filières</h2>
            <p class="mt-1 max-w-prose text-[14px]/[1.5] text-af-corps">
              Ce que chaque pays produit et exporte. Choisissez une filière pour voir où elle se trouve,
              ou un pays pour ouvrir sa page.
            </p>
          </div>
          <label class="flex flex-col gap-1">
            <span class="text-[12px]/[1.4] font-semibold text-af-atone uppercase">Filière</span>
            <select
              v-model="filiere"
              class="h-10 min-w-56 rounded border border-af-bordure bg-af-surface px-3 text-[14px]/[1.4] focus:outline-2 focus:outline-af-chocolat"
            >
              <option value="">Toutes les filières</option>
              <optgroup v-for="g in filieresParFamille" :key="g.cle" :label="g.libelle">
                <option v-for="f in g.filieres" :key="f.slug" :value="f.slug">{{ f.nom }} ({{ f.nb_pays }})</option>
              </optgroup>
            </select>
          </label>
        </div>

        <div class="rounded-lg border border-af-bordure bg-af-surface p-4">
          <CommonCarteAfriqueValeurs
            :comptes="{}"
            :selected-iso="null"
            :couleur="couleur"
            :libelle-bulle="libelleBulle"
            :est-cliquable="estCliquable"
            bulle-vide=""
            @select="ouvrirPays"
          />
        </div>

        <p v-if="filiereChoisie" class="text-[14px]/[1.5] text-af-corps">
          <span class="font-semibold text-af-encre">{{ filiereChoisie.nom }}</span> :
          <template v-if="paysAvecFiliere.length">
            <template v-for="(p, i) in paysAvecFiliere" :key="p.id">
              <NuxtLink :to="`/marche-africain/zlecaf/${p.code_iso2.toLowerCase()}`" class="text-af-chocolat hover:underline">{{ p.nom }}</NuxtLink><span v-if="i < paysAvecFiliere.length - 1">, </span>
            </template>
          </template>
          <template v-else>aucun pays pour l’instant.</template>
        </p>
      </section>

      <section class="flex flex-col gap-4" aria-labelledby="titre-annuaire">
        <div>
          <h2 id="titre-annuaire" class="text-[22px]/[1.3] text-af-encre">L’annuaire des acteurs</h2>
          <p class="mt-1 max-w-prose text-[14px]/[1.5] text-af-corps">
            Chaque fiche est inscrite par l’organisation elle-même, puis vérifiée par l’équipe.
          </p>
        </div>

        <label class="relative block">
          <span class="sr-only">Rechercher un acteur</span>
          <font-awesome-icon icon="fa-solid fa-magnifying-glass" class="pointer-events-none absolute top-1/2 left-4 -translate-y-1/2 text-af-atone-2" />
          <input
            v-model="filtres.recherche"
            type="search"
            placeholder="Nom, produit, activité…"
            class="h-11 w-full rounded border border-af-bordure bg-af-surface pr-4 pl-11 text-[14px]/[1.4] placeholder:text-af-atone-2 focus:outline-2 focus:outline-af-chocolat"
          />
        </label>

        <div class="flex flex-wrap gap-2">
          <button
            type="button"
            class="rounded-full px-3 py-1.5 text-[12px]/[1.4] font-semibold transition"
            :class="filtres.type_acteur === '' ? 'bg-af-chocolat text-af-surface' : 'bg-af-fond text-af-corps hover:bg-af-bordure'"
            :aria-pressed="filtres.type_acteur === ''"
            @click="filtres.type_acteur = ''"
          >
            Tous
          </button>
          <button
            v-for="t in TYPES_ACTEUR"
            :key="t.valeur"
            type="button"
            class="rounded-full px-3 py-1.5 text-[12px]/[1.4] font-semibold transition"
            :class="filtres.type_acteur === t.valeur ? 'bg-af-chocolat text-af-surface' : 'bg-af-fond text-af-corps hover:bg-af-bordure'"
            :aria-pressed="filtres.type_acteur === t.valeur"
            @click="filtres.type_acteur = t.valeur"
          >
            {{ t.pluriel }}
          </button>
        </div>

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
      <AfricansPanneau titre="Filtrer l’annuaire" icone="fa-solid fa-sliders" action-libelle="Réinitialiser" @action="reinitialiser">
        <label class="flex flex-col gap-2">
          <span class="text-[12px]/[1.4] font-semibold text-af-atone uppercase">Pays</span>
          <select
            v-model="filtres.pays"
            class="h-10 rounded border border-af-bordure bg-af-surface px-3 text-[14px]/[1.4] focus:outline-2 focus:outline-af-chocolat"
          >
            <option value="">Tous les pays</option>
            <option v-for="p in pays" :key="p.id" :value="p.code_iso2">{{ p.nom }}</option>
          </select>
          <span class="text-[12px]/[1.4] text-af-atone">Les acteurs qui couvrent toute l’Afrique restent listés.</span>
        </label>
      </AfricansPanneau>

      <AfricansPanneau titre="Qu’est-ce que la ZLECAf ?" icone="fa-solid fa-earth-africa">
        <p class="text-[14px]/[1.5] text-af-corps">
          La Zone de libre-échange continentale africaine réunit les pays de l’Union africaine en un
          marché unique : moins de droits de douane entre eux, des règles communes. Encore faut-il
          savoir qui produit quoi, qui contrôle et qui transporte : c’est l’objet de cet annuaire.
        </p>
      </AfricansPanneau>

      <AfricansPanneau v-if="userStore.isAuthenticated" titre="Mon espace" icone="fa-solid fa-store">
        <AfricansBouton variante="secondaire" icone="fa-solid fa-list" vers="/marche-africain/zlecaf/mes-fiches">
          Mes fiches
        </AfricansBouton>
      </AfricansPanneau>
    </template>

    <AfricansModale
      v-model="inscriptionOuverte"
      titre="Inscrire mon organisation"
      sous-titre="Annuaire AfroZMarket de la ZLECAf"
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
