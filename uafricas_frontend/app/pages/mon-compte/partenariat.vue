<script setup lang="ts">
/**
 * Espace partenaire : l'état de la demande de partenariat (en examen, acceptée,
 * refusée avec motif) et, une fois acceptée, les annonces du fil avec leur
 * état et leurs chiffres (affichages, clics).
 */
import {
  usePartenariat, messageErreurPartenariat, LIBELLES_STATUT, LIBELLES_ETAT_PUBLICITE,
  type MonPartenariat, type PubliciteAPI,
} from '~/composables/usePartenariat'

definePageMeta({ middleware: 'auth', layout: false })
useHead({ title: 'Mon espace partenaire | AfricanS' })

const { mesPartenariats, retirerPublicite } = usePartenariat()

const partenariats = ref<MonPartenariat[]>([])
const chargement = ref(true)
const erreur = ref<string | null>(null)
const formulairePour = ref<MonPartenariat | null>(null)
const aRetirer = ref<PubliciteAPI | null>(null)
const retrait = ref(false)
const confirmation = ref<string | null>(null)

const charger = async () => {
  chargement.value = true
  try {
    partenariats.value = (await mesPartenariats()) ?? []
  }
  catch (e) {
    erreur.value = messageErreurPartenariat(e)
  }
  finally {
    chargement.value = false
  }
}
onMounted(charger)

const formulaireOuvert = computed({
  get: () => formulairePour.value !== null,
  set: (v) => { if (!v) formulairePour.value = null },
})
const onEnregistre = () => {
  formulairePour.value = null
  confirmation.value = 'Annonce envoyée : l’équipe la relit avant de la diffuser.'
  charger()
}

const confirmerRetrait = async () => {
  if (!aRetirer.value) return
  retrait.value = true
  try {
    await retirerPublicite(aRetirer.value.id)
    aRetirer.value = null
    await charger()
  }
  catch (e) {
    erreur.value = messageErreurPartenariat(e)
  }
  finally {
    retrait.value = false
  }
}

const date = (iso: string) => new Date(iso).toLocaleDateString('fr-FR', { day: 'numeric', month: 'short', year: 'numeric' })
const tonStatut: Record<string, string> = {
  en_attente: 'border-af-or text-af-encre',
  actif: 'border-af-vert text-af-vert',
  refuse: 'border-af-faux text-af-faux',
  termine: 'border-af-bordure text-af-atone',
  approuvee: 'border-af-vert text-af-vert',
  refusee: 'border-af-faux text-af-faux',
  suspendue: 'border-af-faux text-af-faux',
  retiree: 'border-af-bordure text-af-atone',
}
const taux = (p: PubliciteAPI) => (p.nb_affichages ? `${((p.nb_clics / p.nb_affichages) * 100).toLocaleString('fr-FR', { maximumFractionDigits: 1 })} %` : '–')
const enCours = (p: PubliciteAPI) => {
  const aujourdhui = new Date().toISOString().slice(0, 10)
  return p.etat === 'approuvee' && p.date_debut <= aujourdhui && aujourdhui <= p.date_fin
}
</script>

