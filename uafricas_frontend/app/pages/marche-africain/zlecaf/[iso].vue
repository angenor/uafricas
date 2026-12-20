<script setup lang="ts">
/**
 * AfroZmarket, page d'un pays : le guichet du pays (étape 2 de la refonte,
 * `documentations/afrozmarket-refonte-2026-12-13.html`), en trois onglets :
 *   - « Ce qu'il vend » : ses filières (5 à 10, par ordre d'importance) ;
 *   - « Qui contacter » : ses acteurs, rangés par type, puis ceux qui couvrent
 *     toute l'Afrique ; un type absent est dit, avec l'appel à s'inscrire ;
 *   - « Annonces » : les offres et demandes qui ciblent le pays.
  * « Ses achats » : ce que le pays achète au reste de l'Afrique (migration 64).
 * L'onglet se garde dans l'URL (`?onglet=contacts`), pour qu'on le partage.
 */
import { useZlecaf, TYPES_ACTEUR, FAMILLES_FILIERE, OUTILS_ZLECAF, SOURCE_IMPORTATIONS, formaterMusd, type PaysZlecafAPI } from '~/composables/useZlecaf'
import { useMarcheAfricain, type AnnonceAPI } from '~/composables/useMarcheAfricain'

definePageMeta({ layout: false })

const route = useRoute()
const iso = computed(() => String(route.params.iso).toLowerCase())
const { obtenirPays } = useZlecaf()
const userStore = useUserStore()
const { redirigerVersConnexion } = useAuth()

const { data, status, error } = await useAsyncData(
  () => `zlecaf-pays-${iso.value}`,
  () => obtenirPays(iso.value),
  { watch: [iso] },
)
const fiche = computed<PaysZlecafAPI | null>(() => data.value ?? null)

useHead(() => ({
  title: fiche.value
    ? `${fiche.value.pays.nom} : filières et acteurs du commerce | AfroZmarket`
    : 'AfroZmarket | AfricanS',
}))
useApercuSocial(() => fiche.value && {
  titre: `${fiche.value.pays.nom} : filières et acteurs du commerce`,
  description: `Filières (${fiche.value.filieres.map(f => f.nom).slice(0, 5).join(', ')}) et acteurs du commerce : ${fiche.value.pays.nom}. AfroZmarket, le marché de la ZLECAf.`,
})

/** Groupes d'acteurs nationaux dans l'ordre des types, groupes vides retirés. */
const groupes = computed(() =>
  TYPES_ACTEUR
    .map(t => ({ ...t, acteurs: fiche.value?.acteurs.filter(a => a.type_acteur === t.valeur) ?? [] }))
    .filter(g => g.acteurs.length),
)
/** Les types d'acteurs nationaux encore absents : on le dit plutôt que de taire le vide. */
const typesManquants = computed(() =>
  TYPES_ACTEUR.filter(t => !fiche.value?.acteurs.some(a => a.type_acteur === t.valeur)),
)

// ─── Onglets ────────────────────────────────────────────────────────────────
type Onglet = 'filieres' | 'achats' | 'contacts' | 'annonces'
const ONGLETS: Onglet[] = ['filieres', 'achats', 'contacts', 'annonces']
const lireOnglet = (): Onglet => {
  const v = route.query.onglet
  return typeof v === 'string' && (ONGLETS as string[]).includes(v) ? v as Onglet : 'filieres'
}
const onglet = ref<Onglet>(lireOnglet())
watch(() => route.query.onglet, () => { onglet.value = lireOnglet() })
watch(onglet, (v) => {
  if (v !== lireOnglet()) navigateTo({ query: { ...route.query, onglet: v === 'filieres' ? undefined : v } }, { replace: true })
  if (v === 'annonces') chargerAnnonces()
})
const onglets = computed(() => [
  { valeur: 'filieres', libelle: 'Ses ventes' },
  { valeur: 'achats', libelle: 'Ses achats' },
  { valeur: 'contacts', libelle: `Contacts (${(fiche.value?.acteurs.length ?? 0)})` },
  { valeur: 'annonces', libelle: `Annonces (${fiche.value?.nb_annonces ?? 0})` },
])

