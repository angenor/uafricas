<script setup lang="ts">
/**
 * Back-office : badges, en grille d'insignes.
 *
 * Chaque carte montre le badge tel que le membre le voit, sa condition en
 * clair et le nombre de membres qui l'ont obtenu. Un clic ouvre le panneau :
 * modifier, attribuer ou retirer à un membre. La création passe par un
 * assistant en trois étapes (nom, condition, apparence).
 *
 * Le formulaire n'envoie que les paramètres du type de condition choisi : les
 * autres combinaisons sont refusées par le serveur et par le CHECK SQL.
 */
import { computed, ref, onMounted } from 'vue'
import {
  useAdminEngagement,
  type AdminBadge,
  type AdminCategorie,
  type AdminNiveau,
  type AdminRegle,
} from '~/composables/useAdminEngagement'

definePageMeta({ layout: 'admin', middleware: ['admin'] })
useHead({ title: 'Badges, Administration' })

const {
  listerBadges, creerBadge, modifierBadge, supprimerBadge, attribuerBadge, retirerBadge,
  listerCategories, listerNiveaux, listerRegles,
} = useAdminEngagement()

const badges = ref<AdminBadge[]>([])
const categories = ref<AdminCategorie[]>([])
const niveaux = ref<AdminNiveau[]>([])
const regles = ref<AdminRegle[]>([])
const chargement = ref(true)
const erreurChargement = ref('')
const message = ref('')

const rafraichir = async () => {
  chargement.value = true
  erreurChargement.value = ''
  try {
    ;[badges.value, categories.value, niveaux.value, regles.value] = await Promise.all([
      listerBadges(), listerCategories(), listerNiveaux(), listerRegles(),
    ])
  } catch {
    erreurChargement.value = 'Les badges n\'ont pas pu être chargés.'
  } finally {
    chargement.value = false
  }
}
onMounted(rafraichir)

const notifier = (m: string) => {
  message.value = m
  setTimeout(() => { if (message.value === m) message.value = '' }, 3500)
}
const messageErreur = (e: unknown) =>
  (e as { data?: { error?: string } })?.data?.error || 'L\'opération a échoué.'

const contexte = computed(() => ({ regles: regles.value, categories: categories.value, niveaux: niveaux.value }))
const condition = (b: Parameters<typeof phraseCondition>[0]) => phraseCondition(b, contexte.value)
const nombre = (n: number) => n.toLocaleString('fr-FR')

// ── Grille et filtres ───────────────────────────────────────────────────────

const recherche = ref('')
const filtre = ref<'tous' | 'automatiques' | 'manuels' | 'inactifs'>('tous')
const FILTRES = [
  { valeur: 'tous', libelle: 'Actifs' },
  { valeur: 'automatiques', libelle: 'Automatiques' },
  { valeur: 'manuels', libelle: 'Manuels' },
  { valeur: 'inactifs', libelle: 'Inactifs' },
] as const

const sansAccents = (s: string) => s.normalize('NFD').replace(/[̀-ͯ]/g, '').toLowerCase()

const affiches = computed(() => {
  const q = sansAccents(recherche.value.trim())
  return badges.value
    .filter(b => filtre.value === 'inactifs' ? !b.actif : b.actif)
    .filter(b => filtre.value === 'automatiques' ? !b.manuel : filtre.value === 'manuels' ? b.manuel : true)
    .filter(b => !q || sansAccents(`${b.libelle} ${b.description} ${b.code} ${condition(b)}`).includes(q))
    .sort((a, b) => a.ordre - b.ordre || a.libelle.localeCompare(b.libelle))
})

const compte = (f: typeof filtre.value) => badges.value.filter(b =>
  f === 'inactifs' ? !b.actif : b.actif && (f === 'automatiques' ? !b.manuel : f === 'manuels' ? b.manuel : true),
).length

// ── Formulaire commun (création et modification) ───────────────────────────

