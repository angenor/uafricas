<script setup lang="ts">
/**
 * Le guichet d'AfroZMarket (variante A de la refonte) : « Je veux vendre du
 * cacao, de Côte d'Ivoire vers le Maroc ». Composé à partir des données déjà
 * servies : la fiche des deux pays (filières, importations, annuaire), la
 * filière (autres producteurs) et les annonces. Aucune route dédiée.
 *
 * La question vit dans l'URL (`?sens=vendre&filiere=cacao&de=ci&vers=ma`) :
 * on la partage telle quelle.
 */
import {
  useZlecaf, OUTILS_ZLECAF, SOURCE_IMPORTATIONS, formaterMusd, TYPES_ACTEUR,
  type ActeurAPI, type PaysZlecafAPI, type TypeActeur,
} from '~/composables/useZlecaf'
import { useMarcheAfricain } from '~/composables/useMarcheAfricain'

definePageMeta({ layout: false })

const route = useRoute()
const q = (cle: string) => {
  const v = route.query[cle]
  return typeof v === 'string' ? v.toLowerCase() : ''
}
const sens = computed<'vendre' | 'acheter'>(() => (q('sens') === 'acheter' ? 'acheter' : 'vendre'))
const slug = computed(() => q('filiere'))
const de = computed(() => q('de'))
const vers = computed(() => q('vers'))
const complet = computed(() => Boolean(slug.value && de.value && vers.value && de.value !== vers.value))

const { obtenirPays, obtenirFiliere } = useZlecaf()
const { listerAnnonces } = useMarcheAfricain()

const { data, status } = await useAsyncData(
  () => `zlecaf-guichet-${slug.value}-${de.value}-${vers.value}`,
  async () => {
    if (!complet.value) return null
    const [origine, destination, filiere, offres, demandes] = await Promise.all([
      obtenirPays(de.value),
      obtenirPays(vers.value),
      obtenirFiliere(slug.value),
      listerAnnonces({ pays: de.value, filiere: slug.value, sens: 'offre', par_page: 3 }),
      listerAnnonces({ pays: vers.value, filiere: slug.value, sens: 'demande', par_page: 3 }),
    ])
    return { origine, destination, filiere, offres, demandes }
  },
  { watch: [slug, de, vers] },
)

const origine = computed<PaysZlecafAPI | null>(() => data.value?.origine ?? null)
const destination = computed<PaysZlecafAPI | null>(() => data.value?.destination ?? null)
const filiere = computed(() => data.value?.filiere ?? null)

useHead(() => ({
  title: filiere.value && origine.value && destination.value
    ? `${filiere.value.nom} : ${origine.value.pays.nom} → ${destination.value.pays.nom} | AfroZMarket`
    : 'Le guichet | AfroZMarket',
}))
useApercuSocial(() => ({
  titre: filiere.value && origine.value && destination.value
    ? `${filiere.value.nom} : ${origine.value.pays.nom} → ${destination.value.pays.nom}`
    : 'Le guichet d’AfroZMarket',
  description: 'Le marché, qui contacter de chaque côté, les droits de douane et les annonces. AfroZMarket, le marché de la ZLECAf.',
}))

// ─── Le marché ───────────────────────────────────────────────────────────────
const rangOrigine = computed(() => origine.value?.filieres.find(f => f.slug === slug.value)?.rang ?? null)
const importation = computed(() => destination.value?.importations.find(i => i.filiere.slug === slug.value) ?? null)
const partOrigine = computed(() =>
  importation.value?.fournisseurs.find(f => f.code_iso2.toLowerCase() === de.value)?.part ?? null)
const autresAchats = computed(() =>
  (destination.value?.importations ?? []).filter(i => i.filiere.slug !== slug.value).slice(0, 6))
const autresProducteurs = computed(() =>
  (filiere.value?.producteurs ?? []).filter(p => ![de.value, vers.value].includes(p.code_iso2.toLowerCase())).slice(0, 8))
const lien = (changes: Record<string, string>) => ({
  path: '/marche-africain/guichet',
  query: { sens: sens.value, filiere: slug.value, de: de.value, vers: vers.value, ...changes },
})

// ─── Qui contacter ───────────────────────────────────────────────────────────
/** Ce qui encadre le commerce d'un pays, quelle que soit la filière. */
const TYPES_CADRE: TypeActeur[] = ['autorite_commerce', 'chambre_commerce', 'normes_controle']
const TYPES_FILIERE: TypeActeur[] = ['organisme_filiere', 'vendeur']
const TYPES_LOGISTIQUE: TypeActeur[] = ['transporteur', 'transitaire']
const declareFiliere = (a: ActeurAPI) => a.filieres.some(f => f.slug === slug.value)

