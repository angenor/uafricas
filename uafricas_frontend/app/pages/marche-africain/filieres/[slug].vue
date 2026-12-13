<script setup lang="ts">
/**
 * Page d'une filière d'AfroZMarket (variante C de la refonte) : qui la
 * produit, qui l'achète en Afrique et à qui, qui la travaille, et les
 * annonces qui s'y rattachent. Photo libre pour les filières illustrées
 * (`utils/photosFilieres`), pictogramme sinon.
 */
import {
  useZlecaf, FAMILLES_FILIERE, ICONES_FAMILLE, SOURCE_IMPORTATIONS, formaterMusd,
  type FiliereDetailAPI,
} from '~/composables/useZlecaf'

definePageMeta({ layout: false })

const route = useRoute()
const slug = computed(() => String(route.params.slug).toLowerCase())
const { obtenirFiliere } = useZlecaf()
const userStore = useUserStore()
const { redirigerVersConnexion } = useAuth()

const { data, status, error } = await useAsyncData(
  () => `zlecaf-filiere-${slug.value}`,
  () => obtenirFiliere(slug.value),
  { watch: [slug] },
)
const filiere = computed<FiliereDetailAPI | null>(() => data.value ?? null)
const photo = computed(() => (filiere.value ? photoFiliere(filiere.value.slug) : null))

useHead(() => ({
  title: filiere.value ? `${filiere.value.nom} : qui la produit, qui l’achète | AfroZMarket` : 'AfroZMarket | AfricanS',
}))
useApercuSocial(() => filiere.value && {
  titre: `${filiere.value.nom} en Afrique : qui la produit, qui l’achète`,
  description: `${filiere.value.producteurs.length} pays producteurs, ${filiere.value.importateurs.length} pays acheteurs en Afrique. AfroZMarket, le marché de la ZLECAf.`,
  image: photo.value?.url,
})

// ─── Carte : producteurs en brun, acheteurs en vert, les deux en encre ──────
const producteurs = computed(() => new Set(filiere.value?.producteurs.map(p => p.code_iso2.toLowerCase()) ?? []))
const acheteurs = computed(() => new Map(filiere.value?.importateurs.map(i => [i.pays.code_iso2.toLowerCase(), i]) ?? []))
/** En dessous d'1 M$ par an, un achat est trop petit pour colorer la carte (il reste dans la liste). */
const SEUIL_CARTE_MUSD = 1
const couleur = (_v: number, iso: string) => {
  const p = producteurs.value.has(iso)
  const a = (acheteurs.value.get(iso)?.valeur_musd ?? 0) >= SEUIL_CARTE_MUSD
  if (p && a) return 'var(--color-af-encre)'
  if (p) return 'var(--color-af-chocolat)'
  if (a) return 'var(--color-af-vert)'
  return 'var(--color-af-bordure)'
}
const libelleBulle = (_v: number, iso: string) => {
  const rang = filiere.value?.producteurs.find(p => p.code_iso2.toLowerCase() === iso)?.rang
  const achat = acheteurs.value.get(iso)
  return [
    rang ? `${rang}${rang === 1 ? 're' : 'e'} filière du pays` : null,
    achat ? `achète ${formaterMusd(achat.valeur_musd)} par an` : null,
  ].filter(Boolean).join(' · ')
}
const ouvrirPays = (iso: string) => navigateTo(`/marche-africain/zlecaf/${iso.toLowerCase()}`)

// ─── Acheteurs : les 10 premiers, le reste sur demande ──────────────────────
const NB_ACHETEURS = 10
const tousLesAcheteurs = ref(false)
const acheteursVisibles = computed(() => {
  const liste = filiere.value?.importateurs ?? []
  return tousLesAcheteurs.value ? liste : liste.slice(0, NB_ACHETEURS)
})
const totalAchats = computed(() => filiere.value?.importateurs.reduce((s, i) => s + i.valeur_musd, 0) ?? 0)

const inscriptionOuverte = ref(false)
const confirmation = ref(false)
const sInscrire = () => {
  if (!userStore.isAuthenticated) return redirigerVersConnexion()
  inscriptionOuverte.value = true
}
</script>