interface Formulaire {
  code: string
  libelle: string
  description: string
  couleur: string | null
  icone: string
  manuel: boolean
  type_condition: string
  parametre_action: string | null
  parametre_categorie_id: string | null
  parametre_niveau_code: string | null
  seuil: number | null
  ordre: number
  actif: boolean
}

const vierge = (): Formulaire => ({
  code: '', libelle: '', description: '', couleur: 'chocolat', icone: 'award',
  manuel: false, type_condition: 'actions_comptees',
  parametre_action: null, parametre_categorie_id: null, parametre_niveau_code: null, seuil: null,
  ordre: (badges.value.reduce((m, b) => Math.max(m, b.ordre), 0) || 0) + 1, actif: true,
})

const form = ref<Formulaire>(vierge())
const champs = computed<readonly string[]>(
  () => CONDITIONS_BADGE.find(c => c.valeur === form.value.type_condition)?.champs ?? [],
)

/** Les règles du barème, groupées par catégorie, pour choisir l'action comptée. */
const reglesParCategorie = computed(() => {
  const groupes = new Map<string, AdminRegle[]>()
  for (const r of regles.value) {
    const cle = r.categorie_libelle || 'Sans catégorie'
    if (!groupes.has(cle)) groupes.set(cle, [])
    groupes.get(cle)!.push(r)
  }
  return [...groupes.entries()].map(([libelle, liste]) => ({ libelle, liste }))
})

const regleChoisie = computed(() => regles.value.find(r => r.type_action === form.value.parametre_action))

/** Seuls les paramètres du type retenu partent : les autres sont effacés. */
const corps = (f: Formulaire) => {
  const c = f.manuel ? [] : champs.value
  return {
    libelle: f.libelle.trim(),
    description: f.description.trim(),
    couleur: f.couleur || null,
    icone: f.icone.trim() || null,
    manuel: f.manuel,
    type_condition: f.manuel ? null : f.type_condition,
    parametre_action: c.includes('action') ? f.parametre_action || null : null,
    parametre_categorie_id: c.includes('categorie') ? f.parametre_categorie_id || null : null,
    parametre_niveau_code: c.includes('niveau') ? f.parametre_niveau_code || null : null,
    seuil: c.includes('seuil') ? (f.seuil == null || (f.seuil as unknown) === '' ? null : Number(f.seuil)) : null,
    ordre: Number(f.ordre) || 0,
    actif: f.actif,
  }
}

/** Ce qui manque pour que la condition soit complète, dit en clair. */
const manqueCondition = computed(() => {
  const f = form.value
  if (f.manuel) return null
  if (champs.value.includes('action') && !f.parametre_action) return 'Choisissez l\'action à compter.'
  if (champs.value.includes('categorie') && !f.parametre_categorie_id) return 'Choisissez la catégorie.'
  if (champs.value.includes('niveau') && !f.parametre_niveau_code) return 'Choisissez le statut.'
  if (champs.value.includes('seuil') && !(Number(f.seuil) > 0)) return 'Indiquez un nombre supérieur à zéro.'
  return null
})

// ── Panneau : lire, modifier, attribuer ─────────────────────────────────────

const panneau = ref(false)
const enCours = ref<AdminBadge | null>(null)
const erreurPanneau = ref('')
const enregistrement = ref(false)

const ouvrir = (b: AdminBadge) => {
  enCours.value = b
  form.value = {
    code: b.code,
    libelle: b.libelle,
    description: b.description,
    couleur: b.couleur,
    icone: b.icone ?? '',
    manuel: b.manuel,
    type_condition: b.type_condition ?? 'actions_comptees',
    parametre_action: b.parametre_action,
    parametre_categorie_id: b.parametre_categorie_id,
    parametre_niveau_code: b.parametre_niveau_code,
    seuil: b.seuil,
    ordre: b.ordre,
    actif: b.actif,
  }
  attribution.value = { utilisateur_id: '', motif: '' }
  erreurPanneau.value = ''
  panneau.value = true
}

