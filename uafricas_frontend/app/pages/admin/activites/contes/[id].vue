<script setup lang="ts">
/**
 * L'éditeur d'un conte (feature 027, US3) : provenance, scènes, variantes,
 * quiz, journal de relecture, et le cycle brouillon → relecture → publié.
 *
 * Toute modification du contenu d'un conte approuvé ou publié le renvoie en
 * relecture : il n'est plus servi aux nouveaux lecteurs jusqu'à la nouvelle
 * approbation (FR-038). Pendant la relecture, le contenu ne se modifie pas.
 */
import type { ConteAdminAPI, ConteChampsAPI, ManqueAPI, PersonnageAdminAPI } from '~/composables/useAdminContes'
import {
  CLASSES_ETAT_CONTE, LIBELLES_CHAMPS, LIBELLES_ETAT_CONTE, conteChampsVides, manquesSoumission, messageErreurConte, sceneChamps,
} from '~/composables/useAdminContes'

definePageMeta({ layout: 'admin', middleware: ['admin'] })

const route = useRoute()
const id = String(route.params.id)
const api = useAdminContes()

const conte = ref<ConteAdminAPI | null>(null)
definirTitreAdmin(() => conte.value?.titre)
const champs = ref<ConteChampsAPI | null>(null)
const personnages = ref<PersonnageAdminAPI[]>([])
const paysDispo = ref<Array<{ id: string, nom: string }>>([])
const onglet = ref<'provenance' | 'scenes' | 'variantes' | 'quiz' | 'relectures'>('provenance')
const sceneActive = ref<string | null>(null)
const envoi = ref(false)
const erreur = ref('')
const message = ref('')
const manques = ref<ManqueAPI[]>([])

const appliquer = (c: ConteAdminAPI) => {
  conte.value = c
  champs.value = conteChampsVides(c)
  if (!sceneActive.value || !c.scenes.some(s => s.id === sceneActive.value)) sceneActive.value = c.scenes[0]?.id ?? null
}

const charger = async () => {
  try {
    const [c, p, pays] = await Promise.all([api.obtenir(id), api.listerPersonnages(), api.listerPays()])
    appliquer(c)
    personnages.value = p
    paysDispo.value = pays
  }
  catch (e) {
    erreur.value = messageErreurConte(e, 'Impossible de charger le conte.')
  }
}
onMounted(charger)

const faire = async (f: () => Promise<ConteAdminAPI | undefined | void>, succes: string) => {
  envoi.value = true
  erreur.value = ''
  message.value = ''
  manques.value = []
  try {
    const c = await f()
    if (c) appliquer(c)
    message.value = succes
  }
  catch (e) {
    manques.value = manquesSoumission(e)
    erreur.value = messageErreurConte(e)
  }
  finally {
    envoi.value = false
  }
}

const modifiable = computed(() => !!conte.value && !['en_relecture', 'retire'].includes(conte.value.etat))
const avertirRelecture = computed(() => !!conte.value && ['approuve', 'publie'].includes(conte.value.etat))

const enregistrerChamps = () => champs.value && faire(() => api.modifier(id, champs.value!), 'Conte enregistré.')
const definirPays = (liste: Array<{ pays_id: string, principal: boolean }>) => faire(() => api.definirPays(id, liste), 'Pays enregistrés.')
const televerserCouverture = (f: File) =>
  faire(async () => {
    const m = await api.deposerMedia('couverture', f)
    if (champs.value) {
      champs.value.couverture_url = m.url
      champs.value.vignette_url = m.vignette_url
    }
  }, 'Couverture réencodée : pensez à enregistrer le conte.')

const ajouterScene = () =>
  faire(async () => {
    const r = await api.creerScene(id, { ...sceneChamps(), titre: `Scène ${(conte.value?.scenes.length ?? 0) + 1}`, texte_alternatif: 'À décrire' })
    sceneActive.value = r.scene_id
    return r.conte
  }, 'Scène ajoutée.')
const supprimerScene = (sid: string) => {
  if (!confirm('Supprimer cette scène ?')) return
  faire(() => api.supprimerScene(id, sid), 'Scène supprimée.')
}
const deplacerScene = (i: number, d: -1 | 1) => {
  const ordre = conte.value!.scenes.map(s => s.id)
  const j = i + d
  if (j < 0 || j >= ordre.length) return
  ;[ordre[i], ordre[j]] = [ordre[j]!, ordre[i]!]
  faire(() => api.ordonnerScenes(id, ordre), 'Ordre des scènes enregistré.')
}

