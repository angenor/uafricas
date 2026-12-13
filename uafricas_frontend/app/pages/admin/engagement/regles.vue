<script setup lang="ts">
/**
 * Back-office : le barème d'engagement, lu comme une règle du jeu.
 *
 * Lecture d'abord : une ligne par règle active, regroupée par catégorie, en
 * phrase claire. Modifier ouvre un panneau avec un aperçu de ce que la règle
 * peut rapporter et les badges qui en dépendent. Les règles inactives et les
 * paliers de popularité (mécanisme remplacé par le crédit unitaire du j'aime)
 * passent dans « Archivées ».
 *
 * Une règle inactive n'est jamais supprimée quand elle a déjà crédité : son
 * montant d'origine est gardé et la réactiver rétablit le crédit sans
 * redéploiement.
 */
import { computed, ref, onMounted } from 'vue'
import {
  useAdminEngagement,
  type AdminRegle,
  type AdminPalier,
  type AdminCategorie,
  type AdminActionDisponible,
  type AdminBadge,
} from '~/composables/useAdminEngagement'

definePageMeta({ layout: 'admin', middleware: ['admin'] })
useHead({ title: 'Barème, Administration' })

const {
  listerRegles, listerActionsDisponibles, creerRegle, modifierRegle, supprimerRegle,
  listerCategories, listerPaliers, listerBadges,
} = useAdminEngagement()

const regles = ref<AdminRegle[]>([])
const paliers = ref<AdminPalier[]>([])
const categories = ref<AdminCategorie[]>([])
const badges = ref<AdminBadge[]>([])
const actionsDisponibles = ref<AdminActionDisponible[]>([])
const chargement = ref(true)
const erreurChargement = ref('')
const message = ref('')

const rafraichir = async () => {
  chargement.value = true
  erreurChargement.value = ''
  try {
    ;[regles.value, paliers.value, categories.value, actionsDisponibles.value, badges.value] = await Promise.all([
      listerRegles(), listerPaliers(), listerCategories(), listerActionsDisponibles(), listerBadges(),
    ])
  } catch {
    erreurChargement.value = 'Le barème n\'a pas pu être chargé.'
  } finally {
    chargement.value = false
  }
}
onMounted(rafraichir)

const notifier = (m: string) => {
  message.value = m
  setTimeout(() => { if (message.value === m) message.value = '' }, 3000)
}

const messageErreur = (e: unknown) =>
  (e as { data?: { error?: string } })?.data?.error || 'L\'opération a échoué.'

// ── Lecture : groupes par catégorie ─────────────────────────────────────────

interface Groupe { cle: string, libelle: string, icone: string, regles: AdminRegle[] }

const groupes = computed<Groupe[]>(() => {
  const actives = regles.value.filter(r => r.actif)
  const liste: Groupe[] = [...categories.value]
    .sort((a, b) => a.ordre - b.ordre)
    .map(c => ({
      cle: c.id,
      libelle: c.libelle,
      icone: c.icone || 'layer-group',
      regles: actives.filter(r => r.categorie_id === c.id),
    }))
  const sansCategorie = actives.filter(r => !r.categorie_id)
  if (sansCategorie.length) liste.push({ cle: 'aucune', libelle: 'Sans catégorie', icone: 'circle-question', regles: sansCategorie })
  // Les règles qui créditent d'abord, les compteurs à 0 point ensuite
  for (const g of liste) g.regles.sort((a, b) => Math.abs(b.points) - Math.abs(a.points) || a.libelle.localeCompare(b.libelle))
  return liste.filter(g => g.regles.length)
})

const archivees = computed(() => regles.value.filter(r => !r.actif))
const nombreActives = computed(() => regles.value.length - archivees.value.length)
const archivesOuvertes = ref(false)

const badgesDe = (r: AdminRegle) => badgesDeRegle(r, badges.value)

/** Une alerte par règle, seulement quand il y a quelque chose à faire. */
const alerteRegle = (r: AdminRegle): string | null => {
  if (!r.instrumentee) return 'Le code n\'émet pas cette action : elle ne créditera rien.'
  if (r.actif && r.nombre_mouvements === 0 && r.points !== 0) return 'Jamais déclenchée.'
  return null
}

const nombre = (n: number) => n.toLocaleString('fr-FR')

// ── Panneau : modifier ou créer ─────────────────────────────────────────────

interface Formulaire {
  type_action: string
  libelle: string
  categorie_id: string | null
  points: number
  reputation_delta: number
  plafond_journalier: number | null
  plafond_mensuel: number | null
  seuil_declencheur: number | null
  actif: boolean
}