const cote = (fiche: PaysZlecafAPI | null) => {
  const acteurs = fiche?.acteurs ?? []
  const cadre = acteurs.filter(a => TYPES_CADRE.includes(a.type_acteur as TypeActeur))
  const metier = acteurs.filter(a => TYPES_FILIERE.includes(a.type_acteur as TypeActeur) && declareFiliere(a))
  const manquants = [...TYPES_CADRE, 'organisme_filiere' as TypeActeur]
    .filter(t => !acteurs.some(a => a.type_acteur === t))
    .map(t => TYPES_ACTEUR.find(x => x.valeur === t)!.pluriel.toLowerCase())
  return { acteurs: [...metier, ...cadre], manquants }
}
const coteOrigine = computed(() => cote(origine.value))
const coteDestination = computed(() => cote(destination.value))
const logistique = computed(() => {
  const vus = new Set<string>()
  return [
    ...(origine.value?.acteurs ?? []),
    ...(destination.value?.acteurs ?? []),
    ...(origine.value?.acteurs_continentaux ?? []),
  ].filter((a) => {
    if (!TYPES_LOGISTIQUE.includes(a.type_acteur as TypeActeur) || vus.has(a.id)) return false
    vus.add(a.id)
    return true
  })
})

const offres = computed(() => data.value?.offres ?? null)
const demandes = computed(() => data.value?.demandes ?? null)
</script>

