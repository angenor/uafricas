<script setup lang="ts">
/**
 * AfroZMarket : les fiches d'annuaire inscrites par le membre, avec leur état
 * (en vérification, publiée, refusée avec motif, suspendue). Modifier une fiche
 * la renvoie en vérification ; la retirer la sort de l'annuaire.
 */
import { useZlecaf, messageErreurZlecaf, LIBELLES_REVENDICATION, type ActeurAPI, type PaysReferentAPI, type RevendicationAPI } from '~/composables/useZlecaf'

definePageMeta({ middleware: 'auth', layout: false })
useHead({ title: 'Mes fiches AfroZMarket | AfricanS' })

const { mesActeurs, retirer, mesRevendications, mesPaysReferent } = useZlecaf()
const { formaterDate } = useFormatLocale()
const demandes = ref<RevendicationAPI[]>([])
const paysReferent = ref<PaysReferentAPI[]>([])

const fiches = ref<ActeurAPI[]>([])
const chargement = ref(true)
const erreur = ref<string | null>(null)

const enEdition = ref<ActeurAPI | null>(null)
const nouvelle = ref(false)
const aRetirer = ref<ActeurAPI | null>(null)
const retrait = ref(false)

const charger = async () => {
  chargement.value = true
  try {
    const [f, d, p] = await Promise.all([mesActeurs(), mesRevendications(), mesPaysReferent()])
    fiches.value = f ?? []
    demandes.value = d ?? []
    paysReferent.value = p ?? []
  }
  catch (e) {
    erreur.value = messageErreurZlecaf(e)
  }
  finally {
    chargement.value = false
  }
}
onMounted(charger)

const formulaireOuvert = computed({
  get: () => nouvelle.value || enEdition.value !== null,
  set: (v) => {
    if (!v) {
      nouvelle.value = false
      enEdition.value = null
    }
  },
})

const onEnregistre = () => {
  formulaireOuvert.value = false
  charger()
}

const confirmerRetrait = async () => {
  if (!aRetirer.value) return
  retrait.value = true
  try {
    await retirer(aRetirer.value.id)
    aRetirer.value = null
    await charger()
  }
  catch (e) {
    erreur.value = messageErreurZlecaf(e)
  }
  finally {
    retrait.value = false
  }
}
</script>