const panneau = ref(false)
/** Règle modifiée ; nulle quand on en crée une */
const enCours = ref<AdminRegle | null>(null)
const form = ref<Formulaire>(vierge())
const enregistrement = ref(false)
const erreurPanneau = ref('')

function vierge(): Formulaire {
  return {
    type_action: '', libelle: '', categorie_id: null, points: 1, reputation_delta: 0,
    plafond_journalier: null, plafond_mensuel: null, seuil_declencheur: null, actif: true,
  }
}

const ouvrir = (r: AdminRegle) => {
  enCours.value = r
  form.value = {
    type_action: r.type_action,
    libelle: r.libelle,
    categorie_id: r.categorie_id,
    points: r.points,
    reputation_delta: r.reputation_delta,
    plafond_journalier: r.plafond_journalier,
    plafond_mensuel: r.plafond_mensuel,
    seuil_declencheur: r.seuil_declencheur,
    actif: r.actif,
  }
  erreurPanneau.value = ''
  panneau.value = true
}

const nouvelle = () => {
  enCours.value = null
  form.value = vierge()
  erreurPanneau.value = ''
  panneau.value = true
}

/** Les actions branchées dans le code et pas encore couvertes par une règle. */
const actionsSansRegle = computed(() => actionsDisponibles.value.filter(a => !a.regle_existante))

const choisirAction = (a: AdminActionDisponible) => {
  form.value.type_action = a.type_action
  if (!form.value.libelle) form.value.libelle = a.libelle_defaut
}

/** Un champ numérique vidé revient en `""` : on le ramène à « pas de limite ». */
const nul = (v: number | null | string) => (v === '' || v == null ? null : Number(v))

const apercu = computed(() => apercuRegle({
  points: Number(form.value.points) || 0,
  plafond_journalier: nul(form.value.plafond_journalier),
  plafond_mensuel: nul(form.value.plafond_mensuel),
  seuil_declencheur: nul(form.value.seuil_declencheur),
}))

const badgesDuFormulaire = computed(() => enCours.value ? badgesDe({ ...enCours.value, categorie_id: form.value.categorie_id }) : [])

/** Un plafond inférieur aux points d'une occurrence bloque tout crédit : le dire avant. */
const plafondTropBas = computed(() => {
  const p = Number(form.value.points) || 0
  const j = nul(form.value.plafond_journalier)
  return p > 0 && j != null && j < p
})

const enregistrer = async () => {
  const f = form.value
  if (!f.libelle.trim()) { erreurPanneau.value = 'Le libellé est obligatoire.'; return }
  if (!enCours.value && !f.type_action.trim()) { erreurPanneau.value = 'Choisissez l\'action à récompenser.'; return }
  enregistrement.value = true
  erreurPanneau.value = ''
  const corps = {
    libelle: f.libelle.trim(),
    categorie_id: f.categorie_id || null,
    points: Number(f.points) || 0,
    reputation_delta: Number(f.reputation_delta) || 0,
    plafond_journalier: nul(f.plafond_journalier),
    plafond_mensuel: nul(f.plafond_mensuel),
    seuil_declencheur: nul(f.seuil_declencheur),
    actif: f.actif,
  }
  try {
    if (enCours.value) {
      await modifierRegle(enCours.value.id, corps)
      notifier(`« ${corps.libelle} » enregistrée.`)
    } else {
      await creerRegle({ type_action: f.type_action.trim(), ...corps })
      notifier(`« ${corps.libelle} » ajoutée au barème.`)
    }
    panneau.value = false
    await rafraichir()
  } catch (e) {
    erreurPanneau.value = messageErreur(e)
  } finally {
    enregistrement.value = false
  }
}

/** Archiver = désactiver : la règle garde son montant et se réactive d'un clic. */
const basculerActif = async (r: AdminRegle, actif: boolean) => {
  try {
    await modifierRegle(r.id, { actif })
    notifier(actif ? `« ${r.libelle} » réactivée : elle crédite de nouveau.` : `« ${r.libelle} » archivée.`)
    panneau.value = false
    await rafraichir()
  } catch (e) {
    erreurPanneau.value = messageErreur(e)
  }
}

const supprimer = async (r: AdminRegle) => {
  if (!confirm(`Supprimer définitivement la règle « ${r.libelle} » ? Elle n'a jamais crédité personne.`)) return
  try {
    await supprimerRegle(r.id)
    notifier(`« ${r.libelle} » supprimée.`)
    panneau.value = false
    await rafraichir()
  } catch (e) {
    erreurPanneau.value = messageErreur(e)
  }
}

