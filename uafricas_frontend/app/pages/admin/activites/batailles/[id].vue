<script setup lang="ts">
/**
 * Fiche d'une bataille photo (feature 016) : métadonnées, cycle de vie, file
 * d'attente des photos et suivi des manches. Seules les photos qui n'ont pas
 * encore concouru se réordonnent ; une photo retirée en pleine manche annule
 * celle-ci côté serveur.
 */
import {
  CLASSES_ETAT_BATAILLE,
  LIBELLES_ETAT_BATAILLE,
  LIBELLES_TYPE_SOURCE,
  libelleIssue,
  messageErreurBataille,
  type BatailleAdminAPI,
  type BatailleForm,
  type PhotoBatailleAPI,
  type SourcePhotoAPI,
  type SuiviBatailleAPI,
  type TypeSourcePhoto,
} from '~/composables/useAdminBatailles'
import { PROJETS_AFRICANS, libelleProjet } from '~/utils/projetsAfricans'

definePageMeta({ layout: 'admin', middleware: ['admin'] })

const route = useRoute()
const id = computed(() => String(route.params.id))

const api = useAdminBatailles()

const vue = ref<BatailleAdminAPI | null>(null)
const suivi = ref<SuiviBatailleAPI | null>(null)
const form = ref<BatailleForm>({ titre: '', question: '', duree_manche_heures: 24, projet_servi: null })
const chargement = ref(true)
const enCours = ref(false)
const erreur = ref('')
const message = ref('')

const bataille = computed(() => vue.value?.bataille ?? null)
const photos = computed(() => [...(vue.value?.photos ?? [])].sort((a, b) => a.rang - b.rang))
const reordonnables = computed(() => photos.value.filter(p => !p.a_concouru))
const presentables = computed(() => photos.value.filter(p => p.presentable).length)
const photoParId = (pid: string | null | undefined) => photos.value.find(p => p.id === pid) ?? null

const notifier = (texte: string) => {
  message.value = texte
  setTimeout(() => { if (message.value === texte) message.value = '' }, 5000)
}

const remplir = (v: BatailleAdminAPI | null) => {
  if (!v) return
  vue.value = v
  form.value = {
    titre: v.bataille.titre,
    question: v.bataille.question,
    duree_manche_heures: v.bataille.duree_manche_heures,
    projet_servi: v.bataille.projet_servi,
  }
}

const chargerSuivi = async () => {
  try {
    suivi.value = await api.suivi(id.value)
  }
  catch {
    suivi.value = null
  }
}

/** Exécute une mutation qui renvoie la vue d'administration, puis rafraîchit le suivi. */
const executer = async (action: () => Promise<BatailleAdminAPI | null>, succes: string, defaut?: string) => {
  enCours.value = true
  erreur.value = ''
  try {
    remplir(await action())
    notifier(succes)
    await chargerSuivi()
    return true
  }
  catch (e) {
    erreur.value = messageErreurBataille(e, defaut)
    return false
  }
  finally {
    enCours.value = false
  }
}

// ── Métadonnées & cycle de vie ──────────────────────────
const enregistrer = () => executer(
  () => api.modifier(id.value, {
    ...form.value,
    duree_manche_heures: form.value.duree_manche_heures || null,
    projet_servi: form.value.projet_servi || null,
  }),
  'Bataille enregistrée. Une nouvelle durée prend effet à la manche suivante.',
  'La bataille n\'a pas pu être enregistrée.',
)

const publier = () => {
  if (!confirm('Publier cette bataille ? Sa première manche s\'ouvrira dans le fil.')) return
  executer(() => api.publier(id.value), 'Bataille publiée.')
}
const suspendre = () => {
  if (!confirm('Suspendre cette bataille ? Elle disparaît du fil jusqu\'à sa reprise.')) return
  executer(() => api.suspendre(id.value), 'Bataille suspendue.')
}
const reprendre = () => executer(() => api.reprendre(id.value), 'Bataille reprise.')

const supprimerBataille = async () => {
  if (!confirm('Supprimer cette bataille ? Elle disparaîtra du fil et du back-office.')) return
  try {
    await api.supprimer(id.value)
    await navigateTo('/admin/activites/batailles')
  }
  catch (e) {
    erreur.value = messageErreurBataille(e)
  }
}