// ─── Achats : les 8 premiers, le reste sur demande ───────────────────────────
const NB_ACHATS_VISIBLES = 8
const tousLesAchats = ref(false)
const achatsVisibles = computed(() => {
  const liste = fiche.value?.importations ?? []
  return tousLesAchats.value ? liste : liste.slice(0, NB_ACHATS_VISIBLES)
})
/** Part de chaque achat dans le premier : une barre lisible sans axe. */
const largeurAchat = (musd: number) => {
  const max = fiche.value?.importations[0]?.valeur_musd ?? 0
  return max > 0 ? `${Math.max(2, Math.round((100 * musd) / max))}%` : '0%'
}

// ─── Annonces du pays (chargées à l'ouverture de l'onglet) ──────────────────
const { listerAnnonces } = useMarcheAfricain()
const annonces = ref<AnnonceAPI[]>([])
const annoncesChargees = ref(false)
const chargementAnnonces = ref(false)
const chargerAnnonces = async () => {
  if (annoncesChargees.value) return
  chargementAnnonces.value = true
  try {
    annonces.value = (await listerAnnonces({ pays: iso.value, par_page: 6 }))?.annonces ?? []
    annoncesChargees.value = true
  }
  finally {
    chargementAnnonces.value = false
  }
}
watch(iso, () => { annoncesChargees.value = false; if (onglet.value === 'annonces') chargerAnnonces() })
onMounted(() => { if (onglet.value === 'annonces') chargerAnnonces() })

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
          { libelle: 'AfroZmarket', vers: '/marche-africain' },
          { libelle: fiche?.pays.nom ?? '…' },
        ]"
      >
        <template #action>
          <AfricansBouton icone="fa-solid fa-plus" @click="sInscrire">Inscrire mon organisation</AfricansBouton>
        </template>
      </AfricansFilAriane>
    </template>

    <div v-if="status === 'pending'" class="flex flex-col gap-4">
      <div class="h-10 w-64 animate-pulse rounded bg-af-bordure" />
      <div class="h-40 animate-pulse rounded-lg bg-af-bordure" />
    </div>

    <div v-else-if="error || !fiche" class="rounded-lg border border-af-bordure bg-af-surface p-10 text-center">
      <p class="text-[16px]/[1.4] font-semibold text-af-encre">Ce pays n’est pas dans AfroZmarket.</p>
      <AfricansBouton class="mt-6" variante="secondaire" icone="fa-solid fa-arrow-left" vers="/marche-africain">
        Revenir à la carte
      </AfricansBouton>
    </div>

    <div v-else class="flex flex-col gap-10">
      <header class="flex flex-wrap items-center gap-4">
        <img
          :src="`https://flagcdn.com/${fiche.pays.code_iso2.toLowerCase()}.svg`"
          alt=""
          class="h-10 w-14 rounded-sm border border-af-bordure object-cover"
        />
        <div>
          <h1 class="text-[28px]/[1.2] text-af-encre">{{ fiche.pays.nom }}</h1>
          <p class="text-[14px]/[1.4] text-af-atone">
            {{ fiche.filieres.length }} filière{{ fiche.filieres.length > 1 ? 's' : '' }} ·
            {{ fiche.acteurs.length }} acteur{{ fiche.acteurs.length > 1 ? 's' : '' }}
          </p>
        </div>
        <!-- Lancement pays par pays (migration 67) : qui tient l'annuaire ici. -->
        <p
          class="w-full rounded border px-3 py-2 text-[14px]/[1.5] sm:w-auto"
          :class="fiche.lancement === 'ouvert' ? 'border-af-vert text-af-corps' : 'border-af-bordure text-af-corps'"
        >
          <template v-if="fiche.lancement === 'ouvert'">
            <span class="font-semibold text-af-vert">
              <font-awesome-icon icon="fa-solid fa-circle-check" class="me-1" />Annuaire ouvert</span>
            <template v-if="fiche.referents.length">
              · référent{{ fiche.referents.length > 1 ? 's' : '' }} :
              <template v-for="(r, n) in fiche.referents" :key="r.utilisateur_id">
                <NuxtLink :to="`/profil/${r.utilisateur_id}`" class="text-af-chocolat hover:underline">{{ r.nom }}</NuxtLink><template v-if="n < fiche.referents.length - 1">, </template>
              </template>
            </template>
          </template>
          <template v-else>
            <span class="font-semibold text-af-encre">Bientôt</span> : les fiches de ce pays sont vérifiées par l’équipe, en attendant un référent sur place.
          </template>
        </p>
        <!-- Enveloppé : le composant rend un fragment, une classe posée dessus se perd. -->
        <div class="ms-auto">
          <CommonBoutonPartager :texte="`${fiche.pays.nom} : filières et acteurs du commerce, sur AfroZmarket`" />
        </div>
      </header>

      <!-- Commercer avec ce pays : les outils officiels de la ZLECAf -->
      <div class="flex flex-wrap items-center gap-x-6 gap-y-2 rounded border border-af-bordure bg-af-surface px-4 py-3 text-[14px]/[1.4]">
        <span class="font-semibold text-af-encre">Commercer avec ce pays</span>
        <a :href="OUTILS_ZLECAF.etariff" target="_blank" rel="noopener" class="inline-flex items-center gap-1.5 text-af-chocolat hover:underline">
          Droits de douane ZLECAf (e-Tariff Book)
          <font-awesome-icon icon="fa-solid fa-arrow-up-right-from-square" class="size-3" />
        </a>
        <a :href="OUTILS_ZLECAF.regles_origine" target="_blank" rel="noopener" class="inline-flex items-center gap-1.5 text-af-chocolat hover:underline">
          Règles d’origine (manuel, en anglais)
          <font-awesome-icon icon="fa-solid fa-arrow-up-right-from-square" class="size-3" />
        </a>
      </div>

      <div class="flex flex-col gap-6">
        <AfricansOnglets v-model="onglet" :onglets="onglets" />

        <section v-if="onglet === 'filieres'" role="tabpanel" aria-label="Ses ventes" class="flex flex-col gap-4">
          <ol v-if="fiche.filieres.length" class="grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
            <li
              v-for="f in fiche.filieres"
              :key="f.id"
              class="flex items-start gap-3 rounded border border-af-bordure bg-af-surface p-4"
            >
              <span class="grid size-7 shrink-0 place-items-center rounded-full bg-af-fond text-[13px]/[1] font-semibold tabular-nums text-af-chocolat">
                {{ f.rang }}
              </span>
              <div class="min-w-0">
                <NuxtLink
                  :to="`/marche-africain/filieres/${f.slug}`"
                  class="text-[16px]/[1.3] font-semibold text-af-encre hover:text-af-chocolat hover:underline"
                >{{ f.nom }}</NuxtLink>
                <p class="text-[12px]/[1.4] text-af-atone">{{ FAMILLES_FILIERE[f.famille] }}</p>
                <p v-if="f.precision" class="mt-1 text-[14px]/[1.4] text-af-corps">{{ f.precision }}</p>
              </div>
            </li>
          </ol>
          <p v-else class="text-[14px]/[1.5] text-af-corps">Les filières de ce pays n’ont pas encore été renseignées.</p>
          <p class="text-[12px]/[1.4] text-af-atone">
            Principales exportations d’après l’Observatoire de la complexité économique et la CNUCED.
          </p>
        </section>

        <section v-else-if="onglet === 'achats'" role="tabpanel" aria-label="Ses achats" class="flex flex-col gap-4">
          <p class="text-[14px]/[1.5] text-af-corps">
            Ce que ce pays achète aux autres pays d’Afrique, et à qui. Un vendeur y voit où
            il a déjà des concurrents africains, et où il peut prendre leur place.
          </p>
          <ol v-if="fiche.importations.length" class="flex flex-col gap-2">
            <li
              v-for="a in achatsVisibles"
              :key="a.filiere.id"
              class="flex flex-col gap-2 rounded border border-af-bordure bg-af-surface p-4"
            >
              <div class="flex flex-wrap items-baseline gap-x-3 gap-y-1">
                <span class="text-[13px]/[1] font-semibold tabular-nums text-af-atone">{{ a.rang }}</span>
                <NuxtLink
                  :to="`/marche-africain/filieres/${a.filiere.slug}`"
                  class="text-[16px]/[1.3] font-semibold text-af-encre hover:text-af-chocolat hover:underline"
                >{{ a.filiere.nom }}</NuxtLink>
                <span class="ms-auto text-[14px]/[1.3] font-semibold tabular-nums text-af-chocolat">
                  {{ formaterMusd(a.valeur_musd) }} par an
                </span>
              </div>
              <div class="h-1.5 rounded-full bg-af-fond" aria-hidden="true">
                <div class="h-full rounded-full bg-af-chocolat" :style="{ width: largeurAchat(a.valeur_musd) }" />
              </div>
              <p v-if="a.fournisseurs.length" class="flex flex-wrap items-center gap-x-3 gap-y-1 text-[13px]/[1.4] text-af-corps">
                <span class="text-af-atone">Surtout de</span>
                <NuxtLink
                  v-for="f in a.fournisseurs"
                  :key="f.code_iso2"
                  :to="`/marche-africain/zlecaf/${f.code_iso2.toLowerCase()}`"
                  class="flex items-center gap-1.5 hover:text-af-chocolat hover:underline"
                >
                  <img :src="`https://flagcdn.com/w20/${f.code_iso2.toLowerCase()}.png`" alt="" class="h-3 w-[18px] rounded-sm object-cover" loading="lazy" />
                  {{ f.nom }} <span class="tabular-nums text-af-atone">{{ f.part }} %</span>
                </NuxtLink>
              </p>
            </li>
          </ol>
          <p v-else class="text-[14px]/[1.5] text-af-corps">Aucun achat africain relevé pour ce pays.</p>
          <button
            v-if="fiche.importations.length > NB_ACHATS_VISIBLES"
            type="button"
            class="self-start text-[14px]/[1.4] font-semibold text-af-chocolat hover:underline"
            @click="tousLesAchats = !tousLesAchats"
          >
            {{ tousLesAchats ? 'Ne montrer que les premiers' : `Voir les ${fiche.importations.length - NB_ACHATS_VISIBLES} autres achats` }}
          </button>
          <p class="text-[12px]/[1.4] text-af-atone">{{ SOURCE_IMPORTATIONS }}</p>
        </section>

        <section v-else-if="onglet === 'contacts'" role="tabpanel" aria-label="Qui contacter" class="flex flex-col gap-6">
          <div v-for="g in groupes" :key="g.valeur" class="flex flex-col gap-3">
            <h3 class="flex items-center gap-2 text-[16px]/[1.3] text-af-encre">
              <font-awesome-icon :icon="g.icone" class="size-4 text-af-chocolat" />
              {{ g.pluriel }}
              <span class="text-[14px]/[1] font-normal tabular-nums text-af-atone">{{ g.acteurs.length }}</span>
            </h3>
            <div class="grid gap-5 sm:grid-cols-2">
              <MarcheZlecafCarteActeur v-for="a in g.acteurs" :key="a.id" :acteur="a" sans-pays />
            </div>
          </div>

          <!-- Ce qui manque encore, type par type : l'annuaire ne s'ouvre jamais muet. -->
          <div v-if="typesManquants.length" class="rounded-lg border border-af-bordure bg-af-surface p-5">
            <p class="text-[16px]/[1.4] font-semibold text-af-encre">
              {{ groupes.length ? 'Encore personne pour :' : 'Aucun acteur pour l’instant' }}
            </p>
            <ul class="mt-3 flex flex-wrap gap-2">
              <li
                v-for="m in typesManquants"
                :key="m.valeur"
                class="inline-flex items-center gap-1.5 rounded-full bg-af-fond px-3 py-1 text-[12px]/[1.4] text-af-corps"
              >
                <font-awesome-icon :icon="m.icone" class="size-3 text-af-atone" />
                {{ m.pluriel }}
              </li>
            </ul>
            <p class="mt-3 max-w-prose text-[14px]/[1.5] text-af-corps">
              Vous en êtes un dans ce pays, ou vous le desservez ? Inscrivez votre organisation : l’équipe la vérifie avant de la publier.
            </p>
            <AfricansBouton class="mt-4" icone="fa-solid fa-plus" @click="sInscrire">Inscrire mon organisation</AfricansBouton>
          </div>

          <div v-if="fiche.acteurs_continentaux.length" class="flex flex-col gap-3">
            <div>
              <h3 class="text-[16px]/[1.3] text-af-encre">Ils couvrent toute l’Afrique</h3>
              <p class="mt-1 text-[14px]/[1.5] text-af-corps">Transporteurs, transitaires et vendeurs actifs d’un pays à l’autre.</p>
            </div>
            <div class="grid gap-5 sm:grid-cols-2">
              <MarcheZlecafCarteActeur v-for="a in fiche.acteurs_continentaux" :key="a.id" :acteur="a" />
            </div>
          </div>
        </section>

        <section v-else role="tabpanel" aria-label="Annonces" class="flex flex-col gap-4">
          <div v-if="chargementAnnonces" class="grid gap-5 sm:grid-cols-2">
            <div v-for="n in 2" :key="n" class="h-72 animate-pulse rounded-lg bg-af-bordure" />
          </div>
          <template v-else-if="annonces.length">
            <div class="grid gap-5 sm:grid-cols-2">
              <MarcheAnnonceCard v-for="a in annonces" :key="a.id" :annonce="a" />
            </div>
            <AfricansBouton
              v-if="fiche.nb_annonces > annonces.length"
              class="self-center"
              variante="secondaire"
              icone="fa-solid fa-store"
              :vers="`/marche-africain/annonces?pays=${iso}`"
            >
              Voir les {{ fiche.nb_annonces }} annonces
            </AfricansBouton>
          </template>
          <div v-else class="rounded-lg border border-af-bordure bg-af-surface p-8 text-center">
            <p class="text-[16px]/[1.4] font-semibold text-af-encre">Aucune annonce pour ce pays</p>
            <p class="mx-auto mt-2 max-w-prose text-[14px]/[1.5] text-af-corps">
              Vous vendez vers ce pays, ou vous y cherchez un produit ? Publiez une offre ou une demande d’achat.
            </p>
            <AfricansBouton class="mt-6" icone="fa-solid fa-plus" :vers="`/marche-africain/annonces?pays=${iso}`">
              Aller aux annonces
            </AfricansBouton>
          </div>
        </section>
      </div>
    </div>

    <template #rail>
      <AfricansPanneau titre="AfroZmarket" icone="fa-solid fa-earth-africa">
        <div class="flex flex-col gap-3">
          <AfricansBouton variante="secondaire" icone="fa-solid fa-map-location-dot" vers="/marche-africain">
            La carte des filières
          </AfricansBouton>
          <AfricansBouton variante="secondaire" icone="fa-solid fa-store" :vers="`/marche-africain/annonces?pays=${iso}`">
            Annonces du pays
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
        :pays-iso="iso"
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