<template>
  <NuxtLayout name="africans">
    <template #fil-ariane>
      <AfricansFilAriane :segments="[{ libelle: 'Mon compte', vers: '/mon-compte/profil' }, { libelle: 'Espace partenaire' }]">
        <template #action>
          <AfricansBouton variante="secondaire" vers="/a-propos/partenaires">Voir les partenaires</AfricansBouton>
        </template>
      </AfricansFilAriane>
    </template>

    <div class="flex flex-col gap-8">
      <header class="max-w-prose">
        <h1 class="text-[32px]/[1.15] text-af-encre">Espace partenaire</h1>
        <p class="mt-3 text-[16px]/[1.5] text-af-corps">
          L’état de vos demandes de partenariat et, une fois acceptées, vos annonces dans le fil d’actualité.
        </p>
      </header>

      <p v-if="erreur" role="alert" class="text-[14px]/[1.4] text-af-faux">{{ erreur }}</p>
      <p v-if="confirmation" role="status" class="flex items-center gap-2 text-[14px]/[1.4] text-af-vert">
        <font-awesome-icon icon="fa-solid fa-circle-check" />{{ confirmation }}
      </p>

      <div v-if="chargement" class="h-48 animate-pulse rounded-lg bg-af-bordure" />

      <div v-else-if="!partenariats.length" class="rounded-lg border border-af-bordure bg-af-surface p-10 text-center">
        <p class="text-[16px]/[1.4] font-semibold text-af-encre">Aucune demande de partenariat</p>
        <p class="mx-auto mt-2 max-w-prose text-[14px]/[1.5] text-af-corps">
          Votre organisation finance ou soutient l’Afrique et sa diaspora ? Proposez un partenariat :
          acceptée, elle paraît sur la page des partenaires et peut publier des annonces dans le fil.
        </p>
        <AfricansBouton class="mt-6" icone="fa-solid fa-handshake" vers="/devenir-partenaire">Proposer un partenariat</AfricansBouton>
      </div>

      <section
        v-for="p in partenariats"
        v-else
        :key="p.id"
        class="flex flex-col gap-5 rounded-lg border border-af-bordure bg-af-surface p-5 sm:p-6"
      >
        <div class="flex flex-wrap items-start gap-4">
          <img v-if="p.logo_url" :src="p.logo_url" alt="" class="size-14 rounded border border-af-bordure object-contain p-1" />
          <div class="min-w-0 flex-1">
            <h2 class="text-[22px]/[1.3] text-af-encre">{{ p.denomination }}</h2>
            <p class="text-[14px]/[1.4] text-af-atone">{{ p.type_partenariat }} · demande du {{ date(p.created_at) }}</p>
          </div>
          <span class="rounded-full border px-3 py-1 text-[13px]/[1.2] font-semibold" :class="tonStatut[p.statut]">
            {{ LIBELLES_STATUT[p.statut] }}
          </span>
        </div>

        <p v-if="p.statut === 'en_attente'" class="text-[14px]/[1.5] text-af-corps">
          L’équipe examine votre demande. Vous pourrez proposer des annonces dès qu’elle sera acceptée.
        </p>
        <div v-else-if="p.statut === 'refuse'" class="flex flex-col gap-3">
          <p class="text-[14px]/[1.5] text-af-corps"><span class="font-semibold text-af-encre">Motif :</span> {{ p.motif_refus }}</p>
          <AfricansBouton class="self-start" variante="secondaire" vers="/devenir-partenaire">Faire une nouvelle demande</AfricansBouton>
        </div>

        <template v-else-if="p.statut === 'actif'">
          <div class="flex flex-wrap items-center justify-between gap-3 border-t border-af-bordure pt-5">
            <h3 class="text-[18px]/[1.3] text-af-encre">Annonces dans le fil</h3>
            <AfricansBouton icone="fa-solid fa-bullhorn" @click="formulairePour = p; confirmation = null">Proposer une annonce</AfricansBouton>
          </div>
          <p v-if="!p.publicites.length" class="text-[14px]/[1.5] text-af-corps">
            Aucune annonce pour l’instant. Chaque annonce est relue par l’équipe avant de paraître, au plus 90 jours.
          </p>
          <ul v-else class="flex flex-col divide-y divide-af-bordure">
            <li v-for="a in p.publicites" :key="a.id" class="flex flex-wrap items-start gap-4 py-4">
              <img v-if="a.image_url" :src="a.image_url" alt="" class="aspect-[1.91/1] w-28 shrink-0 rounded-sm object-cover" />
              <div class="min-w-0 flex-1">
                <div class="flex flex-wrap items-center gap-2">
                  <p class="text-[16px]/[1.3] font-semibold text-af-encre">{{ a.titre }}</p>
                  <span class="rounded-full border px-2 py-0.5 text-[12px]/[1.2] font-semibold" :class="tonStatut[a.etat]">
                    {{ enCours(a) ? 'En diffusion' : LIBELLES_ETAT_PUBLICITE[a.etat] }}
                  </span>
                </div>
                <p class="mt-1 text-[13px]/[1.4] text-af-atone">
                  Du {{ date(a.date_debut) }} au {{ date(a.date_fin) }} ·
                  {{ a.toute_afrique ? 'Toute l’Afrique' : a.pays.join(', ') }}
                </p>
                <p v-if="a.motif_refus" class="mt-1 text-[13px]/[1.4] text-af-faux">Motif : {{ a.motif_refus }}</p>
              </div>
              <dl class="flex gap-5 text-[13px]/[1.3] tabular-nums">
                <div><dt class="text-af-atone">Affichages</dt><dd class="text-[16px] font-semibold text-af-encre">{{ a.nb_affichages.toLocaleString('fr-FR') }}</dd></div>
                <div><dt class="text-af-atone">Clics</dt><dd class="text-[16px] font-semibold text-af-encre">{{ a.nb_clics.toLocaleString('fr-FR') }}</dd></div>
                <div><dt class="text-af-atone">Taux</dt><dd class="text-[16px] font-semibold text-af-encre">{{ taux(a) }}</dd></div>
              </dl>
              <button
                v-if="a.etat !== 'retiree'"
                type="button"
                class="flex items-center gap-1.5 text-[14px]/[1.4] text-af-faux hover:underline"
                @click="aRetirer = a"
              >
                <font-awesome-icon icon="fa-solid fa-trash" class="size-3.5" />Retirer
              </button>
            </li>
          </ul>
        </template>
      </section>
    </div>

    <AfricansModale
      v-model="formulaireOuvert"
      titre="Proposer une annonce"
      :sous-titre="formulairePour?.denomination"
      icone="fa-solid fa-bullhorn"
      taille="large"
    >
      <PartenairesFormulairePublicite
        v-if="formulairePour"
        :partenariat-id="formulairePour.id"
        :organisation="formulairePour.denomination"
        :logo-url="formulairePour.logo_url"
        @enregistre="onEnregistre"
        @annuler="formulairePour = null"
      />
    </AfricansModale>

    <AfricansModale
      :model-value="aRetirer !== null"
      titre="Retirer l’annonce ?"
      icone="fa-solid fa-trash"
      ton="chocolat"
      @update:model-value="aRetirer = null"
    >
      <div class="flex flex-col gap-4">
        <p class="text-[14px]/[1.5] text-af-corps">« {{ aRetirer?.titre }} » quittera le fil tout de suite.</p>
        <div class="flex justify-end gap-3">
          <AfricansBouton variante="secondaire" @click="aRetirer = null">Garder</AfricansBouton>
          <AfricansBouton :desactive="retrait" :tourne="retrait" icone="fa-solid fa-trash" @click="confirmerRetrait">Retirer</AfricansBouton>
        </div>
      </div>
    </AfricansModale>
  </NuxtLayout>
</template>