<template>
  <NuxtLayout name="africans">
    <template #fil-ariane>
      <AfricansFilAriane
        :segments="[
          { libelle: 'AfroZMarket', vers: '/marche-africain' },
          { libelle: 'Filières et annuaire', vers: '/marche-africain' },
          { libelle: 'Mes fiches' },
        ]"
      >
        <template #action>
          <AfricansBouton icone="fa-solid fa-plus" @click="nouvelle = true">Inscrire une organisation</AfricansBouton>
        </template>
      </AfricansFilAriane>
    </template>

    <div class="flex flex-col gap-6">
      <p v-if="erreur" role="alert" class="text-[14px]/[1.4] text-af-faux">{{ erreur }}</p>

      <NuxtLink
        v-if="paysReferent.length"
        to="/marche-africain/referent"
        class="flex flex-wrap items-center justify-between gap-3 rounded-lg border border-af-chocolat bg-af-surface p-4 hover:bg-af-chocolat/5"
      >
        <span class="flex items-center gap-3">
          <font-awesome-icon icon="fa-solid fa-user-check" class="text-af-chocolat" />
          <span class="text-[15px]/[1.4] text-af-encre">
            Vous êtes référent pour {{ paysReferent.map(p => p.nom).join(', ') }}
          </span>
        </span>
        <span class="text-[14px]/[1.4] font-semibold text-af-chocolat">
          Espace référent<template v-if="paysReferent.some(p => p.nb_en_attente || p.nb_revendications)">
            · {{ paysReferent.reduce((n, p) => n + p.nb_en_attente + p.nb_revendications, 0) }} à traiter</template>
        </span>
      </NuxtLink>

      <section v-if="demandes.length" aria-labelledby="titre-demandes" class="flex flex-col gap-3">
        <h2 id="titre-demandes" class="text-[18px]/[1.3] text-af-encre">Mes demandes de reprise</h2>
        <ul class="flex flex-col divide-y divide-af-bordure rounded-lg border border-af-bordure bg-af-surface">
          <li v-for="d in demandes" :key="d.id" class="flex flex-col gap-1 p-4">
            <div class="flex flex-wrap items-baseline justify-between gap-2">
              <span class="text-[15px]/[1.4] font-semibold text-af-encre">{{ d.acteur_nom }}</span>
              <span
                class="text-[13px]/[1.4] font-semibold"
                :class="d.etat === 'acceptee' ? 'text-af-vert' : d.etat === 'refusee' ? 'text-af-faux' : 'text-af-atone'"
              >
                {{ LIBELLES_REVENDICATION[d.etat] }}
              </span>
            </div>
            <p class="text-[13px]/[1.4] text-af-atone">
              Demandée le {{ formaterDate(d.created_at) }}<template v-if="d.pays_nom"> · {{ d.pays_nom }}</template>
            </p>
            <p v-if="d.etat === 'refusee' && d.motif_refus" class="text-[14px]/[1.5] text-af-corps">
              <span class="font-semibold text-af-faux">Motif :</span> {{ d.motif_refus }}
            </p>
            <p v-else-if="d.etat === 'acceptee'" class="text-[14px]/[1.5] text-af-corps">
              La fiche vous est confiée : elle figure ci-dessous, vous pouvez la compléter.
            </p>
          </li>
        </ul>
      </section>

      <div v-if="chargement" class="grid gap-5 sm:grid-cols-2">
        <div v-for="n in 2" :key="n" class="h-56 animate-pulse rounded-lg bg-af-bordure" />
      </div>

      <div v-else-if="fiches.length" class="grid gap-5 sm:grid-cols-2">
        <MarcheZlecafCarteActeur v-for="f in fiches" :key="f.id" :acteur="f" avec-etat>
          <template #actions>
            <div class="flex flex-wrap gap-2">
              <AfricansBouton
                v-if="f.etat !== 'suspendu'"
                variante="secondaire"
                icone="fa-solid fa-pen"
                @click="enEdition = f"
              >
                Modifier
              </AfricansBouton>
              <button
                type="button"
                class="flex items-center gap-1.5 px-2 text-[14px]/[1.4] text-af-faux hover:underline"
                @click="aRetirer = f"
              >
                <font-awesome-icon icon="fa-solid fa-trash" class="size-3.5" />Retirer
              </button>
            </div>
          </template>
        </MarcheZlecafCarteActeur>
      </div>

      <div v-else class="rounded-lg border border-af-bordure bg-af-surface p-10 text-center">
        <p class="text-[16px]/[1.4] font-semibold text-af-encre">Vous n’avez inscrit aucune organisation</p>
        <p class="mx-auto mt-2 max-w-prose text-[14px]/[1.5] text-af-corps">
          Une chambre de commerce, une coopérative, un transitaire : inscrivez-la pour qu’on la trouve
          dans l’annuaire de la ZLECAf.
        </p>
        <AfricansBouton class="mt-6" icone="fa-solid fa-plus" @click="nouvelle = true">Inscrire une organisation</AfricansBouton>
      </div>
    </div>

    <AfricansModale
      v-model="formulaireOuvert"
      :titre="enEdition ? 'Modifier la fiche' : 'Inscrire une organisation'"
      sous-titre="Annuaire AfroZMarket de la ZLECAf"
      :icone="enEdition ? 'fa-solid fa-pen' : 'fa-solid fa-plus'"
      taille="large"
    >
      <MarcheZlecafFormulaireActeur
        v-if="formulaireOuvert"
        :key="enEdition?.id ?? 'nouvelle'"
        :acteur="enEdition"
        @enregistre="onEnregistre"
        @annuler="formulaireOuvert = false"
      />
    </AfricansModale>

    <AfricansModale
      :model-value="aRetirer !== null"
      titre="Retirer la fiche ?"
      icone="fa-solid fa-trash"
      ton="chocolat"
      @update:model-value="aRetirer = null"
    >
      <div class="flex flex-col gap-4">
        <p class="text-[14px]/[1.5] text-af-corps">
          « {{ aRetirer?.nom }} » ne figurera plus dans l’annuaire.
        </p>
        <div class="flex justify-end gap-3">
          <AfricansBouton variante="secondaire" @click="aRetirer = null">Garder</AfricansBouton>
          <AfricansBouton :desactive="retrait" :tourne="retrait" icone="fa-solid fa-trash" @click="confirmerRetrait">
            Retirer
          </AfricansBouton>
        </div>
      </div>
    </AfricansModale>
  </NuxtLayout>
</template>