// ── Paliers (archivés) ──────────────────────────────────────────────────────

const libelleFamille = (f: string | null) => (f ? f.replace(/_/g, ' ') : 'toutes familles')
</script>

<template>
  <div class="space-y-6 p-6">
    <div class="flex flex-wrap items-start justify-between gap-3">
      <div>
        <h1 class="text-2xl font-bold">Barème</h1>
        <p class="text-sm text-base-content/70">
          Ce qui rapporte des points aux membres. Trois sources créditent : j'aime, partages et cadeaux reçus ;
          les autres règles comptent pour la réputation et les badges.
        </p>
      </div>
      <div class="flex flex-wrap gap-2">
        <NuxtLink to="/admin/engagement/categories" class="btn btn-sm btn-ghost">Catégories</NuxtLink>
        <NuxtLink to="/admin/engagement/niveaux" class="btn btn-sm btn-ghost">Niveaux</NuxtLink>
        <button class="btn btn-sm btn-primary" @click="nouvelle">
          <font-awesome-icon icon="fa-solid fa-plus" /> Nouvelle règle
        </button>
      </div>
    </div>

    <div v-if="message" role="status" class="alert alert-success py-2 text-sm">{{ message }}</div>

    <div v-if="chargement" class="space-y-3" aria-busy="true">
      <div v-for="n in 4" :key="n" class="skeleton h-16 w-full" />
    </div>

    <div v-else-if="erreurChargement" class="alert alert-error py-2 text-sm">
      {{ erreurChargement }}
      <button class="btn btn-xs" @click="rafraichir">Réessayer</button>
    </div>

    <template v-else>
      <p class="text-sm text-base-content/70">
        {{ nombreActives }} règles actives · {{ archivees.length }} archivées
      </p>

      <!-- ─── Règles actives, par catégorie ─── -->
      <section
        v-for="g in groupes"
        :key="g.cle"
        class="rounded-box border border-base-300 bg-base-100"
        :aria-labelledby="`groupe-${g.cle}`"
      >
        <h2 :id="`groupe-${g.cle}`" class="flex items-center gap-2 border-b border-base-300 px-4 py-2.5 text-sm font-semibold">
          <font-awesome-icon :icon="`fa-solid fa-${g.icone}`" class="text-primary" />
          {{ g.libelle }}
          <span class="font-normal text-base-content/60">{{ g.regles.length }} règle{{ g.regles.length > 1 ? 's' : '' }}</span>
        </h2>
        <ul class="divide-y divide-base-300">
          <li v-for="r in g.regles" :key="r.id">
            <button
              type="button"
              class="flex w-full items-center gap-4 px-4 py-3 text-start hover:bg-base-200 focus-visible:bg-base-200 focus-visible:outline-none"
              @click="ouvrir(r)"
            >
              <span class="min-w-0 flex-1">
                <span class="block font-medium">{{ r.libelle }}</span>
                <span class="block text-xs text-base-content/70">
                  {{ [...detailsRegle(r), `déclenchée ${nombre(r.nombre_mouvements)} fois`].join(' · ') }}
                </span>
                <span v-if="badgesDe(r).length" class="mt-0.5 block text-xs text-base-content/60">
                  Compte pour {{ badgesDe(r).map(b => `« ${b.libelle} »`).join(', ') }}
                </span>
                <span v-if="alerteRegle(r)" class="mt-0.5 block text-xs text-warning">
                  <font-awesome-icon icon="fa-solid fa-triangle-exclamation" /> {{ alerteRegle(r) }}
                </span>
              </span>
              <span
                class="w-14 shrink-0 text-end text-lg font-semibold tabular-nums"
                :class="r.points > 0 ? 'text-success' : r.points < 0 ? 'text-error' : 'text-base-content/40'"
              >{{ signe(r.points) }}</span>
              <font-awesome-icon icon="fa-solid fa-chevron-right" class="text-xs text-base-content/40" />
            </button>
          </li>
        </ul>
      </section>

      <!-- ─── Archivées ─── -->
      <section class="rounded-box border border-base-300 bg-base-100">
        <button
          type="button"
          class="flex w-full items-center gap-2 px-4 py-2.5 text-start text-sm font-semibold"
          :aria-expanded="archivesOuvertes"
          aria-controls="archives"
          @click="archivesOuvertes = !archivesOuvertes"
        >
          <font-awesome-icon :icon="archivesOuvertes ? 'fa-solid fa-chevron-down' : 'fa-solid fa-chevron-right'" class="w-3 text-xs" />
          Archivées
          <span class="font-normal text-base-content/60">
            {{ archivees.length }} règles, {{ paliers.length }} paliers de popularité
          </span>
        </button>
        <div v-if="archivesOuvertes" id="archives" class="space-y-4 border-t border-base-300 px-4 py-3">
          <p class="text-xs text-base-content/70">
            Une règle archivée ne crédite plus rien, mais garde son montant : la réactiver rétablit le crédit
            aussitôt.
          </p>
          <ul class="divide-y divide-base-300">
            <li v-for="r in archivees" :key="r.id" class="flex items-center gap-4 py-2">
              <button type="button" class="min-w-0 flex-1 text-start" @click="ouvrir(r)">
                <span class="block text-sm text-base-content/80">{{ r.libelle }}</span>
                <span class="block text-xs text-base-content/60">
                  {{ signe(r.points) }} points · {{ r.categorie_libelle || 'sans catégorie' }} · déclenchée {{ nombre(r.nombre_mouvements) }} fois
                  <template v-if="!r.instrumentee"> · le code n'émet plus cette action</template>
                </span>
              </button>
              <button class="btn btn-xs btn-ghost" :disabled="!r.instrumentee" @click="basculerActif(r, true)">
                Réactiver
              </button>
            </li>
          </ul>

          <div v-if="paliers.length">
            <h3 class="text-sm font-semibold">Paliers de popularité</h3>
            <p class="text-xs text-base-content/70">
              Mécanisme remplacé par le crédit de chaque j'aime reçu (règle « J'aime reçu sur un contenu »). Un palier
              ne se déclenchait qu'une fois par contenu, jamais par membre. Gardés pour mémoire.
            </p>
            <ul class="mt-1 text-xs text-base-content/70">
              <li v-for="p in paliers" :key="p.id" class="tabular-nums">
                {{ nombre(p.seuil_likes) }} j'aime → {{ signe(p.points) }} points · {{ libelleFamille(p.type_objet) }}
                <template v-if="p.actif"> · encore actif</template>
              </li>
            </ul>
          </div>
        </div>
      </section>
    </template>

    <!-- ─── Panneau de modification ─── -->
    <AdminPanneau
      :ouvert="panneau"
      :titre="enCours ? enCours.libelle : 'Nouvelle règle'"
      :sous-titre="enCours ? `Clé technique : ${enCours.type_action}` : 'Récompenser une action du site'"
      @fermer="panneau = false"
    >
      <form id="form-regle" class="space-y-5" @submit.prevent="enregistrer">
        <div v-if="erreurPanneau" role="alert" class="alert alert-error py-2 text-sm">{{ erreurPanneau }}</div>

        <!-- Création : l'action à récompenser, tirée du catalogue -->
        <fieldset v-if="!enCours" class="space-y-2">
          <legend class="text-sm font-semibold">Action récompensée</legend>
          <div v-if="actionsSansRegle.length" class="flex flex-wrap gap-1.5">
            <button
              v-for="a in actionsSansRegle"
              :key="a.type_action"
              type="button"
              class="btn btn-xs"
              :class="form.type_action === a.type_action ? 'btn-primary' : 'btn-outline'"
              :aria-pressed="form.type_action === a.type_action"
              @click="choisirAction(a)"
            >
              {{ a.libelle_defaut }}
            </button>
          </div>
          <p v-else class="text-xs text-base-content/70">
            Toutes les actions que le site sait émettre ont déjà leur règle. Une clé saisie à la main ne créditera rien
            tant que le code ne l'émet pas.
          </p>
          <label class="flex flex-col gap-1">
            <span class="text-xs">Clé technique</span>
            <input v-model="form.type_action" class="input input-sm input-bordered font-mono" placeholder="ex. contribution_validee">
          </label>
        </fieldset>

        <label class="flex flex-col gap-1">
          <span class="text-sm font-semibold">Ce que fait le membre</span>
          <input v-model="form.libelle" required class="input input-bordered" placeholder="ex. J'aime reçu sur un contenu">
          <span class="text-xs text-base-content/60">Lu par les membres dans leur historique de points.</span>
        </label>

        <label class="flex flex-col gap-1">
          <span class="text-sm font-semibold">Catégorie</span>
          <select v-model="form.categorie_id" class="select select-bordered">
            <option :value="null">Aucune</option>
            <option v-for="c in categories" :key="c.id" :value="c.id">{{ c.libelle }}</option>
          </select>
          <span class="text-xs text-base-content/60">
            Changer de catégorie ne déplace pas les points déjà gagnés.
          </span>
        </label>

        <div class="grid grid-cols-2 gap-3">
          <label class="flex flex-col gap-1">
            <span class="text-sm font-semibold">Points</span>
            <input v-model.number="form.points" type="number" class="input input-bordered tabular-nums">
            <span class="text-xs text-base-content/60">Négatif : retire des points.</span>
          </label>
          <label class="flex flex-col gap-1">
            <span class="text-sm font-semibold">Réputation</span>
            <input v-model.number="form.reputation_delta" type="number" class="input input-bordered tabular-nums">
          </label>
        </div>

        <fieldset class="space-y-2">
          <legend class="text-sm font-semibold">Limites</legend>
          <p class="text-xs text-base-content/70">
            En <strong>points</strong>, pas en nombre d'actions : trois bonus de 10 points par jour se règlent à 30.
            Vide : pas de limite.
          </p>
          <div class="grid grid-cols-3 gap-3">
            <label class="flex flex-col gap-1">
              <span class="text-xs">Par jour</span>
              <input v-model.number="form.plafond_journalier" type="number" min="0" class="input input-sm input-bordered tabular-nums" placeholder="aucune">
            </label>
            <label class="flex flex-col gap-1">
              <span class="text-xs">Par mois</span>
              <input v-model.number="form.plafond_mensuel" type="number" min="0" class="input input-sm input-bordered tabular-nums" placeholder="aucune">
            </label>
            <label class="flex flex-col gap-1">
              <span class="text-xs">Toutes les N fois</span>
              <input v-model.number="form.seuil_declencheur" type="number" min="1" class="input input-sm input-bordered tabular-nums" placeholder="chaque fois">
            </label>
          </div>
          <p v-if="plafondTropBas" class="text-xs text-warning">
            La limite du jour est plus basse que les points d'une seule action : la règle ne créditera rien.
          </p>
        </fieldset>

        <div class="rounded-box bg-base-200 p-3 text-sm" aria-live="polite">
          <p class="text-xs font-semibold uppercase tracking-wide text-base-content/60">Aperçu</p>
          <p class="mt-1">{{ apercu }}</p>
        </div>

        <div v-if="enCours" class="space-y-1 text-sm">
          <p class="font-semibold">Badges qui en dépendent</p>
          <ul v-if="badgesDuFormulaire.length" class="text-base-content/80">
            <li v-for="b in badgesDuFormulaire" :key="b.id">
              « {{ b.libelle }} »
              <span class="text-base-content/60">· obtenu par {{ nombre(b.nombre_detenteurs) }} membre{{ b.nombre_detenteurs > 1 ? 's' : '' }}</span>
            </li>
          </ul>
          <p v-else class="text-base-content/60">Aucun. Archiver cette règle ne bloque aucun badge.</p>
          <p v-if="badgesDuFormulaire.length && form.actif" class="text-xs text-base-content/60">
            Archiver cette règle fige ces badges : plus personne ne pourra les obtenir.
          </p>
          <p class="pt-2 text-xs text-base-content/60">
            Déclenchée {{ nombre(enCours.nombre_mouvements) }} fois.
            <template v-if="!enCours.instrumentee"> Le code n'émet pas cette action : la règle ne crédite rien.</template>
          </p>
        </div>
      </form>

      <template #pied>
        <div class="flex w-full flex-wrap items-center gap-2">
          <template v-if="enCours">
            <button
              v-if="enCours.nombre_mouvements === 0"
              type="button"
              class="btn btn-sm btn-ghost text-error"
              @click="supprimer(enCours)"
            >Supprimer</button>
            <button
              v-else-if="enCours.actif"
              type="button"
              class="btn btn-sm btn-ghost"
              @click="basculerActif(enCours, false)"
            >Archiver</button>
            <button
              v-else
              type="button"
              class="btn btn-sm btn-ghost"
              :disabled="!enCours.instrumentee"
              @click="basculerActif(enCours, true)"
            >Réactiver</button>
          </template>
          <span class="flex-1" />
          <button type="button" class="btn btn-sm btn-ghost" @click="panneau = false">Annuler</button>
          <button type="submit" form="form-regle" class="btn btn-sm btn-primary" :disabled="enregistrement">
            <span v-if="enregistrement" class="loading loading-spinner loading-xs" />
            {{ enCours ? 'Enregistrer' : 'Ajouter au barème' }}
          </button>
        </div>
      </template>
    </AdminPanneau>
  </div>
</template>