// Variantes
const variantes = ref<Array<{ peuple: string, resume: string, source: string, pays_ids: string[] }>>([])
watch(conte, c => { variantes.value = (c?.variantes ?? []).map(v => ({ ...v, pays_ids: [...v.pays_ids] })) })
const enregistrerVariantes = () => faire(() => api.definirVariantes(id, variantes.value), 'Variantes enregistrées.')

// Quiz : épreuves saisies liées
const epreuveAjoutee = ref('')
const liees = computed(() => conte.value?.epreuves.filter(e => e.origine === 'saisie').map(e => e.id) ?? [])
const lierEpreuve = () => {
  const v = epreuveAjoutee.value.trim()
  if (!v) return
  faire(() => api.definirEpreuves(id, [...liees.value, v]), 'Épreuve liée.').then(() => { epreuveAjoutee.value = '' })
}
const delierEpreuve = (eid: string) => faire(() => api.definirEpreuves(id, liees.value.filter(x => x !== eid)), 'Épreuve déliée.')
const servables = computed(() => conte.value?.epreuves.filter(e => e.servable).length ?? 0)

// Cycle
const soumettre = () => faire(() => api.soumettre(id), 'Conte soumis à la relecture.')
const publier = () => faire(() => api.publier(id), 'Conte publié.')
const retraitOuvert = ref(false)
const retrait = ref({ motif: 'contenu', texte: '' })
const retirer = () => {
  retraitOuvert.value = false
  faire(() => api.retirer(id, retrait.value.motif, retrait.value.texte), 'Conte retiré.')
}
const supprimer = async () => {
  if (!confirm('Supprimer ce brouillon ?')) return
  await faire(async () => { await api.supprimer(id) }, 'Brouillon supprimé.')
  if (!erreur.value) await navigateTo('/admin/activites/contes')
}
const date = (iso: string) => new Date(iso).toLocaleString('fr-FR', { day: 'numeric', month: 'short', year: 'numeric', hour: '2-digit', minute: '2-digit' })
const FORMES: Record<string, string> = {
  conte_ordre_scenes: 'Ordre des scènes',
  conte_paires_personnages: 'Personnage ↔ trait',
  conte_morale: 'Morale',
  conte_peuple_carte: 'Pays sur la carte',
}
</script>