<template>
  <NuxtLayout name="africans">
    <template #fil-ariane>
      <AfricansFilAriane
        :segments="[
          { libelle: 'AfroZMarket', vers: '/marche-africain' },
          { libelle: 'Filières', vers: '/marche-africain/filieres' },
          { libelle: filiere?.nom ?? '…' },
        ]"
      >
        <template #action>
          <AfricansBouton icone="fa-solid fa-plus" @click="sInscrire">Inscrire mon organisation</AfricansBouton>
        </template>
      </AfricansFilAriane>
    </template>

    <div v-if="status === 'pending'" class="flex flex-col gap-4">
      <div class="h-56 animate-pulse rounded-lg bg-af-bordure" />
      <div class="h-10 w-64 animate-pulse rounded bg-af-bordure" />
    </div>

    <div v-else-if="error || !filiere" class="rounded-lg border border-af-bordure bg-af-surface p-10 text-center">
      <p class="text-[16px]/[1.4] font-semibold text-af-encre">Cette filière n’est pas dans AfroZMarket.</p>
      <AfricansBouton class="mt-6" variante="secondaire" icone="fa-solid fa-arrow-left" vers="/marche-africain/filieres">
        Toutes les filières
      </AfricansBouton>
    </div>

    <div v-else class="flex flex-col gap-10">
      <header class="flex flex-col gap-4">
        <figure v-if="photo" class="flex flex-col gap-2">
          <img
            :src="photo.url"
            :alt="photo.sujet_fr"
            class="aspect-[21/9] w-full rounded-lg object-cover shadow-sm"
          />
          <figcaption class="text-[12px]/[1.4] text-af-atone">
            {{ photo.sujet_fr }} · Photo : {{ photo.auteur }} ·
            <a :href="photo.url_source" target="_blank" rel="noopener" class="underline hover:text-af-chocolat">{{ photo.licence }}, Wikimedia Commons</a>
          </figcaption>
        </figure>
        <div class="flex flex-wrap items-center gap-4">
          <span
            v-if="!photo"
            class="grid size-14 shrink-0 place-items-center rounded-full bg-af-surface text-[24px] text-af-chocolat"
            aria-hidden="true"
          >
            <font-awesome-icon :icon="ICONES_FAMILLE[filiere.famille] ?? 'fa-solid fa-box'" />
          </span>
          <div class="min-w-0">
            <h1 class="text-[28px]/[1.2] text-af-encre">{{ filiere.nom }}</h1>
            <p class="text-[14px]/[1.4] text-af-atone">
              {{ FAMILLES_FILIERE[filiere.famille] }} ·
              produite dans {{ filiere.producteurs.length }} pays ·
              achetée par {{ filiere.importateurs.length }} pays en Afrique
            </p>
          </div>
          <div class="ms-auto flex flex-wrap gap-2">
            <AfricansBouton
              variante="secondaire"
              icone="fa-solid fa-route"
              :vers="`/marche-africain/guichet?filiere=${filiere.slug}`"
            >
              Vendre ou acheter
            </AfricansBouton>
            <CommonBoutonPartager :texte="`${filiere.nom} en Afrique, sur AfroZMarket`" />
          </div>
        </div>
        <p v-if="filiere.description" class="max-w-prose text-[16px]/[1.5] text-af-corps">{{ filiere.description }}</p>
      </header>

      <!-- Carte -->
      <section aria-labelledby="titre-carte-filiere" class="flex flex-col gap-3">
        <h2 id="titre-carte-filiere" class="text-[20px]/[1.3] text-af-encre">Sur le continent</h2>
        <figure class="rounded-lg border border-af-bordure bg-af-surface p-4">
          <CommonCarteAfriqueValeurs
            :comptes="{}"
            :selected-iso="null"
            :couleur="couleur"
            :libelle-bulle="libelleBulle"
            :est-cliquable="() => true"
            bulle-vide=""
            @select="ouvrirPays"
          />
          <figcaption class="mt-3 flex flex-wrap gap-x-5 gap-y-1 border-t border-af-bordure pt-3 text-[13px]/[1.4] text-af-corps">
            <span class="inline-flex items-center gap-2"><span class="size-3 rounded-sm bg-af-chocolat" aria-hidden="true" />La produit</span>
            <span class="inline-flex items-center gap-2"><span class="size-3 rounded-sm bg-af-vert" aria-hidden="true" />L’achète en Afrique (1 M$ par an ou plus)</span>
            <span class="inline-flex items-center gap-2"><span class="size-3 rounded-sm bg-af-encre" aria-hidden="true" />Les deux</span>
            <span class="text-af-atone">Touchez un pays pour ouvrir sa page.</span>
          </figcaption>
        </figure>
      </section>

      <!-- Producteurs -->
      <section aria-labelledby="titre-producteurs" class="flex flex-col gap-3">
        <h2 id="titre-producteurs" class="text-[20px]/[1.3] text-af-encre">Qui la produit</h2>
        <ul v-if="filiere.producteurs.length" class="grid grid-cols-1 gap-2 sm:grid-cols-2 lg:grid-cols-3">
          <li v-for="p in filiere.producteurs" :key="p.id">
            <NuxtLink
              :to="`/marche-africain/zlecaf/${p.code_iso2.toLowerCase()}`"
              class="flex h-full items-start gap-3 rounded border border-af-bordure bg-af-surface p-3 transition hover:border-af-chocolat"
            >
              <img :src="`https://flagcdn.com/w40/${p.code_iso2.toLowerCase()}.png`" alt="" class="mt-0.5 h-4 w-6 rounded-sm object-cover" loading="lazy" />
              <span class="min-w-0">
                <span class="block text-[15px]/[1.3] font-semibold text-af-encre">{{ p.nom }}</span>
                <span class="block text-[12px]/[1.4] text-af-atone">{{ p.rang }}<sup>{{ p.rang === 1 ? 're' : 'e' }}</sup> filière du pays</span>
                <span v-if="p.precision" class="mt-1 block text-[13px]/[1.4] text-af-corps">{{ p.precision }}</span>
              </span>
            </NuxtLink>
          </li>
        </ul>
        <p v-else class="text-[14px]/[1.5] text-af-corps">
          Aucun pays d’Afrique n’en fait une de ses principales exportations : c’est surtout un produit que le continent achète.
        </p>
        <p class="text-[12px]/[1.4] text-af-atone">Principales exportations d’après l’Observatoire de la complexité économique et la CNUCED.</p>
      </section>

      <!-- Acheteurs -->
      <section aria-labelledby="titre-acheteurs" class="flex flex-col gap-3">
        <h2 id="titre-acheteurs" class="text-[20px]/[1.3] text-af-encre">Qui l’achète en Afrique</h2>
        <p v-if="filiere.importateurs.length" class="text-[14px]/[1.5] text-af-corps">
          Les pays d’Afrique s’en achètent entre eux pour {{ formaterMusd(totalAchats) }} par an.
          À chaque ligne, les fournisseurs qui tiennent déjà le marché.
        </p>
        <ol v-if="filiere.importateurs.length" class="flex flex-col divide-y divide-af-bordure rounded-lg border border-af-bordure bg-af-surface">
          <li v-for="(i, n) in acheteursVisibles" :key="i.pays.id" class="flex flex-col gap-1 p-3 sm:flex-row sm:items-center sm:gap-4">
            <span class="flex min-w-0 items-center gap-2 sm:w-56 sm:shrink-0">
              <span class="w-6 text-[13px]/[1] tabular-nums text-af-atone">{{ n + 1 }}</span>
              <img :src="`https://flagcdn.com/w40/${i.pays.code_iso2.toLowerCase()}.png`" alt="" class="h-4 w-6 rounded-sm object-cover" loading="lazy" />
              <NuxtLink
                :to="`/marche-africain/zlecaf/${i.pays.code_iso2.toLowerCase()}?onglet=achats`"
                class="truncate text-[15px]/[1.3] font-semibold text-af-encre hover:text-af-chocolat hover:underline"
              >{{ i.pays.nom }}</NuxtLink>
            </span>
            <span class="text-[14px]/[1.3] font-semibold tabular-nums text-af-chocolat sm:w-28 sm:shrink-0">{{ formaterMusd(i.valeur_musd) }} par an</span>
            <span v-if="i.fournisseurs.length" class="text-[13px]/[1.4] text-af-corps">
              <span class="text-af-atone">surtout de</span>
              {{ i.fournisseurs.map(f => `${f.nom} (${f.part} %)`).join(', ') }}
            </span>
          </li>
        </ol>
        <p v-else class="text-[14px]/[1.5] text-af-corps">Aucun pays d’Afrique n’en achète à un autre en quantité relevée.</p>
        <button
          v-if="filiere.importateurs.length > NB_ACHETEURS"
          type="button"
          class="self-start text-[14px]/[1.4] font-semibold text-af-chocolat hover:underline"
          @click="tousLesAcheteurs = !tousLesAcheteurs"
        >
          {{ tousLesAcheteurs ? 'Ne montrer que les premiers' : `Voir les ${filiere.importateurs.length - NB_ACHETEURS} autres pays` }}
        </button>
        <p class="text-[12px]/[1.4] text-af-atone">{{ SOURCE_IMPORTATIONS }}</p>
      </section>

      <!-- Acteurs -->
      <section aria-labelledby="titre-acteurs-filiere" class="flex flex-col gap-3">
        <h2 id="titre-acteurs-filiere" class="text-[20px]/[1.3] text-af-encre">Qui la travaille</h2>
        <div v-if="filiere.acteurs.length" class="grid grid-cols-1 gap-3 md:grid-cols-2">
          <MarcheZlecafCarteActeur v-for="a in filiere.acteurs" :key="a.id" :acteur="a" />
        </div>
        <div v-else class="flex flex-col items-start gap-3 rounded-lg border border-af-bordure bg-af-surface p-5">
          <p class="text-[14px]/[1.5] text-af-corps">
            Aucun organisme de filière, exportateur, transporteur ou transitaire n’a encore déclaré cette filière.
            Vous en êtes un ? Inscrivez votre organisation : l’équipe la vérifie avant de la publier.
          </p>
          <AfricansBouton variante="secondaire" icone="fa-solid fa-plus" @click="sInscrire">Inscrire mon organisation</AfricansBouton>
        </div>
      </section>

      <!-- Annonces -->
      <section aria-labelledby="titre-annonces-filiere" class="flex flex-col gap-3">
        <h2 id="titre-annonces-filiere" class="text-[20px]/[1.3] text-af-encre">Annonces</h2>
        <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
          <NuxtLink
            :to="{ path: '/marche-africain/annonces', query: { filiere: filiere.slug, sens: 'offre' } }"
            class="flex items-center justify-between gap-3 rounded border border-af-bordure bg-af-surface p-4 transition hover:border-af-chocolat"
          >
            <span>
              <span class="block text-[15px]/[1.3] font-semibold text-af-encre">On en vend</span>
              <span class="block text-[13px]/[1.4] text-af-atone">Offres des membres</span>
            </span>
            <span class="text-[24px]/[1] tabular-nums text-af-chocolat">{{ filiere.nb_offres }}</span>
          </NuxtLink>
          <NuxtLink
            :to="{ path: '/marche-africain/annonces', query: { filiere: filiere.slug, sens: 'demande' } }"
            class="flex items-center justify-between gap-3 rounded border border-af-bordure bg-af-surface p-4 transition hover:border-af-chocolat"
          >
            <span>
              <span class="block text-[15px]/[1.3] font-semibold text-af-encre">On en cherche</span>
              <span class="block text-[13px]/[1.4] text-af-atone">Demandes d’achat</span>
            </span>
            <span class="text-[24px]/[1] tabular-nums text-af-chocolat">{{ filiere.nb_demandes }}</span>
          </NuxtLink>
        </div>
      </section>
    </div>

    <template #rail>
      <AfricansPanneau titre="AfroZMarket" icone="fa-solid fa-earth-africa">
        <div class="flex flex-col gap-3">
          <AfricansBouton variante="secondaire" icone="fa-solid fa-layer-group" vers="/marche-africain/filieres">
            Toutes les filières
          </AfricansBouton>
          <AfricansBouton
            variante="secondaire"
            icone="fa-solid fa-map-location-dot"
            :vers="filiere ? `/marche-africain?filiere=${filiere.slug}` : '/marche-africain'"
          >
            La carte des filières
          </AfricansBouton>
        </div>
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
        @enregistre="inscriptionOuverte = false; confirmation = true"
        @annuler="inscriptionOuverte = false"
      />
    </AfricansModale>
    <AfricansModale v-model="confirmation" titre="Fiche envoyée" icone="fa-solid fa-circle-check">
      <div class="flex flex-col gap-4">
        <p class="text-[14px]/[1.5] text-af-corps">
          L’équipe vérifie les informations avant de publier la fiche. Vous suivez son état dans « Mes fiches ».
        </p>
        <div class="flex justify-end gap-3">
          <AfricansBouton variante="secondaire" @click="confirmation = false">Fermer</AfricansBouton>
          <AfricansBouton vers="/marche-africain/zlecaf/mes-fiches">Mes fiches</AfricansBouton>
        </div>
      </div>
    </AfricansModale>
  </NuxtLayout>
</template>
