<script setup lang="ts">
/**
 * Espace du référent AfroZmarket (migration 67). Un membre nommé par
 * l'équipe pour un ou plusieurs pays y vérifie les fiches nationales de ses
 * pays, tranche les revendications « C'est mon organisation » et ajoute des
 * fiches publiques sourcées. Ses décisions publient directement ; elles sont
 * journalisées et l'équipe peut les reprendre.
 */
import {
  useZlecaf, messageErreurZlecaf, typeActeur, LIBELLES_LANCEMENT, LIBELLES_REVENDICATION,
  type ActeurAPI, type PaysReferentAPI, type RevendicationAPI,
} from '~/composables/useZlecaf'

definePageMeta({ middleware: 'auth', layout: false })
useHead({ title: 'Espace référent | AfroZmarket' })

const route = useRoute()
const router = useRouter()
const {
  mesPaysReferent, acteursReferent, publierReferent, refuserReferent, suspendreReferent,
  revendicationsReferent, accepterRevendication, refuserRevendication, mesActeurs,
} = useZlecaf()
/** Les fiches que le référent a inscrites lui-même : un autre les vérifie. */
const miennes = ref<Set<string>>(new Set())
const { formaterDate } = useFormatLocale()

const pays = ref<PaysReferentAPI[]>([])
const fiches = ref<ActeurAPI[]>([])
const revendications = ref<RevendicationAPI[]>([])
const chargement = ref(true)
const erreur = ref<string | null>(null)

type Onglet = 'a_verifier' | 'revendications' | 'publiees'
const onglet = ref<Onglet>(
  (['a_verifier', 'revendications', 'publiees'] as const).find(o => o === route.query.onglet) ?? 'a_verifier',
)
watch(onglet, o => router.replace({ query: { ...route.query, onglet: o } }))
const paysChoisi = ref('')

const charger = async () => {
  chargement.value = true
  erreur.value = null
  try {
    pays.value = (await mesPaysReferent()) ?? []
    if (!pays.value.length) return
    const [f, r, m] = await Promise.all([
      acteursReferent(paysChoisi.value || undefined),
      revendicationsReferent(),
      mesActeurs(),
    ])
    miennes.value = new Set((m ?? []).filter(a => a.origine === 'inscription').map(a => a.id))
    fiches.value = f ?? []
    revendications.value = (r ?? []).filter(x => !paysChoisi.value || x.pays_iso2 === paysChoisi.value)
  }
  catch (e) {
    erreur.value = messageErreurZlecaf(e)
  }
  finally {
    chargement.value = false
  }
}
onMounted(charger)
watch(paysChoisi, charger)

const aVerifier = computed(() => fiches.value.filter(f => f.etat === 'en_attente'))
const publiees = computed(() => fiches.value.filter(f => f.etat !== 'en_attente'))
const revendicationsEnCours = computed(() => revendications.value.filter(r => r.etat === 'en_attente'))
const revendicationsTranchees = computed(() => revendications.value.filter(r => r.etat !== 'en_attente'))

const onglets = computed(() => [
  { valeur: 'a_verifier', libelle: `À vérifier (${aVerifier.value.length})` },
  { valeur: 'revendications', libelle: `Revendications (${revendicationsEnCours.value.length})` },
  { valeur: 'publiees', libelle: `Annuaire (${publiees.value.length})` },
])

// ─── Décisions ───────────────────────────────────────────────────────────────
const enCours = ref<string | null>(null)
const agir = async (id: string, action: () => Promise<unknown>) => {
  enCours.value = id
  erreur.value = null
  try {
    await action()
    await charger()
  }
  catch (e) {
    erreur.value = messageErreurZlecaf(e)
  }
  finally {
    enCours.value = null
  }
}

