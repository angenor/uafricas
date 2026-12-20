<script setup lang="ts">
/**
 * Inscription (ou modification) d'un acteur dans l'annuaire AfroZmarket.
 * La fiche part en vérification : rien n'est publié avant le back-office, et
 * toute modification d'une fiche publiée la renvoie en vérification.
 */
import {
  useZlecaf, TYPES_ACTEUR, TYPES_CONTINENTAUX, FAMILLES_FILIERE, messageErreurZlecaf,
  type ActeurAPI, type ActeurSaisie, type FiliereAPI, type PaysCarteAPI,
} from '~/composables/useZlecaf'

const props = defineProps<{
  /** Fiche à modifier ; absente pour une inscription. */
  acteur?: ActeurAPI | null
  /** Pays proposé d'office (page d'un pays). */
  paysIso?: string
  /**
   * Fiche publique d'un référent (migration 67) : nationale, limitée aux pays
   * `paysPermis` (id), sa source citée, publiée d'emblée.
   */
  publique?: boolean
  paysPermis?: string[]
}>()

const emit = defineEmits<{
  enregistre: [ActeurAPI]
  annuler: []
}>()

const { listerFilieres, carte, inscrire, modifier, creerFichePublique } = useZlecaf()
const sourceUrl = ref('')

const filieres = ref<FiliereAPI[]>([])
const pays = ref<PaysCarteAPI[]>([])
const envoi = ref(false)
const erreur = ref<string | null>(null)

const form = reactive<ActeurSaisie>({
  type_acteur: props.acteur?.type_acteur ?? '',
  nom: props.acteur?.nom ?? '',
  description: props.acteur?.description ?? '',
  portee: props.acteur?.portee ?? 'national',
  pays_id: props.acteur?.pays?.id ?? null,
  ville: props.acteur?.ville ?? '',
  adresse: props.acteur?.adresse ?? '',
  telephone: props.acteur?.telephone ?? '',
  email: props.acteur?.email ?? '',
  site_web: props.acteur?.site_web ?? '',
  filieres: props.acteur?.filieres.map(f => f.id) ?? [],
})

onMounted(async () => {
  const [f, p] = await Promise.all([listerFilieres(), carte()])
  filieres.value = f ?? []
  pays.value = (p ?? []).filter(x => !props.paysPermis || props.paysPermis.includes(x.id))
  if (!form.pays_id && props.paysPermis?.length === 1) form.pays_id = props.paysPermis[0]!
  if (!form.pays_id && props.paysIso) {
    form.pays_id = pays.value.find(x => x.code_iso2 === props.paysIso?.toUpperCase())?.id ?? null
  }
})

const peutEtreContinental = computed(() =>
  !props.publique && form.type_acteur !== '' && TYPES_CONTINENTAUX.includes(form.type_acteur),
)
// Une autorité ou une chambre de commerce est toujours nationale.
watch(peutEtreContinental, (ok) => {
  if (!ok) form.portee = 'national'
})

const aideType = computed(() => TYPES_ACTEUR.find(t => t.valeur === form.type_acteur)?.aide)

const filieresParFamille = computed(() => {
  const groupes: Record<string, FiliereAPI[]> = {}
  for (const f of filieres.value) (groupes[f.famille] ??= []).push(f)
  return Object.entries(FAMILLES_FILIERE)
    .filter(([cle]) => groupes[cle]?.length)
    .map(([cle, libelle]) => ({ cle, libelle, filieres: groupes[cle]! }))
})

const basculerFiliere = (id: string) => {
  const i = form.filieres.indexOf(id)
  if (i >= 0) form.filieres.splice(i, 1)
  else if (form.filieres.length < 10) form.filieres.push(id)
}

const longueurDescription = computed(() => form.description.trim().length)

const valider = (): string | null => {
  if (!form.type_acteur) return 'Choisissez le type d’acteur.'
  if (!form.nom.trim()) return 'Indiquez le nom.'
  if (longueurDescription.value < 20) return 'La description doit compter au moins 20 caractères.'
  if (form.portee === 'national' && !form.pays_id) return 'Choisissez le pays.'
  if (!form.telephone.trim() && !form.email.trim() && !form.site_web.trim()) {
    return 'Indiquez au moins un contact : téléphone, e-mail ou site web.'
  }
  if (props.publique && !/^(https?:\/\/)?[^\s.]+\.[^\s]+$/.test(sourceUrl.value.trim())) {
    return 'Citez la page officielle d’où viennent ces informations.'
  }
  return null
}

const envoyer = async () => {
  erreur.value = valider()
  if (erreur.value) return
  envoi.value = true
  try {
    const corps: ActeurSaisie = { ...form, pays_id: form.portee === 'national' ? form.pays_id : null }
    const res = props.publique
      ? await creerFichePublique(corps, sourceUrl.value.trim())
      : props.acteur ? await modifier(props.acteur.id, corps) : await inscrire(corps)
    if (res) emit('enregistre', res)
  }
  catch (e) {
    erreur.value = messageErreurZlecaf(e)
  }
  finally {
    envoi.value = false
  }
}
</script>