const enregistrer = async () => {
  if (!enCours.value) return
  const f = form.value
  if (!f.libelle.trim() || !f.description.trim()) { erreurPanneau.value = 'Le nom et le texte lu par le membre sont obligatoires.'; return }
  if (manqueCondition.value) { erreurPanneau.value = manqueCondition.value; return }
  enregistrement.value = true
  erreurPanneau.value = ''
  try {
    await modifierBadge(enCours.value.id, corps(f))
    notifier(`« ${f.libelle.trim()} » enregistré.`)
    panneau.value = false
    await rafraichir()
  } catch (e) {
    erreurPanneau.value = messageErreur(e)
  } finally {
    enregistrement.value = false
  }
}

const basculerActif = async (b: AdminBadge) => {
  try {
    await modifierBadge(b.id, { actif: !b.actif })
    notifier(b.actif
      ? `« ${b.libelle} » désactivé : il quitte le catalogue, ceux qui l'ont le gardent.`
      : `« ${b.libelle} » réactivé.`)
    panneau.value = false
    await rafraichir()
  } catch (e) {
    erreurPanneau.value = messageErreur(e)
  }
}

const supprimer = async (b: AdminBadge) => {
  if (!confirm(`Supprimer définitivement « ${b.libelle} » ? Personne ne l'a obtenu.`)) return
  try {
    await supprimerBadge(b.id)
    notifier(`« ${b.libelle} » supprimé.`)
    panneau.value = false
    await rafraichir()
  } catch (e) {
    erreurPanneau.value = messageErreur(e)
  }
}

// Attribution et retrait manuels
const attribution = ref({ utilisateur_id: '', motif: '' })
const membreChoisi = ref<{ nom?: string, prenom?: string } | null>(null)
const nomMembre = computed(() => [membreChoisi.value?.prenom, membreChoisi.value?.nom].filter(Boolean).join(' ') || 'ce membre')

const attribuer = async () => {
  const b = enCours.value
  if (!b || !attribution.value.utilisateur_id) { erreurPanneau.value = 'Choisissez un membre.'; return }
  try {
    const attribue = await attribuerBadge(b.id, attribution.value.utilisateur_id, attribution.value.motif.trim())
    notifier(attribue
      ? `« ${b.libelle} » attribué à ${nomMembre.value}, qui en est notifié.`
      : `${nomMembre.value} avait déjà « ${b.libelle} » : rien n'a changé.`)
    attribution.value = { utilisateur_id: '', motif: '' }
    await rafraichir()
    enCours.value = badges.value.find(x => x.id === b.id) ?? null
  } catch (e) {
    erreurPanneau.value = messageErreur(e)
  }
}

const retirer = async () => {
  const b = enCours.value
  if (!b || !attribution.value.utilisateur_id) { erreurPanneau.value = 'Choisissez un membre.'; return }
  if (!confirm(`Retirer « ${b.libelle} » à ${nomMembre.value} ? Le membre n'est pas prévenu ; le retrait est tracé dans l'audit.`)) return
  try {
    await retirerBadge(b.id, attribution.value.utilisateur_id)
    notifier(`« ${b.libelle} » retiré à ${nomMembre.value}.`)
    attribution.value = { utilisateur_id: '', motif: '' }
    await rafraichir()
    enCours.value = badges.value.find(x => x.id === b.id) ?? null
  } catch (e) {
    erreurPanneau.value = messageErreur(e)
  }
}

// ── Assistant de création, trois étapes ─────────────────────────────────────

const assistant = ref<HTMLDialogElement | null>(null)
const etape = ref(1)
const ETAPES = ['Nom', 'Condition', 'Apparence']
const codeTouche = ref(false)
const erreurAssistant = ref('')

const nouveau = () => {
  enCours.value = null
  form.value = vierge()
  etape.value = 1
  codeTouche.value = false
  erreurAssistant.value = ''
  assistant.value?.showModal()
}

/** Le code suit le nom tant qu'on ne l'a pas modifié soi-même. */
const surNom = () => {
  if (!codeTouche.value) form.value.code = codeDepuisLibelle(form.value.libelle)
}