<template>
  <div class="flex flex-col gap-5">
    <div v-if="!conte && !erreur" class="skeleton h-40 w-full" />
    <template v-if="conte && champs">
      <AdminPageHeader :titre="conte.titre" :sous-titre="`/activites/contes/${conte.slug}`">
        <template #actions>
          <span class="badge" :class="CLASSES_ETAT_CONTE[conte.etat]">{{ LIBELLES_ETAT_CONTE[conte.etat] }}</span>
          <span v-if="conte.a_relire" class="badge badge-warning">À relire</span>
          <NuxtLink v-if="conte.servable" :to="`/activites/contes/${conte.slug}`" target="_blank" class="btn btn-ghost btn-sm">Voir en veillée</NuxtLink>
          <button v-if="conte.etat === 'brouillon'" type="button" class="btn btn-primary btn-sm" :disabled="envoi" @click="soumettre">Soumettre à la relecture</button>
          <button v-if="conte.etat === 'approuve'" type="button" class="btn btn-success btn-sm" :disabled="envoi" @click="publier">Publier</button>
          <button v-if="['approuve', 'publie', 'en_relecture'].includes(conte.etat)" type="button" class="btn btn-outline btn-error btn-sm" :disabled="envoi" @click="retraitOuvert = true">Retirer</button>
          <button v-if="conte.etat === 'brouillon'" type="button" class="btn btn-ghost btn-sm text-error" :disabled="envoi" @click="supprimer">Supprimer</button>
        </template>
      </AdminPageHeader>

      <div v-if="erreur" class="alert alert-error text-sm" role="alert">
        <div>
          <p>{{ erreur }}</p>
          <ul v-if="manques.length" class="mt-1 list-disc pl-5">
            <li v-for="(m, i) in manques" :key="i">{{ m.objet }} : {{ LIBELLES_CHAMPS[m.champ] ?? m.champ }}</li>
          </ul>
        </div>
      </div>
      <div v-if="message" class="alert alert-success text-sm" role="status">{{ message }}</div>
      <div v-if="conte.etat === 'en_relecture'" class="alert alert-info text-sm">
        Ce conte attend la décision d'un relecteur culturel : il ne se modifie pas d'ici là.
      </div>
      <div v-else-if="avertirRelecture" class="alert alert-warning text-sm">
        Toute modification du texte, des scènes, de la provenance ou des variantes renverra ce conte en relecture et le retirera des lectures jusqu'à la nouvelle approbation.
      </div>

      <div role="tablist" class="tabs tabs-bordered">
        <button v-for="o in ([['provenance', 'Provenance'], ['scenes', `Scènes (${conte.scenes.length})`], ['variantes', `Variantes (${conte.variantes.length})`], ['quiz', `Quiz (${servables} jouables)`], ['relectures', `Relectures (${conte.relectures.length})`]] as const)"
                :key="o[0]" type="button" role="tab" class="tab" :class="onglet === o[0] ? 'tab-active' : ''" @click="onglet = o[0]">
          {{ o[1] }}
        </button>
      </div>

      <!-- Provenance -->
      <fieldset v-if="onglet === 'provenance'" :disabled="!modifiable" class="flex flex-col gap-4">
        <AdminContesFormulaireProvenance v-model="champs" :pays="conte.pays" :pays-dispo="paysDispo" @pays="definirPays" @couverture="televerserCouverture" />
        <div class="flex justify-end">
          <button type="button" class="btn btn-primary btn-sm" :disabled="envoi || !modifiable" @click="enregistrerChamps">Enregistrer le conte</button>
        </div>
      </fieldset>

      <!-- Scènes -->
      <div v-else-if="onglet === 'scenes'" class="grid gap-5 lg:grid-cols-[220px_1fr]">
        <aside class="flex flex-col gap-2">
          <ul class="menu rounded-box bg-base-100 p-1">
            <li v-for="(s, i) in conte.scenes" :key="s.id">
              <div class="flex items-center gap-1" :class="sceneActive === s.id ? 'active' : ''" @click="sceneActive = s.id">
                <span class="tabular-nums opacity-60">{{ i + 1 }}.</span>
                <span class="flex-1 truncate">{{ s.titre }}</span>
                <button v-if="modifiable" type="button" class="btn btn-ghost btn-xs px-1" :disabled="i === 0" aria-label="Monter" @click.stop="deplacerScene(i, -1)"><font-awesome-icon icon="arrow-up" /></button>
                <button v-if="modifiable" type="button" class="btn btn-ghost btn-xs px-1" :disabled="i === conte.scenes.length - 1" aria-label="Descendre" @click.stop="deplacerScene(i, 1)"><font-awesome-icon icon="arrow-down" /></button>
              </div>
            </li>
          </ul>
          <button v-if="modifiable && conte.scenes.length < 8" type="button" class="btn btn-sm" :disabled="envoi" @click="ajouterScene">Ajouter une scène</button>
          <p class="text-xs opacity-70">De 5 à 8 scènes.</p>
        </aside>
        <div v-for="s in conte.scenes" v-show="s.id === sceneActive" :key="s.id">
          <fieldset :disabled="!modifiable" class="flex flex-col gap-3">
            <AdminContesEditeurScene :conte-id="conte.id" :scene="s" :repertoire="personnages" @maj="appliquer" />
            <div class="flex justify-end">
              <button v-if="modifiable" type="button" class="btn btn-ghost btn-sm text-error" @click="supprimerScene(s.id)">Supprimer la scène</button>
            </div>
          </fieldset>
        </div>
      </div>

      <!-- Variantes -->
      <fieldset v-else-if="onglet === 'variantes'" :disabled="!modifiable" class="flex flex-col gap-3">
        <p class="text-sm opacity-70">Le même récit chez d'autres peuples : ce qui change, et la source.</p>
        <div v-for="(v, i) in variantes" :key="i" class="grid gap-2 rounded border border-base-300 p-3 md:grid-cols-2">
          <input v-model="v.peuple" class="input input-bordered w-full input-sm" placeholder="Peuple (ex. Wolof)">
          <select v-model="v.pays_ids" multiple class="select select-bordered select-sm h-24">
            <option v-for="p in paysDispo" :key="p.id" :value="p.id">{{ p.nom }}</option>
          </select>
          <textarea v-model="v.resume" rows="2" class="textarea textarea-bordered w-full textarea-sm md:col-span-2" placeholder="Ce qui change dans cette version" />
          <input v-model="v.source" class="input input-bordered w-full input-sm md:col-span-2" placeholder="Source">
          <div class="flex justify-end md:col-span-2"><button type="button" class="btn btn-ghost btn-xs" @click="variantes.splice(i, 1)">Retirer</button></div>
        </div>
        <div class="flex gap-2">
          <button type="button" class="btn btn-sm" @click="variantes.push({ peuple: '', resume: '', source: '', pays_ids: [] })">Ajouter une variante</button>
          <button type="button" class="btn btn-primary btn-sm ml-auto" :disabled="envoi" @click="enregistrerVariantes">Enregistrer les variantes</button>
        </div>
      </fieldset>

      <!-- Quiz -->
      <div v-else-if="onglet === 'quiz'" class="flex flex-col gap-3">
        <p class="text-sm opacity-70">
          Le quiz final compte 3 à 5 épreuves jouables. Les épreuves dérivées du conte (une fois approuvé) se créent et se revoient dans
          <NuxtLink to="/admin/activites/revue" class="link">la revue</NuxtLink> (module « Contes du terroir ») ; on peut y ajouter des épreuves saisies.
        </p>
        <table class="table table-sm">
          <thead><tr><th>Épreuve</th><th>Origine</th><th>État</th><th>Jouable</th><th /></tr></thead>
          <tbody>
            <tr v-for="e in conte.epreuves" :key="e.id">
              <td><NuxtLink :to="`/admin/activites/epreuves/${e.id}`" class="link">{{ e.enonce }}</NuxtLink></td>
              <td class="text-sm">{{ e.forme ? FORMES[e.forme] ?? e.forme : 'Saisie' }}</td>
              <td class="text-sm">{{ e.etat }}</td>
              <td><font-awesome-icon v-if="e.servable" icon="check" class="text-success" /></td>
              <td><button v-if="e.origine === 'saisie'" type="button" class="btn btn-ghost btn-xs" @click="delierEpreuve(e.id)">Délier</button></td>
            </tr>
          </tbody>
        </table>
        <div class="flex gap-2">
          <input v-model="epreuveAjoutee" class="input input-bordered w-full input-sm w-96 font-mono" placeholder="Identifiant d'une épreuve saisie">
          <button type="button" class="btn btn-sm" :disabled="envoi" @click="lierEpreuve">Lier au quiz</button>
        </div>
      </div>

      <!-- Relectures -->
      <div v-else-if="onglet === 'relectures'" class="flex flex-col gap-2">
        <p v-if="!conte.relectures.length" class="text-sm opacity-70">Aucune décision de relecture pour l'instant.</p>
        <ul class="timeline timeline-vertical timeline-compact">
          <li v-for="r in conte.relectures" :key="r.id">
            <div class="timeline-middle"><font-awesome-icon :icon="r.decision === 'approuve' ? 'check' : 'arrow-rotate-left'" :class="r.decision === 'approuve' ? 'text-success' : 'text-warning'" /></div>
            <div class="timeline-end mb-4">
              <p class="font-semibold">{{ r.decision === 'approuve' ? 'Approuvé' : 'Renvoyé' }} par {{ r.relecteur_nom }} <span class="font-normal opacity-70">({{ r.qualite }})</span></p>
              <p class="text-xs opacity-70">{{ date(r.created_at) }} · empreinte {{ r.empreinte.slice(0, 8) }}</p>
              <p v-if="r.motif" class="mt-1 text-sm">« {{ r.motif }} »</p>
            </div>
          </li>
        </ul>
      </div>

      <div v-if="retraitOuvert" class="modal modal-open" role="dialog" aria-modal="true">
        <form class="modal-box flex flex-col gap-3" @submit.prevent="retirer">
          <h3 class="text-lg font-bold">Retirer « {{ conte.titre }} »</h3>
          <label class="flex flex-col">
            <span class="label-text mb-1 font-medium">Motif</span>
            <select v-model="retrait.motif" class="select select-bordered select-sm">
              <option value="contenu">Contenu à revoir</option>
              <option value="source">La source retire son accord</option>
              <option value="autre">Autre</option>
            </select>
          </label>
          <div v-if="retrait.motif === 'source'" class="alert alert-warning text-sm">
            Les enregistrements de voix de ce conte seront supprimés du serveur. Les carnets des membres garderont la mention « retiré à la demande de la source ».
          </div>
          <textarea v-model="retrait.texte" rows="2" class="textarea textarea-bordered w-full textarea-sm" placeholder="Précision (facultative, journalisée)" />
          <div class="modal-action">
            <button type="button" class="btn btn-ghost btn-sm" @click="retraitOuvert = false">Annuler</button>
            <button type="submit" class="btn btn-error btn-sm">Retirer</button>
          </div>
        </form>
        <div class="modal-backdrop" @click="retraitOuvert = false" />
      </div>
    </template>
  </div>
</template>