<template>
  <NuxtLayout name="africans">
    <template #fil-ariane>
      <AfricansFilAriane :segments="[{ libelle: 'AfroZMarket', vers: '/marche-africain' }, { libelle: 'Le guichet' }]" />
    </template>

    <div class="flex flex-col gap-8">
      <header class="flex flex-col gap-3">
        <h1 class="text-[28px]/[1.2] text-af-encre">Le guichet</h1>
        <MarchePhraseGuichet :sens="sens" :filiere="slug" :de="de" :vers="vers" />
      </header>

      <p v-if="!complet" class="text-[14px]/[1.5] text-af-corps">
        Choisissez un produit et deux pays : par exemple
        <NuxtLink
          :to="{ path: '/marche-africain/guichet', query: { sens: 'vendre', filiere: 'cacao', de: 'ci', vers: 'ma' } }"
          class="font-semibold text-af-chocolat hover:underline"
        >vendre du cacao, de Côte d’Ivoire vers le Maroc</NuxtLink>.
      </p>

      <div v-else-if="status === 'pending'" class="flex flex-col gap-4">
        <div v-for="n in 3" :key="n" class="h-32 animate-pulse rounded-lg bg-af-bordure" />
      </div>

      <div v-else-if="!origine || !destination || !filiere" class="rounded-lg border border-af-bordure bg-af-surface p-8 text-center">
        <p class="text-[16px]/[1.4] font-semibold text-af-encre">Ce produit ou ces pays ne sont pas dans AfroZMarket.</p>
      </div>

      <template v-else>
        <!-- 1. Le marché -->
        <section aria-labelledby="titre-marche" class="flex flex-col gap-3">
          <h2 id="titre-marche" class="text-[20px]/[1.3] text-af-encre">Le marché</h2>
          <div class="grid grid-cols-1 gap-3 md:grid-cols-2">
            <div class="flex flex-col gap-2 rounded-lg border border-af-bordure bg-af-surface p-4">
              <p class="flex items-center gap-2 text-[13px]/[1.4] font-semibold uppercase text-af-atone">
                <img :src="`https://flagcdn.com/w40/${de}.png`" alt="" class="h-3.5 w-5 rounded-sm object-cover" />
                {{ origine.pays.nom }}, au départ
              </p>
              <p v-if="rangOrigine" class="text-[15px]/[1.5] text-af-corps">
                {{ filiere.nom }} : <strong class="text-af-encre">{{ rangOrigine }}<sup>{{ rangOrigine === 1 ? 're' : 'e' }}</sup> filière</strong> du pays.
              </p>
              <p v-else class="text-[15px]/[1.5] text-af-corps">
                {{ filiere.nom }} ne fait pas partie de ses principales exportations.
              </p>
              <p v-if="sens === 'acheter' && autresProducteurs.length" class="text-[13px]/[1.5] text-af-corps">
                <span class="text-af-atone">Autres pays qui en produisent :</span>{{ ' ' }}
                <template v-for="(p, n) in autresProducteurs" :key="p.code_iso2">
                  <NuxtLink :to="lien({ de: p.code_iso2.toLowerCase() })" class="text-af-chocolat hover:underline">{{ p.nom }}</NuxtLink><template v-if="n < autresProducteurs.length - 1">, </template>
                </template>
              </p>
            </div>
            <div class="flex flex-col gap-2 rounded-lg border border-af-bordure bg-af-surface p-4">
              <p class="flex items-center gap-2 text-[13px]/[1.4] font-semibold uppercase text-af-atone">
                <img :src="`https://flagcdn.com/w40/${vers}.png`" alt="" class="h-3.5 w-5 rounded-sm object-cover" />
                {{ destination.pays.nom }}, à l’arrivée
              </p>
              <template v-if="importation">
                <p class="text-[15px]/[1.5] text-af-corps">
                  En achète <strong class="tabular-nums text-af-encre">{{ formaterMusd(importation.valeur_musd) }} par an</strong>
                  à d’autres pays d’Afrique, surtout à
                  {{ importation.fournisseurs.map(f => `${f.nom} (${f.part} %)`).join(', ') }}.
                </p>
                <p class="text-[14px]/[1.5]" :class="partOrigine ? 'text-af-vert' : 'text-af-corps'">
                  <template v-if="partOrigine">{{ origine.pays.nom }} y fournit déjà {{ partOrigine }} % : la route existe.</template>
                  <template v-else>{{ origine.pays.nom }} n’est pas parmi ses premiers fournisseurs africains : une place à prendre.</template>
                </p>
              </template>
              <p v-else class="text-[15px]/[1.5] text-af-corps">
                N’en achète pas à d’autres pays d’Afrique, d’après les relevés : un marché à ouvrir, ou qu’il sert hors du continent.
              </p>
              <p v-if="autresAchats.length" class="text-[13px]/[1.5] text-af-corps">
                <span class="text-af-atone">Achète aussi en Afrique :</span>{{ ' ' }}
                <template v-for="(i, n) in autresAchats" :key="i.filiere.slug">
                  <NuxtLink :to="lien({ filiere: i.filiere.slug })" class="text-af-chocolat hover:underline">{{ i.filiere.nom }}</NuxtLink><template v-if="n < autresAchats.length - 1">, </template>
                </template>
              </p>
            </div>
          </div>
          <p class="text-[12px]/[1.4] text-af-atone">
            {{ SOURCE_IMPORTATIONS }} Filières : OEC et CNUCED.
            <NuxtLink :to="`/marche-africain/filieres/${filiere.slug}`" class="underline hover:text-af-chocolat">Toute la filière {{ filiere.nom.toLowerCase() }}</NuxtLink>
          </p>
        </section>

        <!-- 2. Droits et règles -->
        <section aria-labelledby="titre-regles" class="flex flex-col gap-3 rounded-lg border border-af-bordure bg-af-surface p-4">
          <h2 id="titre-regles" class="text-[16px]/[1.3] text-af-encre">Droits de douane et règles d’origine</h2>
          <p class="text-[14px]/[1.5] text-af-corps">
            Sous la ZLECAf, un produit né dans le pays de départ entre dans le pays d’arrivée avec des droits réduits,
            si les deux pays appliquent l’accord à ce produit et si la règle d’origine est respectée.
            Les droits exacts se lisent dans l’e-Tariff Book, en choisissant les deux pays et le code du produit.
          </p>
          <p class="flex flex-wrap gap-x-5 gap-y-2 text-[14px]/[1.4]">
            <a :href="OUTILS_ZLECAF.etariff" target="_blank" rel="noopener" class="inline-flex items-center gap-1.5 font-semibold text-af-chocolat hover:underline">
              Droits de douane ZLECAf (e-Tariff Book) <font-awesome-icon icon="fa-solid fa-arrow-up-right-from-square" class="text-[12px]" />
            </a>
            <a :href="OUTILS_ZLECAF.regles_origine" target="_blank" rel="noopener" class="inline-flex items-center gap-1.5 font-semibold text-af-chocolat hover:underline">
              Règles d’origine (manuel, en anglais) <font-awesome-icon icon="fa-solid fa-arrow-up-right-from-square" class="text-[12px]" />
            </a>
          </p>
        </section>

        <!-- 3. Qui contacter -->
        <section aria-labelledby="titre-contacter" class="flex flex-col gap-5">
          <h2 id="titre-contacter" class="text-[20px]/[1.3] text-af-encre">Qui contacter</h2>
          <div
            v-for="bloc in [
              { cle: 'origine', titre: `Au départ : ${origine.pays.nom}`, ...coteOrigine, iso: de },
              { cle: 'entre', titre: 'Entre les deux', acteurs: logistique, manquants: logistique.length ? [] : ['transporteurs', 'transitaires'], iso: '' },
              { cle: 'destination', titre: `À l’arrivée : ${destination.pays.nom}`, ...coteDestination, iso: vers },
            ]"
            :key="bloc.cle"
            class="flex flex-col gap-3"
          >
            <h3 class="flex items-center gap-2 text-[16px]/[1.3] text-af-encre">
              <img v-if="bloc.iso" :src="`https://flagcdn.com/w40/${bloc.iso}.png`" alt="" class="h-3.5 w-5 rounded-sm object-cover" />
              <font-awesome-icon v-else icon="fa-solid fa-truck-fast" class="text-af-chocolat" />
              {{ bloc.titre }}
            </h3>
            <div v-if="bloc.acteurs.length" class="grid grid-cols-1 gap-3 md:grid-cols-2">
              <MarcheZlecafCarteActeur v-for="a in bloc.acteurs" :key="a.id" :acteur="a" :sans-pays="Boolean(bloc.iso)" />
            </div>
            <p v-if="bloc.manquants.length" class="text-[13px]/[1.5] text-af-corps">
              <span class="text-af-atone">Pas encore dans l’annuaire :</span> {{ bloc.manquants.join(', ') }}.
              <NuxtLink
                :to="bloc.iso ? `/marche-africain/zlecaf/${bloc.iso}?onglet=contacts` : '/marche-africain'"
                class="text-af-chocolat hover:underline"
              >Inscrire une organisation</NuxtLink>
            </p>
          </div>
        </section>

        <!-- 4. Annonces -->
        <section aria-labelledby="titre-annonces-guichet" class="flex flex-col gap-4">
          <h2 id="titre-annonces-guichet" class="text-[20px]/[1.3] text-af-encre">Annonces</h2>
          <div class="flex flex-col gap-3">
            <div class="flex flex-wrap items-baseline justify-between gap-2">
              <h3 class="text-[16px]/[1.3] text-af-encre">Offres · {{ origine.pays.nom }}</h3>
              <NuxtLink
                :to="{ path: '/marche-africain/annonces', query: { pays: de, filiere: slug, sens: 'offre' } }"
                class="text-[14px]/[1.4] font-semibold text-af-chocolat hover:underline"
              >Voir les {{ offres?.total ?? 0 }}</NuxtLink>
            </div>
            <div v-if="offres?.annonces.length" class="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3">
              <MarcheAnnonceCard v-for="a in offres.annonces" :key="a.id" :annonce="a" />
            </div>
            <p v-else class="text-[14px]/[1.5] text-af-corps">Aucune offre pour l’instant.</p>
          </div>
          <div class="flex flex-col gap-3">
            <div class="flex flex-wrap items-baseline justify-between gap-2">
              <h3 class="text-[16px]/[1.3] text-af-encre">Demandes d’achat · {{ destination.pays.nom }}</h3>
              <NuxtLink
                :to="{ path: '/marche-africain/annonces', query: { pays: vers, filiere: slug, sens: 'demande' } }"
                class="text-[14px]/[1.4] font-semibold text-af-chocolat hover:underline"
              >Voir les {{ demandes?.total ?? 0 }}</NuxtLink>
            </div>
            <div v-if="demandes?.annonces.length" class="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3">
              <MarcheAnnonceCard v-for="a in demandes.annonces" :key="a.id" :annonce="a" />
            </div>
            <p v-else class="text-[14px]/[1.5] text-af-corps">Aucune demande pour l’instant.</p>
          </div>
          <p class="text-[14px]/[1.5] text-af-corps">
            <NuxtLink
              :to="{ path: '/marche-africain/annonces', query: { sens: sens === 'vendre' ? 'offre' : 'demande', filiere: slug, publier: '1' } }"
              class="font-semibold text-af-chocolat hover:underline"
            >{{ sens === 'vendre' ? 'Publier une offre' : 'Publier une demande d’achat' }}</NuxtLink>
            : elle paraîtra ici et sur la page de la filière.
          </p>
        </section>
      </template>
    </div>

    <template #rail>
      <AfricansPanneau titre="AfroZMarket" icone="fa-solid fa-earth-africa">
        <div class="flex flex-col gap-3">
          <AfricansBouton variante="secondaire" icone="fa-solid fa-layer-group" vers="/marche-africain/filieres">
            Toutes les filières
          </AfricansBouton>
          <AfricansBouton variante="secondaire" icone="fa-solid fa-map-location-dot" vers="/marche-africain">
            La carte des filières
          </AfricansBouton>
        </div>
      </AfricansPanneau>
    </template>
  </NuxtLayout>
</template>