const etapeValide = computed(() => {
  const f = form.value
  if (etape.value === 1) {
    if (!f.libelle.trim()) return 'Donnez un nom au badge.'
    if (!/^[a-z0-9_]{2,50}$/.test(f.code)) return 'Le code ne prend que des minuscules, chiffres et « _ ».'
    if (badges.value.some(b => b.code === f.code)) return 'Ce code existe déjà.'
    if (!f.description.trim()) return 'Écrivez le texte lu par le membre.'
  }
  if (etape.value === 2) return manqueCondition.value
  return null
})

const suivant = () => {
  erreurAssistant.value = etapeValide.value ?? ''
  if (!erreurAssistant.value) etape.value++
}

const creer = async () => {
  enregistrement.value = true
  erreurAssistant.value = ''
  try {
    await creerBadge({ code: form.value.code, ...corps(form.value) })
    assistant.value?.close()
    notifier(`« ${form.value.libelle.trim()} » créé.`)
    await rafraichir()
  } catch (e) {
    erreurAssistant.value = messageErreur(e)
  } finally {
    enregistrement.value = false
  }
}

const ICONES_PROPOSEES = ['award', 'medal', 'trophy', 'star', 'crown', 'feather', 'seedling', 'landmark', 'bullhorn', 'share-nodes', 'compass', 'earth-africa', 'book-open', 'palette', 'fire', 'gamepad']
</script>