<template>
  <form class="flex flex-col gap-5" novalidate @submit.prevent="envoyer">
    <p v-if="publique" class="rounded border border-af-bordure bg-af-fond px-4 py-3 text-[14px]/[1.5] text-af-corps">
      Une fiche publique se rédige d’après une source officielle, que vous citez. Elle est publiée tout de
      suite, avec la mention « Fiche publique », et l’organisation pourra la revendiquer.
    </p>
    <p v-else class="rounded border border-af-bordure bg-af-fond px-4 py-3 text-[14px]/[1.5] text-af-corps">
      Votre fiche sera vérifiée par l’équipe avant d’apparaître dans l’annuaire.
      <template v-if="acteur?.etat === 'publie'">Une modification la renvoie en vérification.</template>
    </p>

    <div class="flex flex-col gap-2">
      <AfricansChamp v-model="form.type_acteur" type="select" libelle="Type d’acteur" obligatoire>
        <option value="" disabled>Choisir…</option>
        <option v-for="t in TYPES_ACTEUR" :key="t.valeur" :value="t.valeur">{{ t.libelle }}</option>
      </AfricansChamp>
      <p v-if="aideType" class="text-[12px]/[1.4] text-af-atone">{{ aideType }}</p>
    </div>

    <AfricansChamp v-model="form.nom" libelle="Nom de l’organisation ou de l’entreprise" obligatoire :maxlength="200" />

    <div class="flex flex-col gap-1">
      <AfricansChamp
        v-model="form.description"
        type="textarea"
        libelle="Activité"
        placeholder="Ce que vous faites, pour quels produits, sur quelles routes…"
        obligatoire
        :maxlength="3000"
      />
      <p class="text-right text-[12px]/[1.4] tabular-nums text-af-atone">{{ longueurDescription }} / 3 000</p>
    </div>

    <fieldset v-if="peutEtreContinental" class="flex flex-col gap-2">
      <legend class="mb-2 text-[14px]/[1.4] text-af-atone italic">Zone couverte</legend>
      <div class="grid gap-2 sm:grid-cols-2">
        <label
          v-for="o in [{ v: 'national', l: 'Un pays', d: 'Basé et actif dans un pays' }, { v: 'continental', l: 'Toute l’Afrique', d: 'Opère d’un pays à l’autre' }]"
          :key="o.v"
          class="flex cursor-pointer gap-3 rounded border p-3"
          :class="form.portee === o.v ? 'border-af-chocolat bg-af-chocolat/5' : 'border-af-bordure'"
        >
          <input v-model="form.portee" type="radio" :value="o.v" class="mt-1 accent-af-chocolat" />
          <span>
            <span class="block text-[14px]/[1.4] font-semibold text-af-encre">{{ o.l }}</span>
            <span class="block text-[12px]/[1.4] text-af-atone">{{ o.d }}</span>
          </span>
        </label>
      </div>
    </fieldset>

    <div v-if="form.portee === 'national'" class="grid gap-4 sm:grid-cols-2">
      <AfricansChamp
        :model-value="form.pays_id ?? ''"
        type="select"
        libelle="Pays"
        obligatoire
        @update:model-value="form.pays_id = $event || null"
      >
        <option value="" disabled>Choisir…</option>
        <option v-for="p in pays" :key="p.id" :value="p.id">{{ p.nom }}</option>
      </AfricansChamp>
      <AfricansChamp v-model="form.ville" libelle="Ville" :maxlength="200" />
    </div>

    <AfricansChamp v-model="form.adresse" libelle="Adresse" :maxlength="300" />

    <div class="grid gap-4 sm:grid-cols-2">
      <AfricansChamp v-model="form.telephone" type="tel" libelle="Téléphone" icone="fa-solid fa-phone" :maxlength="40" />
      <AfricansChamp v-model="form.email" type="email" libelle="E-mail" icone="fa-solid fa-envelope" :maxlength="254" />
    </div>
    <AfricansChamp v-model="form.site_web" type="url" libelle="Site web" icone="fa-solid fa-globe" placeholder="www.exemple.com" :maxlength="500" />
    <AfricansChamp
      v-if="publique"
      v-model="sourceUrl"
      type="url"
      libelle="Source (page officielle consultée)"
      icone="fa-solid fa-link"
      placeholder="https://www.commerce.gouv.ci/contact"
      obligatoire
      :maxlength="500"
    />

    <fieldset class="flex flex-col gap-3">
      <legend class="mb-1 text-[14px]/[1.4] text-af-atone italic">
        Filières concernées <span class="not-italic tabular-nums">({{ form.filieres.length }} / 10)</span>
      </legend>
      <div v-for="g in filieresParFamille" :key="g.cle" class="flex flex-col gap-2">
        <p class="text-[12px]/[1.4] font-semibold text-af-atone uppercase">{{ g.libelle }}</p>
        <div class="flex flex-wrap gap-1.5">
          <button
            v-for="f in g.filieres"
            :key="f.id"
            type="button"
            class="rounded-sm border px-2.5 py-1 text-[13px]/[1.4] transition"
            :class="form.filieres.includes(f.id)
              ? 'border-af-chocolat bg-af-chocolat text-af-surface'
              : 'border-af-bordure text-af-corps hover:border-af-chocolat'"
            :aria-pressed="form.filieres.includes(f.id)"
            @click="basculerFiliere(f.id)"
          >
            {{ f.nom }}
          </button>
        </div>
      </div>
    </fieldset>

    <p v-if="erreur" role="alert" class="flex items-center gap-2 text-[14px]/[1.4] text-af-faux">
      <font-awesome-icon icon="fa-solid fa-circle-exclamation" />{{ erreur }}
    </p>

    <div class="flex flex-wrap justify-end gap-3">
      <AfricansBouton variante="secondaire" @click="emit('annuler')">Annuler</AfricansBouton>
      <AfricansBouton type="submit" :desactive="envoi" :tourne="envoi" :icone="envoi ? 'fa-solid fa-spinner' : 'fa-solid fa-paper-plane'">
        {{ publique ? 'Publier la fiche' : acteur ? 'Envoyer la modification' : 'Envoyer pour vérification' }}
      </AfricansBouton>
    </div>
  </form>
</template>