/** Refus ou suspension : la même modale demande le motif. */
const motifPour = ref<{ id: string, nom: string, genre: 'refus' | 'suspension' | 'revendication' } | null>(null)
const motif = ref('')
const ouvrirMotif = (id: string, nom: string, genre: 'refus' | 'suspension' | 'revendication') => {
  motif.value = ''
  motifPour.value = { id, nom, genre }
}
const titreMotif = computed(() => ({
  refus: 'Refuser la fiche',
  suspension: 'Suspendre la fiche',
  revendication: 'Refuser la demande',
})[motifPour.value?.genre ?? 'refus'])
const confirmerMotif = async () => {
  const cible = motifPour.value
  if (!cible) return
  if (cible.genre !== 'suspension' && !motif.value.trim()) {
    erreur.value = 'Indiquez le motif : la personne concernée le lira.'
    return
  }
  motifPour.value = null
  await agir(cible.id, () =>
    cible.genre === 'refus'
      ? refuserReferent(cible.id, motif.value.trim())
      : cible.genre === 'suspension'
        ? suspendreReferent(cible.id, motif.value.trim())
        : refuserRevendication(cible.id, motif.value.trim()),
  )
}

// ─── Fiche publique ──────────────────────────────────────────────────────────
const ajoutOuvert = ref(false)
const paysPermis = computed(() => pays.value.map(p => p.id))
const onFicheCreee = () => {
  ajoutOuvert.value = false
  onglet.value = 'publiees'
  charger()
}
</script>