<template>
  <div class="space-y-5 p-6">
    <div class="flex flex-wrap items-start justify-between gap-3">
      <div>
        <h1 class="text-2xl font-bold">Badges</h1>
        <p class="text-sm text-base-content/70">
          Tels que les membres les voient. Un badge désactivé quitte le catalogue, ceux qui l'ont obtenu le gardent.
        </p>
      </div>
      <div class="flex gap-2">
        <NuxtLink to="/admin/engagement/regles" class="btn btn-sm btn-ghost">Barème</NuxtLink>
        <button class="btn btn-sm btn-primary" @click="nouveau">
          <font-awesome-icon icon="fa-solid fa-plus" /> Nouveau badge
        </button>
      </div>
    </div>

    <div v-if="message" role="status" class="alert alert-success py-2 text-sm">{{ message }}</div>

    <div class="flex flex-wrap items-center gap-3">
      <label class="input input-sm input-bordered flex w-72 items-center gap-2">
        <font-awesome-icon icon="fa-solid fa-magnifying-glass" class="text-base-content/50" />
        <input v-model="recherche" type="search" class="grow" placeholder="Nom, condition…" aria-label="Chercher un badge">
      </label>
      <div role="tablist" class="join">
        <button
          v-for="f in FILTRES"
          :key="f.valeur"
          role="tab"
          type="button"
          class="btn join-item btn-sm"
          :class="filtre === f.valeur ? 'btn-neutral' : 'btn-ghost border-base-300'"
          :aria-selected="filtre === f.valeur"
          @click="filtre = f.valeur"
        >
          {{ f.libelle }} <span class="tabular-nums opacity-70">{{ compte(f.valeur) }}</span>
        </button>
      </div>
    </div>

    <div v-if="chargement" class="grid grid-cols-1 gap-3 sm:grid-cols-2 xl:grid-cols-3" aria-busy="true">
      <div v-for="n in 6" :key="n" class="skeleton h-32" />
    </div>

    <div v-else-if="erreurChargement" class="alert alert-error py-2 text-sm">
      {{ erreurChargement }}
      <button class="btn btn-xs" @click="rafraichir">Réessayer</button>
    </div>

    <p v-else-if="!affiches.length" class="rounded-box border border-dashed border-base-300 p-8 text-center text-sm text-base-content/70">
      Aucun badge ne correspond. Changez de filtre ou effacez la recherche.
    </p>

    <ul v-else class="grid grid-cols-1 gap-3 sm:grid-cols-2 xl:grid-cols-3">
      <li v-for="b in affiches" :key="b.id">
        <button
          type="button"
          class="flex h-full w-full flex-col gap-3 rounded-box border border-base-300 bg-base-100 p-3 text-start hover:border-primary focus-visible:border-primary focus-visible:outline-none"
          :class="{ 'opacity-60': !b.actif }"
          @click="ouvrir(b)"
        >
          <EngagementBadgeSucces :libelle="b.libelle" :description="b.description" :couleur="b.couleur" :icone="b.icone" taille="sm" class="w-full" />
          <span class="mt-auto flex items-end justify-between gap-2 text-xs">
            <span class="text-base-content/80">{{ condition(b) }}</span>
            <span class="shrink-0 text-base-content/60 tabular-nums">
              {{ nombre(b.nombre_detenteurs) }} membre{{ b.nombre_detenteurs > 1 ? 's' : '' }}
            </span>
          </span>
        </button>
      </li>
    </ul>

    <!-- ─── Panneau : modifier, attribuer ─── -->
    <AdminPanneau
      :ouvert="panneau"
      :titre="enCours?.libelle ?? ''"
      :sous-titre="enCours ? `Code : ${enCours.code} · obtenu par ${nombre(enCours.nombre_detenteurs)} membre${enCours.nombre_detenteurs > 1 ? 's' : ''}` : ''"
      largeur="lg"
      @fermer="panneau = false"
    >
      <div v-if="enCours" class="space-y-6">
        <div v-if="erreurPanneau" role="alert" class="alert alert-error py-2 text-sm">{{ erreurPanneau }}</div>
        <div v-if="message" role="status" class="alert alert-success py-2 text-sm">{{ message }}</div>

        <EngagementBadgeSucces :libelle="form.libelle || 'Nom du badge'" :description="form.description" :couleur="form.couleur" :icone="form.icone" />

        <form id="form-badge" class="space-y-4" @submit.prevent="enregistrer">
          <div class="grid grid-cols-1 gap-3 sm:grid-cols-[1fr_6rem]">
            <label class="flex flex-col gap-1">
              <span class="text-sm font-semibold">Nom</span>
              <input v-model="form.libelle" class="input input-sm input-bordered">
            </label>
            <label class="flex flex-col gap-1">
              <span class="text-sm font-semibold">Ordre</span>
              <input v-model.number="form.ordre" type="number" class="input input-sm input-bordered tabular-nums">
            </label>
          </div>
          <label class="flex flex-col gap-1">
            <span class="text-sm font-semibold">Texte lu par le membre</span>
            <textarea v-model="form.description" rows="2" class="textarea textarea-bordered text-sm" />
            <span class="text-xs text-base-content/60">Dites la condition en clair : « 10 contributions validées ».</span>
          </label>

          <AdminBadgeCondition
            v-model="form"
            :champs="champs"
            :regles-par-categorie="reglesParCategorie"
            :regle-choisie="regleChoisie"
            :categories="categories"
            :niveaux="niveaux"
            :resume="condition(form)"
            :avertissement="enCours.nombre_detenteurs > 0 ? 'Changer la condition ne retire le badge à personne.' : null"
          />

          <AdminBadgeApparence v-model="form" :icones="ICONES_PROPOSEES" />
        </form>

        <section class="space-y-2 rounded-box bg-base-200 p-3">
          <h3 class="text-sm font-semibold">Attribuer ou retirer à un membre</h3>
          <div class="flex flex-wrap items-end gap-2">
            <AdminSelecteurMembre v-model="attribution.utilisateur_id" libelle="Membre" @choisi="(m: any) => membreChoisi = m" />
            <input v-model="attribution.motif" class="input input-sm input-bordered min-w-40 flex-1" placeholder="Motif (gardé dans l'audit)" aria-label="Motif">
          </div>
          <div class="flex gap-2">
            <button type="button" class="btn btn-sm btn-outline" :disabled="!attribution.utilisateur_id" @click="attribuer">Attribuer</button>
            <button type="button" class="btn btn-sm btn-ghost text-error" :disabled="!attribution.utilisateur_id" @click="retirer">Retirer</button>
          </div>
          <p class="text-xs text-base-content/60">Le membre est notifié d'une attribution, pas d'un retrait.</p>
        </section>
      </div>

      <template #pied>
        <div v-if="enCours" class="flex w-full flex-wrap items-center gap-2">
          <button
            v-if="enCours.nombre_detenteurs === 0"
            type="button"
            class="btn btn-sm btn-ghost text-error"
            @click="supprimer(enCours)"
          >Supprimer</button>
          <button type="button" class="btn btn-sm btn-ghost" @click="basculerActif(enCours)">
            {{ enCours.actif ? 'Désactiver' : 'Réactiver' }}
          </button>
          <span class="flex-1" />
          <button type="button" class="btn btn-sm btn-ghost" @click="panneau = false">Annuler</button>
          <button type="submit" form="form-badge" class="btn btn-sm btn-primary" :disabled="enregistrement">Enregistrer</button>
        </div>
      </template>
    </AdminPanneau>

    <!-- ─── Assistant de création ─── -->
    <dialog ref="assistant" class="modal" aria-labelledby="titre-assistant">
      <div class="modal-box max-w-xl">
        <h2 id="titre-assistant" class="text-lg font-bold">Nouveau badge</h2>
        <ol class="steps mt-3 w-full text-xs">
          <li v-for="(e, i) in ETAPES" :key="e" class="step" :class="{ 'step-primary': etape > i }">{{ e }}</li>
        </ol>

        <div class="mt-5 space-y-4">
          <template v-if="etape === 1">
            <label class="flex flex-col gap-1">
              <span class="text-sm font-semibold">Nom</span>
              <input v-model="form.libelle" class="input input-bordered" placeholder="ex. Mentor confirmé" autofocus @input="surNom">
            </label>
            <label class="flex flex-col gap-1">
              <span class="text-sm font-semibold">Texte lu par le membre</span>
              <textarea v-model="form.description" rows="2" class="textarea textarea-bordered" placeholder="ex. 10 contributions validées par l'équipe." />
            </label>
            <label class="flex flex-col gap-1">
              <span class="text-xs">Code technique (définitif)</span>
              <input v-model="form.code" class="input input-sm input-bordered font-mono" @input="codeTouche = true">
            </label>
          </template>

          <AdminBadgeCondition
            v-else-if="etape === 2"
            v-model="form"
            :champs="champs"
            :regles-par-categorie="reglesParCategorie"
            :regle-choisie="regleChoisie"
            :categories="categories"
            :niveaux="niveaux"
            :resume="condition(form)"
          />

          <template v-else>
            <AdminBadgeApparence v-model="form" :icones="ICONES_PROPOSEES" />
            <div>
              <p class="mb-1 text-xs font-semibold uppercase tracking-wide text-base-content/60">Aperçu</p>
              <EngagementBadgeSucces :libelle="form.libelle" :description="form.description" :couleur="form.couleur" :icone="form.icone" />
              <p class="mt-2 text-sm text-base-content/80">{{ condition(form) }}</p>
            </div>
          </template>

          <p v-if="erreurAssistant" role="alert" class="text-sm text-error">{{ erreurAssistant }}</p>
        </div>

        <div class="modal-action">
          <button type="button" class="btn btn-sm btn-ghost" @click="assistant?.close()">Annuler</button>
          <button v-if="etape > 1" type="button" class="btn btn-sm btn-ghost" @click="etape--; erreurAssistant = ''">Retour</button>
          <button v-if="etape < 3" type="button" class="btn btn-sm btn-primary" @click="suivant">Suivant</button>
          <button v-else type="button" class="btn btn-sm btn-primary" :disabled="enregistrement" @click="creer">Créer le badge</button>
        </div>
      </div>
      <form method="dialog" class="modal-backdrop"><button>Fermer</button></form>
    </dialog>
  </div>
</template>