// ── File d'attente ──────────────────────────────────────
const deplacer = (photo: PhotoBatailleAPI, sens: -1 | 1) => {
  const ids = reordonnables.value.map(p => p.id)
  const i = ids.indexOf(photo.id)
  const j = i + sens
  if (i < 0 || j < 0 || j >= ids.length) return
  ;[ids[i], ids[j]] = [ids[j]!, ids[i]!]
  executer(() => api.reordonner(id.value, ids), 'Ordre de passage enregistré.')
}

const retirer = (photo: PhotoBatailleAPI) => {
  const enManche = vue.value?.manche && !vue.value.manche.close_at
    && [vue.value.manche.tenant_id, vue.value.manche.challenger_id].includes(photo.id)
  const texte = enManche
    ? `Retirer « ${photo.libelle} » ? Elle est dans la manche ouverte : celle-ci sera annulée.`
    : `Retirer « ${photo.libelle} » de la bataille ?`
  if (!confirm(texte)) return
  executer(() => api.retirerPhoto(id.value, photo.id), 'Photo retirée.')
}

// ── Ajout d'une photo ───────────────────────────────────
const ongletAjout = ref<'fiche' | 'depot'>('fiche')
const typeSource = ref<TypeSourcePhoto>('recette_culinaire')
const rechercheSource = ref('')
const resultats = ref<SourcePhotoAPI[]>([])
const rechercheEnCours = ref(false)
const sourceChoisie = ref<SourcePhotoAPI | null>(null)
const libelleSource = ref('')

const chercherSources = async () => {
  rechercheEnCours.value = true
  try {
    resultats.value = await api.sources(typeSource.value, rechercheSource.value.trim() || undefined)
  }
  catch (e) {
    erreur.value = messageErreurBataille(e, 'La recherche de fiches a échoué.')
    resultats.value = []
  }
  finally {
    rechercheEnCours.value = false
  }
}

let minuterie: ReturnType<typeof setTimeout> | null = null
watch(rechercheSource, () => {
  if (minuterie) clearTimeout(minuterie)
  minuterie = setTimeout(chercherSources, 300)
})
watch(typeSource, () => { sourceChoisie.value = null; chercherSources() })

const choisirSource = (s: SourcePhotoAPI) => {
  sourceChoisie.value = s
  libelleSource.value = s.libelle.slice(0, 80)
}

const ajouterDepuisFiche = async () => {
  const s = sourceChoisie.value
  if (!s || !libelleSource.value.trim()) return
  const ok = await executer(
    () => api.ajouterPhotoSource(id.value, { type_source: s.type_source, source_id: s.source_id, libelle: libelleSource.value.trim() }),
    'Photo ajoutée en fin de file.',
    'La photo n\'a pas pu être ajoutée.',
  )
  if (ok) { sourceChoisie.value = null; libelleSource.value = '' }
}

const fichier = ref<File | null>(null)
const libelleDepot = ref('')
const champFichier = ref<HTMLInputElement | null>(null)
const choisirFichier = (e: Event) => {
  fichier.value = (e.target as HTMLInputElement).files?.[0] ?? null
}

const deposer = async () => {
  if (!fichier.value || !libelleDepot.value.trim()) return
  const f = fichier.value
  const ok = await executer(
    () => api.deposerPhoto(id.value, f, libelleDepot.value.trim()),
    'Photo déposée en fin de file.',
    'Le dépôt a échoué.',
  )
  if (ok) {
    fichier.value = null
    libelleDepot.value = ''
    if (champFichier.value) champFichier.value.value = ''
  }
}