<template>
  <NuxtLayout name="africans">
    <template #fil-ariane>
      <AfricansFilAriane :segments="[{ libelle: 'AfroZmarket', vers: '/marche-africain' }, { libelle: 'Espace référent' }]">
        <template v-if="pays.length" #action>
          <AfricansBouton icone="fa-solid fa-plus" @click="ajoutOuvert = true">Ajouter une fiche publique</AfricansBouton>
        </template>
      </AfricansFilAriane>
    </template>

    <div class="flex flex-col gap-6">
      <header class="flex flex-col gap-2">
        <h1 class="text-[28px]/[1.2] text-af-encre">Espace référent</h1>
        <p class="max-w-prose text-[15px]/[1.5] text-af-corps">
          Vous tenez l’annuaire AfroZmarket de vos pays : vérifiez les fiches inscrites par les membres,
          confiez les fiches publiques aux organisations qui les revendiquent, ajoutez celles qui manquent.
          Vos décisions sont publiées tout de suite.
        </p>
      </header>

      <p v-if="erreur" role="alert" class="flex items-center gap-2 text-[14px]/[1.4] text-af-faux">
        <font-awesome-icon icon="fa-solid fa-circle-exclamation" />{{ erreur }}
      </p>

      <div v-if="chargement && !pays.length" class="flex flex-col gap-3">
        <div v-for="n in 3" :key="n" class="h-24 animate-pulse rounded-lg bg-af-bordure" />
      </div>

      <div v-else-if="!pays.length" class="rounded-lg border border-af-bordure bg-af-surface p-8 text-center">
        <p class="text-[16px]/[1.4] font-semibold text-af-encre">Vous n’êtes référent d’aucun pays</p>
        <p class="mx-auto mt-2 max-w-prose text-[14px]/[1.5] text-af-corps">
          Les référents sont nommés par l’équipe AfricanS, pays par pays, au lancement d’AfroZmarket.
        </p>
      </div>

      <template v-else>
        <!-- Pays du référent : chacun filtre la page. -->
        <ul class="flex flex-wrap gap-2" aria-label="Vos pays">
          <li v-if="pays.length > 1">
            <button
              type="button"
              class="rounded border px-3 py-2 text-[14px]/[1.3]"
              :class="paysChoisi === '' ? 'border-af-chocolat bg-af-chocolat text-af-surface' : 'border-af-bordure bg-af-surface text-af-corps hover:border-af-chocolat'"
              @click="paysChoisi = ''"
            >
              Tous mes pays
            </button>
          </li>
          <li v-for="p in pays" :key="p.id">
            <button
              type="button"
              class="flex items-center gap-2 rounded border px-3 py-2 text-[14px]/[1.3]"
              :class="paysChoisi === p.code_iso2 || pays.length === 1 ? 'border-af-chocolat bg-af-chocolat/5 text-af-encre' : 'border-af-bordure bg-af-surface text-af-corps hover:border-af-chocolat'"
              @click="paysChoisi = p.code_iso2"
            >
              <img :src="`https://flagcdn.com/w40/${p.code_iso2.toLowerCase()}.png`" alt="" class="h-3.5 w-5 rounded-sm object-cover" />
              <span class="font-semibold">{{ p.nom }}</span>
              <span class="text-[12px]/[1.3] text-af-atone">{{ LIBELLES_LANCEMENT[p.lancement] }} · {{ p.nb_publies }} fiches</span>
            </button>
          </li>
        </ul>

        <AfricansOnglets :model-value="onglet" :onglets="onglets" @update:model-value="onglet = $event as Onglet" />

        <!-- À vérifier -->
        <section v-if="onglet === 'a_verifier'" role="tabpanel" class="flex flex-col gap-4">
          <p v-if="!aVerifier.length" class="rounded-lg border border-af-bordure bg-af-surface p-6 text-[14px]/[1.5] text-af-corps">
            Aucune fiche n’attend de vérification. Les nouvelles inscriptions de vos pays arriveront ici.
          </p>
          <div v-else class="grid gap-5 md:grid-cols-2">
            <MarcheZlecafCarteActeur v-for="f in aVerifier" :key="f.id" :acteur="f" avec-etat>
              <template #actions>
                <p v-if="miennes.has(f.id)" class="text-[13px]/[1.4] text-af-atone">
                  Votre propre fiche : un autre référent ou l’équipe la vérifie.
                </p>
                <div v-else class="flex flex-col gap-2">
                  <p class="text-[12px]/[1.4] text-af-atone">
                    Vérifiez un contact (site, standard) avant de publier.
                  </p>
                  <div class="flex flex-wrap gap-2">
                    <AfricansBouton
                      icone="fa-solid fa-check"
                      :desactive="enCours === f.id"
                      :tourne="enCours === f.id"
                      @click="agir(f.id, () => publierReferent(f.id))"
                    >
                      Publier
                    </AfricansBouton>
                    <AfricansBouton variante="secondaire" icone="fa-solid fa-xmark" @click="ouvrirMotif(f.id, f.nom, 'refus')">
                      Refuser
                    </AfricansBouton>
                  </div>
                </div>
              </template>
            </MarcheZlecafCarteActeur>
          </div>
        </section>

        <!-- Revendications -->
        <section v-else-if="onglet === 'revendications'" role="tabpanel" class="flex flex-col gap-4">
          <p v-if="!revendicationsEnCours.length" class="rounded-lg border border-af-bordure bg-af-surface p-6 text-[14px]/[1.5] text-af-corps">
            Aucune demande en cours. Quand une organisation clique « C’est mon organisation » sur une fiche
            publique de vos pays, sa demande arrive ici.
          </p>
          <article
            v-for="r in revendicationsEnCours"
            :key="r.id"
            class="flex flex-col gap-3 rounded-lg border border-af-bordure bg-af-surface p-5"
          >
            <div class="flex flex-wrap items-baseline justify-between gap-2">
              <h2 class="text-[17px]/[1.3] text-af-encre">{{ r.acteur_nom }}</h2>
              <span class="text-[12px]/[1.4] text-af-atone">
                {{ typeActeur(r.type_acteur)?.libelle }}<template v-if="r.pays_nom"> · {{ r.pays_nom }}</template>
              </span>
            </div>
            <p class="text-[14px]/[1.5] text-af-corps">
              <NuxtLink :to="`/profil/${r.demandeur_id}`" class="font-semibold text-af-chocolat hover:underline">{{ r.demandeur_nom }}</NuxtLink> <AfricansPointIdentification :membre="r.demandeur_id" />,
              {{ r.fonction }}, le {{ formaterDate(r.created_at) }}
            </p>
            <blockquote class="border-s-2 border-af-bordure ps-3 text-[14px]/[1.5] whitespace-pre-line text-af-corps">{{ r.message }}</blockquote>
            <p class="text-[12px]/[1.4] text-af-atone">
              Vérifiez par un canal de l’organisation (standard, adresse du domaine officiel) avant d’accepter :
              la fiche passera à ce membre.
            </p>
            <div class="flex flex-wrap gap-2">
              <AfricansBouton
                icone="fa-solid fa-check"
                :desactive="enCours === r.id"
                :tourne="enCours === r.id"
                @click="agir(r.id, () => accepterRevendication(r.id))"
              >
                Confier la fiche
              </AfricansBouton>
              <AfricansBouton variante="secondaire" icone="fa-solid fa-xmark" @click="ouvrirMotif(r.id, r.acteur_nom, 'revendication')">
                Refuser
              </AfricansBouton>
            </div>
          </article>

          <details v-if="revendicationsTranchees.length" class="rounded-lg border border-af-bordure bg-af-surface p-4">
            <summary class="cursor-pointer text-[14px]/[1.4] font-semibold text-af-encre">
              Demandes tranchées ({{ revendicationsTranchees.length }})
            </summary>
            <ul class="mt-3 flex flex-col divide-y divide-af-bordure">
              <li v-for="r in revendicationsTranchees" :key="r.id" class="flex flex-wrap justify-between gap-2 py-2 text-[14px]/[1.4]">
                <span class="text-af-encre">{{ r.acteur_nom }} · {{ r.demandeur_nom }}</span>
                <span :class="r.etat === 'acceptee' ? 'text-af-vert' : 'text-af-faux'">
                  {{ LIBELLES_REVENDICATION[r.etat] }}<template v-if="r.decide_at"> le {{ formaterDate(r.decide_at) }}</template>
                </span>
              </li>
            </ul>
          </details>
        </section>

        <!-- Annuaire du pays -->
        <section v-else role="tabpanel" class="flex flex-col gap-4">
          <p v-if="!publiees.length" class="rounded-lg border border-af-bordure bg-af-surface p-6 text-[14px]/[1.5] text-af-corps">
            Aucune fiche publiée pour l’instant.
          </p>
          <div v-else class="grid gap-5 md:grid-cols-2">
            <MarcheZlecafCarteActeur v-for="f in publiees" :key="f.id" :acteur="f" avec-etat>
              <template #actions>
                <div v-if="!miennes.has(f.id)" class="flex flex-wrap gap-2">
                  <AfricansBouton
                    v-if="f.etat === 'publie'"
                    variante="secondaire"
                    icone="fa-solid fa-pause"
                    @click="ouvrirMotif(f.id, f.nom, 'suspension')"
                  >
                    Suspendre
                  </AfricansBouton>
                  <AfricansBouton
                    v-else
                    variante="secondaire"
                    icone="fa-solid fa-check"
                    :desactive="enCours === f.id"
                    @click="agir(f.id, () => publierReferent(f.id))"
                  >
                    Publier
                  </AfricansBouton>
                </div>
              </template>
            </MarcheZlecafCarteActeur>
          </div>
        </section>
      </template>
    </div>

    <template #rail>
      <AfricansPanneau titre="Le rôle du référent" icone="fa-solid fa-user-check">
        <ul class="flex list-disc flex-col gap-2 ps-4 text-[14px]/[1.5] text-af-corps">
          <li>Publier une fiche seulement après avoir joint l’organisation ou vu son site.</li>
          <li>Refuser avec un motif clair : l’auteur le lit et peut corriger.</li>
          <li>Une fiche publique cite toujours sa source officielle.</li>
          <li>Les fiches qui couvrent toute l’Afrique restent vérifiées par l’équipe.</li>
        </ul>
      </AfricansPanneau>
    </template>

    <AfricansModale
      :model-value="motifPour !== null"
      :titre="titreMotif"
      :sous-titre="motifPour?.nom"
      icone="fa-solid fa-xmark"
      ton="chocolat"
      @update:model-value="motifPour = null"
    >
      <form class="flex flex-col gap-4" @submit.prevent="confirmerMotif">
        <AfricansChamp
          v-model="motif"
          type="textarea"
          :libelle="motifPour?.genre === 'suspension' ? 'Motif (facultatif)' : 'Motif'"
          placeholder="Ce qui manque ou ne correspond pas, pour que la personne puisse corriger"
          :obligatoire="motifPour?.genre !== 'suspension'"
          :maxlength="1000"
        />
        <div class="flex justify-end gap-3">
          <AfricansBouton variante="secondaire" @click="motifPour = null">Annuler</AfricansBouton>
          <AfricansBouton type="submit" icone="fa-solid fa-check">Confirmer</AfricansBouton>
        </div>
      </form>
    </AfricansModale>

    <AfricansModale
      v-model="ajoutOuvert"
      titre="Ajouter une fiche publique"
      sous-titre="Relevée d’après une source officielle"
      icone="fa-solid fa-plus"
      taille="large"
    >
      <MarcheZlecafFormulaireActeur
        v-if="ajoutOuvert"
        publique
        :pays-permis="paysPermis"
        @enregistre="onFicheCreee"
        @annuler="ajoutOuvert = false"
      />
    </AfricansModale>
  </NuxtLayout>
</template>
