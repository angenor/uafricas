<script setup lang="ts">
/**
 * AfroZMarket, page d'un pays : ses filières (5 à 10, par ordre d'importance)
 * et ses acteurs vérifiés, rangés par type. Les transporteurs, transitaires et
 * vendeurs qui couvrent toute l'Afrique suivent, à part.
 */
import { useZlecaf, TYPES_ACTEUR, FAMILLES_FILIERE, type PaysZlecafAPI } from '~/composables/useZlecaf'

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
    ? `${fiche.value.pays.nom} : filières et acteurs du commerce | AfroZMarket`
    : 'AfroZMarket | AfricanS',
}))
useApercuSocial(() => fiche.value && {
  titre: `${fiche.value.pays.nom} : filières et acteurs du commerce`,
  description: `Filières (${fiche.value.filieres.map(f => f.nom).slice(0, 5).join(', ')}) et acteurs du commerce : ${fiche.value.pays.nom}. AfroZMarket, le marché de la ZLECAf.`,
})

/** Groupes d'acteurs nationaux dans l'ordre des types, groupes vides retirés. */
const groupes = computed(() =>
  TYPES_ACTEUR
    .map(t => ({ ...t, acteurs: fiche.value?.acteurs.filter(a => a.type_acteur === t.valeur) ?? [] }))
    .filter(g => g.acteurs.length),
)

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
          { libelle: 'Filières et annuaire', vers: '/marche-africain/zlecaf' },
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
      <p class="text-[16px]/[1.4] font-semibold text-af-encre">Ce pays n’est pas dans AfroZMarket.</p>
      <AfricansBouton class="mt-6" variante="secondaire" icone="fa-solid fa-arrow-left" vers="/marche-africain/zlecaf">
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
            {{ fiche.acteurs.length }} acteur{{ fiche.acteurs.length > 1 ? 's' : '' }} vérifié{{ fiche.acteurs.length > 1 ? 's' : '' }}
          </p>
        </div>
        <CommonBoutonPartager class="ml-auto" :texte="`${fiche.pays.nom} : filières et acteurs du commerce, sur AfroZMarket`" />
      </header>

      <section aria-labelledby="titre-filieres" class="flex flex-col gap-4">
        <h2 id="titre-filieres" class="text-[22px]/[1.3] text-af-encre">Les filières</h2>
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
                :to="{ path: '/marche-africain/zlecaf', query: { filiere: f.slug } }"
                class="text-[16px]/[1.3] font-semibold text-af-encre hover:text-af-chocolat hover:underline"
                :title="`Où trouve-t-on : ${f.nom} ?`"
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

      <section aria-labelledby="titre-acteurs" class="flex flex-col gap-6">
        <h2 id="titre-acteurs" class="text-[22px]/[1.3] text-af-encre">Les acteurs</h2>

        <template v-if="groupes.length">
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
        </template>

        <div v-else class="rounded-lg border border-af-bordure bg-af-surface p-8 text-center">
          <p class="text-[16px]/[1.4] font-semibold text-af-encre">Aucun acteur vérifié pour l’instant</p>
          <p class="mx-auto mt-2 max-w-prose text-[14px]/[1.5] text-af-corps">
            Ministère du commerce, chambre de commerce, organisme de filière, exportateur, transitaire :
            inscrivez votre organisation pour qu’on vous trouve.
          </p>
          <AfricansBouton class="mt-6" icone="fa-solid fa-plus" @click="sInscrire">Inscrire mon organisation</AfricansBouton>
        </div>
      </section>

      <section v-if="fiche.acteurs_continentaux.length" aria-labelledby="titre-continentaux" class="flex flex-col gap-4">
        <div>
          <h2 id="titre-continentaux" class="text-[22px]/[1.3] text-af-encre">Ils couvrent toute l’Afrique</h2>
          <p class="mt-1 text-[14px]/[1.5] text-af-corps">Transporteurs, transitaires et vendeurs actifs d’un pays à l’autre.</p>
        </div>
        <div class="grid gap-5 sm:grid-cols-2">
          <MarcheZlecafCarteActeur v-for="a in fiche.acteurs_continentaux" :key="a.id" :acteur="a" />
        </div>
      </section>
    </div>

    <template #rail>
      <AfricansPanneau titre="AfroZMarket" icone="fa-solid fa-earth-africa">
        <div class="flex flex-col gap-3">
          <AfricansBouton variante="secondaire" icone="fa-solid fa-map-location-dot" vers="/marche-africain/zlecaf">
            La carte des filières
          </AfricansBouton>
          <AfricansBouton variante="secondaire" icone="fa-solid fa-store" vers="/marche-africain">
            Annonces AfroZMarket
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