// ── Affichage ───────────────────────────────────────────
const dateLisible = (iso: string | null | undefined) =>
  iso ? new Date(iso).toLocaleString('fr-FR', { day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit' }) : '—'

const mancheOuverte = computed(() => {
  const m = suivi.value?.manche ?? vue.value?.manche ?? null
  return m && !m.close_at ? m : null
})

onMounted(async () => {
  try {
    remplir(await api.obtenir(id.value))
    await Promise.all([chargerSuivi(), chercherSources()])
  }
  catch (e) {
    erreur.value = messageErreurBataille(e, 'Bataille introuvable.')
  }
  finally {
    chargement.value = false
  }
})
</script>

<template>
  <div>
    <AdminPageHeader
      :titre="bataille?.titre ?? 'Bataille photo'"
      :sous-titre="bataille ? bataille.question : 'Qui l\'emporte ?'"
    >
      <template #actions>
        <NuxtLink to="/admin/activites/batailles" class="btn btn-ghost btn-sm">Retour à la liste</NuxtLink>
      </template>
    </AdminPageHeader>

    <div v-if="message" class="alert alert-success mb-4 text-sm">{{ message }}</div>
    <div v-if="erreur" class="alert alert-error mb-4 text-sm" role="alert">{{ erreur }}</div>
    <div v-if="chargement" class="skeleton h-64 w-full" />

    <template v-else-if="bataille">
      <!-- Cycle de vie -->
      <div class="card mb-6 bg-base-100 shadow-sm">
        <div class="card-body flex-row flex-wrap items-center gap-3">
          <span class="badge" :class="CLASSES_ETAT_BATAILLE[bataille.etat]">{{ LIBELLES_ETAT_BATAILLE[bataille.etat] }}</span>
          <span class="text-sm text-base-content/70">
            {{ photos.length }} photo{{ photos.length > 1 ? 's' : '' }} en file · {{ presentables }} présentable{{ presentables > 1 ? 's' : '' }}
          </span>
          <span v-if="bataille.terminee_at" class="text-sm text-base-content/70">Terminée le {{ dateLisible(bataille.terminee_at) }}</span>
          <div class="ml-auto flex flex-wrap gap-2">
            <button v-if="bataille.etat === 'brouillon'" type="button" class="btn btn-success btn-sm" :disabled="enCours" @click="publier">Publier</button>
            <button v-if="bataille.etat === 'publiee'" type="button" class="btn btn-warning btn-sm" :disabled="enCours" @click="suspendre">Suspendre</button>
            <button v-if="bataille.etat === 'suspendue'" type="button" class="btn btn-success btn-sm" :disabled="enCours" @click="reprendre">Reprendre</button>
            <button type="button" class="btn btn-outline btn-error btn-sm" :disabled="enCours" @click="supprimerBataille">Supprimer</button>
          </div>
        </div>
      </div>

      <!-- Métadonnées -->
      <form class="card mb-6 bg-base-100 shadow-sm" @submit.prevent="enregistrer">
        <div class="card-body gap-4">
          <h2 class="card-title text-base">Fiche</h2>
          <div class="grid gap-4 md:grid-cols-2">
            <label class="flex flex-col">
              <span class="label-text mb-1 font-medium">Titre *</span>
              <input v-model="form.titre" type="text" maxlength="120" required class="input input-bordered input-sm w-full">
            </label>
            <label class="flex flex-col">
              <span class="label-text mb-1 font-medium">Question posée *</span>
              <input v-model="form.question" type="text" maxlength="160" required class="input input-bordered input-sm w-full">
            </label>
            <label class="flex flex-col">
              <span class="label-text mb-1 font-medium">Durée d'une manche (heures)</span>
              <input v-model.number="form.duree_manche_heures" type="number" min="6" max="72" class="input input-bordered input-sm w-full">
              <span class="mt-1 text-xs text-base-content/60">De 6 à 72 heures ; prend effet à la manche suivante.</span>
            </label>
            <label class="flex flex-col">
              <span class="label-text mb-1 font-medium">Projet servi</span>
              <select v-model="form.projet_servi" class="select select-bordered select-sm w-full">
                <option :value="null">Aucun</option>
                <option v-for="p in PROJETS_AFRICANS" :key="p.numero" :value="p.numero">{{ p.numero }}. {{ p.libelle }}</option>
              </select>
            </label>
          </div>
          <div class="flex justify-end">
            <button type="submit" class="btn btn-primary btn-sm" :disabled="enCours">Enregistrer</button>
          </div>
        </div>
      </form>

      <div class="grid gap-6 xl:grid-cols-[minmax(0,3fr)_minmax(0,2fr)]">
        <!-- File d'attente -->
        <section class="card bg-base-100 shadow-sm">
          <div class="card-body gap-3">
            <h2 class="card-title text-base">File d'attente</h2>
            <p class="text-xs text-base-content/60">
              Les photos passent dans l'ordre de la file. Seules celles qui n'ont pas encore concouru peuvent changer de place.
            </p>
            <p v-if="!photos.length" class="py-6 text-center text-sm text-base-content/60">Aucune photo. Ajoutez-en au moins deux pour publier.</p>
            <ul v-else class="flex flex-col divide-y divide-base-200">
              <li v-for="p in photos" :key="p.id" class="flex items-center gap-3 py-2">
                <span class="w-6 text-right text-sm text-base-content/50">{{ p.rang }}</span>
                <img :src="urlMedia(p.vignette_url) ?? undefined" :alt="p.libelle" class="size-14 shrink-0 rounded object-cover">
                <div class="min-w-0 flex-1">
                  <div class="truncate font-medium">{{ p.libelle }}</div>
                  <div class="flex flex-wrap items-center gap-1 text-xs text-base-content/60">
                    <span v-if="p.type_source">{{ LIBELLES_TYPE_SOURCE[p.type_source] }}</span>
                    <span v-else>Dépôt</span>
                    <span>· Elo {{ Math.round(p.elo) }}</span>
                    <span>· {{ p.manches_gagnees }}/{{ p.manches_jouees }} manches</span>
                    <span v-if="p.serie">· série {{ p.serie }}</span>
                    <span v-if="p.a_concouru" class="badge badge-ghost badge-xs">a concouru</span>
                    <span v-if="!p.presentable" class="badge badge-error badge-xs">non présentable</span>
                    <span v-if="bataille.champion_id === p.id" class="badge badge-warning badge-xs">champion</span>
                  </div>
                </div>
                <div class="flex shrink-0 items-center gap-1">
                  <template v-if="!p.a_concouru">
                    <button
                      type="button"
                      class="btn btn-ghost btn-xs"
                      :disabled="enCours || reordonnables[0]?.id === p.id"
                      aria-label="Monter"
                      @click="deplacer(p, -1)"
                    >
                      <font-awesome-icon icon="arrow-up" />
                    </button>
                    <button
                      type="button"
                      class="btn btn-ghost btn-xs"
                      :disabled="enCours || reordonnables[reordonnables.length - 1]?.id === p.id"
                      aria-label="Descendre"
                      @click="deplacer(p, 1)"
                    >
                      <font-awesome-icon icon="arrow-down" />
                    </button>
                  </template>
                  <button type="button" class="btn btn-ghost btn-xs text-error" :disabled="enCours" @click="retirer(p)">Retirer</button>
                </div>
              </li>
            </ul>
          </div>
        </section>

        <!-- Ajout d'une photo -->
        <section class="card bg-base-100 shadow-sm">
          <div class="card-body gap-3">
            <h2 class="card-title text-base">Ajouter une photo</h2>
            <div role="tablist" class="tabs tabs-bordered">
              <button type="button" role="tab" class="tab" :class="ongletAjout === 'fiche' && 'tab-active'" @click="ongletAjout = 'fiche'">Depuis une fiche</button>
              <button type="button" role="tab" class="tab" :class="ongletAjout === 'depot' && 'tab-active'" @click="ongletAjout = 'depot'">Déposer</button>
            </div>

            <template v-if="ongletAjout === 'fiche'">
              <div class="flex flex-wrap gap-2">
                <select v-model="typeSource" class="select select-bordered select-sm" aria-label="Type de fiche">
                  <option v-for="(libelle, code) in LIBELLES_TYPE_SOURCE" :key="code" :value="code">{{ libelle }}</option>
                </select>
                <input v-model="rechercheSource" type="search" class="input input-bordered input-sm min-w-0 flex-1" placeholder="Nom ou pays…" aria-label="Rechercher une fiche">
              </div>

              <div v-if="sourceChoisie" class="flex flex-col gap-2 rounded-lg bg-base-200 p-3">
                <div class="flex items-center gap-3">
                  <img :src="urlMedia(sourceChoisie.image_url) ?? undefined" alt="" class="size-14 rounded object-cover">
                  <div class="min-w-0 text-sm">
                    <div class="truncate font-medium">{{ sourceChoisie.libelle }}</div>
                    <div v-if="sourceChoisie.pays" class="text-xs text-base-content/60">{{ sourceChoisie.pays }}</div>
                  </div>
                </div>
                <label class="flex flex-col">
                  <span class="label-text mb-1 font-medium">Libellé affiché *</span>
                  <input v-model="libelleSource" type="text" maxlength="80" class="input input-bordered input-sm w-full">
                  <span class="mt-1 text-xs text-base-content/60">{{ libelleSource.length }}/80</span>
                </label>
                <div class="flex justify-end gap-2">
                  <button type="button" class="btn btn-ghost btn-sm" @click="sourceChoisie = null">Annuler</button>
                  <button type="button" class="btn btn-primary btn-sm" :disabled="enCours || !libelleSource.trim()" @click="ajouterDepuisFiche">Ajouter à la file</button>
                </div>
              </div>

              <div v-if="rechercheEnCours" class="skeleton h-32 w-full" />
              <p v-else-if="!resultats.length" class="py-4 text-center text-sm text-base-content/60">Aucune fiche avec une image.</p>
              <div v-else class="grid max-h-96 grid-cols-2 gap-2 overflow-y-auto sm:grid-cols-3">
                <button
                  v-for="s in resultats"
                  :key="s.source_id"
                  type="button"
                  class="flex flex-col overflow-hidden rounded-lg border text-left transition hover:border-primary"
                  :class="sourceChoisie?.source_id === s.source_id ? 'border-primary ring-2 ring-primary' : 'border-base-300'"
                  @click="choisirSource(s)"
                >
                  <img :src="urlMedia(s.image_url) ?? undefined" :alt="s.libelle" class="h-24 w-full object-cover">
                  <span class="truncate px-2 pt-1 text-xs font-medium">{{ s.libelle }}</span>
                  <span class="truncate px-2 pb-1 text-xs text-base-content/60">{{ s.pays ?? '—' }}</span>
                </button>
              </div>
            </template>

            <form v-else class="flex flex-col gap-3" @submit.prevent="deposer">
              <label class="flex flex-col">
                <span class="label-text mb-1 font-medium">Fichier (JPEG, PNG ou WebP) *</span>
                <input
                  ref="champFichier"
                  type="file"
                  accept="image/jpeg,image/png,image/webp"
                  class="file-input file-input-bordered file-input-sm w-full"
                  @change="choisirFichier"
                >
              </label>
              <label class="flex flex-col">
                <span class="label-text mb-1 font-medium">Libellé affiché *</span>
                <input v-model="libelleDepot" type="text" maxlength="80" class="input input-bordered input-sm w-full">
                <span class="mt-1 text-xs text-base-content/60">{{ libelleDepot.length }}/80</span>
              </label>
              <div class="flex justify-end">
                <button type="submit" class="btn btn-primary btn-sm" :disabled="enCours || !fichier || !libelleDepot.trim()">Déposer</button>
              </div>
            </form>
          </div>
        </section>
      </div>

      <!-- Suivi -->
      <section class="card mt-6 bg-base-100 shadow-sm">
        <div class="card-body gap-4">
          <div class="flex items-center">
            <h2 class="card-title text-base">Suivi</h2>
            <button type="button" class="btn btn-ghost btn-xs ml-auto" @click="chargerSuivi">Actualiser</button>
          </div>

          <div v-if="mancheOuverte" class="rounded-lg bg-base-200 p-4">
            <div class="mb-3 text-sm font-medium">
              Manche {{ mancheOuverte.numero }} · échéance {{ dateLisible(mancheOuverte.echeance_at) }}
            </div>
            <div class="grid grid-cols-[1fr_auto_1fr] items-center gap-3">
              <div class="flex items-center gap-2">
                <img v-if="photoParId(mancheOuverte.tenant_id)" :src="urlMedia(photoParId(mancheOuverte.tenant_id)!.vignette_url) ?? undefined" alt="" class="size-12 rounded object-cover">
                <div class="min-w-0 text-sm">
                  <div class="text-xs text-base-content/60">Tenant</div>
                  <div class="truncate font-medium">{{ photoParId(mancheOuverte.tenant_id)?.libelle ?? 'Photo retirée' }}</div>
                </div>
              </div>
              <span class="text-sm font-bold text-base-content/50">contre</span>
              <div class="flex items-center justify-end gap-2 text-right">
                <div class="min-w-0 text-sm">
                  <div class="text-xs text-base-content/60">Challenger</div>
                  <div class="truncate font-medium">{{ photoParId(mancheOuverte.challenger_id)?.libelle ?? 'Photo retirée' }}</div>
                </div>
                <img v-if="photoParId(mancheOuverte.challenger_id)" :src="urlMedia(photoParId(mancheOuverte.challenger_id)!.vignette_url) ?? undefined" alt="" class="size-12 rounded object-cover">
              </div>
            </div>
            <div v-if="suivi" class="mt-3 text-sm text-base-content/70">
              {{ suivi.voix_comptees }} voix comptées · {{ suivi.voix_ecartees }} écartées
            </div>
          </div>
          <p v-else class="text-sm text-base-content/60">Aucune manche ouverte.</p>

          <template v-if="suivi">
            <div>
              <h3 class="mb-2 text-sm font-semibold">Classement Elo</h3>
              <p v-if="!suivi.classement.length" class="text-sm text-base-content/60">Aucune photo n'a encore concouru.</p>
              <div v-else class="overflow-x-auto">
                <table class="table table-sm">
                  <thead>
                    <tr>
                      <th>#</th>
                      <th>Photo</th>
                      <th class="text-right">Elo</th>
                      <th class="text-right">Gagnées / jouées</th>
                      <th class="text-right">Série</th>
                    </tr>
                  </thead>
                  <tbody>
                    <tr v-for="(l, i) in suivi.classement" :key="l.photo_id">
                      <td>{{ i + 1 }}</td>
                      <td>
                        <div class="flex items-center gap-2">
                          <img :src="urlMedia(l.vignette_url) ?? undefined" alt="" class="size-8 rounded object-cover">
                          <span>{{ l.libelle }}</span>
                        </div>
                      </td>
                      <td class="text-right">{{ l.elo }}</td>
                      <td class="text-right">{{ l.manches_gagnees }} / {{ l.manches_jouees }}</td>
                      <td class="text-right">{{ l.serie }}</td>
                    </tr>
                  </tbody>
                </table>
              </div>
            </div>

            <div>
              <h3 class="mb-2 text-sm font-semibold">Historique des manches</h3>
              <p v-if="!suivi.historique.length" class="text-sm text-base-content/60">Aucune manche jouée.</p>
              <div v-else class="overflow-x-auto">
                <table class="table table-sm">
                  <thead>
                    <tr>
                      <th>Manche</th>
                      <th>Tenant</th>
                      <th>Challenger</th>
                      <th>Issue</th>
                      <th class="text-right">Voix</th>
                      <th>Close le</th>
                    </tr>
                  </thead>
                  <tbody>
                    <tr v-for="h in suivi.historique" :key="h.numero">
                      <td>{{ h.numero }}</td>
                      <td>{{ h.tenant }}</td>
                      <td>{{ h.challenger }}</td>
                      <td>{{ libelleIssue(h.issue) }}</td>
                      <td class="text-right">{{ h.voix_tenant }} – {{ h.voix_challenger }}</td>
                      <td class="text-xs">{{ dateLisible(h.close_at) }}</td>
                    </tr>
                  </tbody>
                </table>
              </div>
            </div>
          </template>
        </div>
      </section>

      <p v-if="bataille.projet_servi" class="mt-4 text-xs text-base-content/60">
        Projet servi : {{ bataille.projet_servi }}. {{ libelleProjet(bataille.projet_servi) }}
      </p>
    </template>
  </div>
</template>
