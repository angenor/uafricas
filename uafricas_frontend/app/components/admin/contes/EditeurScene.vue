<script setup lang="ts">
/**
 * L'éditeur d'une scène (feature 027, FR-033, FR-034) : décor en trois
 * couches, crédit, narration en fragments (avec la voix facultative), pari,
 * « Le saviez-vous ? », personnages et détails placés.
 *
 * Chaque bloc s'enregistre à part (une route par bloc) : un pari ou une voix
 * se corrigent sans renvoyer toute la scène. Le pari est saisi dans l'ordre
 * de l'auteur ; le serveur le mélange avant de le stocker.
 */
import type {
  ConteAdminAPI, DetailAdminAPI, FragmentAdminAPI, NatureMediaConte, PersonnageAdminAPI, SceneAdminAPI, SceneChampsAPI,
} from '~/composables/useAdminContes'
import { LICENCES_CONTE, messageErreurConte, sceneChamps } from '~/composables/useAdminContes'
import { urlConte } from '~/composables/useContes'

const props = defineProps<{ conteId: string, scene: SceneAdminAPI, repertoire: PersonnageAdminAPI[] }>()
const emit = defineEmits<{ maj: [conte: ConteAdminAPI] }>()

const api = useAdminContes()
const champs = ref<SceneChampsAPI>(sceneChamps(props.scene))
const fragments = ref<FragmentAdminAPI[]>(props.scene.fragments.map(f => ({ ...f })))
const avecPari = ref(!!props.scene.pari)
const pari = ref({
  question: props.scene.pari?.question ?? '',
  suites: [...(props.scene.pari?.suites ?? []), '', '', '', ''].slice(0, 4),
  vraie: props.scene.pari?.vraie ?? 1,
})
const placements = ref(props.scene.personnages.map(p => ({ personnage_id: p.personnage_id, u: p.u, v: p.v, echelle: p.echelle, miroir: p.miroir })))
const details = ref<DetailAdminAPI[]>(props.scene.details.map(d => ({ ...d })))

const envoi = ref(false)
const message = ref('')
const erreur = ref('')
const alertePoids = ref(false)

const action = async (f: () => Promise<ConteAdminAPI | { conte: ConteAdminAPI, alerte_poids: boolean } | undefined>, succes: string) => {
  envoi.value = true
  erreur.value = ''
  message.value = ''
  try {
    const r = await f()
    if (r && 'conte' in r) {
      alertePoids.value = r.alerte_poids
      emit('maj', r.conte)
    }
    else if (r) {
      emit('maj', r)
    }
    message.value = succes
  }
  catch (e) {
    erreur.value = messageErreurConte(e)
  }
  finally {
    envoi.value = false
  }
}

const enregistrerChamps = () => action(() => api.modifierScene(props.conteId, props.scene.id, champs.value), 'Décor et textes enregistrés.')
const enregistrerFragments = () => action(() => api.definirFragments(props.conteId, props.scene.id, fragments.value), 'Narration enregistrée.')
const enregistrerPari = () =>
  action(
    () => avecPari.value
      ? api.definirPari(props.conteId, props.scene.id, {
          question: pari.value.question,
          suites: pari.value.suites.filter(s => s.trim()),
          vraie: pari.value.vraie,
        })
      : api.supprimerPari(props.conteId, props.scene.id),
    avecPari.value ? 'Pari enregistré (suites mélangées par le serveur).' : 'Pari retiré.',
  )
const enregistrerPlacements = () =>
  action(async () => {
    await api.definirPlacements(props.conteId, props.scene.id, placements.value)
    return api.definirDetails(props.conteId, props.scene.id, details.value)
  }, 'Personnages et détails enregistrés.')

// Téléversement d'une couche : le serveur réencode et renvoie l'adresse.
const televerser = async (nature: NatureMediaConte, e: Event, appliquer: (url: string, l?: number | null, h?: number | null) => void) => {
  const f = (e.target as HTMLInputElement).files?.[0]
  if (!f) return
  envoi.value = true
  erreur.value = ''
  try {
    const m = await api.deposerMedia(nature, f)
    appliquer(m.url, m.largeur, m.hauteur)
    message.value = 'Fichier réencodé, sans métadonnées : pensez à enregistrer.'
  }
  catch (err) {
    erreur.value = messageErreurConte(err, 'Le fichier a été refusé.')
  }
  finally {
    envoi.value = false
    ;(e.target as HTMLInputElement).value = ''
  }
}

const ajouterFragment = (moment: 'avant_pari' | 'apres_pari') =>
  fragments.value.push({ moment, texte: '', texte_langue: null, audio_url: null, audio_langue_url: null, credit_voix: null, licence_voix: null })
const deplacer = (i: number, d: -1 | 1) => {
  const j = i + d
  if (j < 0 || j >= fragments.value.length) return
  const [f] = fragments.value.splice(i, 1)
  fragments.value.splice(j, 0, f!)
}
</script>

<template>
  <div class="flex flex-col gap-6">
    <div v-if="erreur" class="alert alert-error text-sm" role="alert">{{ erreur }}</div>
    <div v-if="message" class="alert alert-success text-sm" role="status">{{ message }}</div>
    <div v-if="alertePoids" class="alert alert-warning text-sm">Les couches dépassent 200 Ko : la scène sera lente en 3G.</div>

    <!-- Décor -->
    <section class="card card-bordered bg-base-100">
      <div class="card-body gap-4">
        <h3 class="card-title text-base">Décor et textes</h3>
        <div class="grid gap-3 md:grid-cols-2">
          <label class="flex flex-col"><span class="label-text mb-1 font-medium">Titre de la scène</span><input v-model="champs.titre" class="input input-bordered w-full input-sm"></label>
          <label class="flex flex-col"><span class="label-text mb-1 font-medium">Texte de remplacement (lu aux lecteurs d'écran)</span><input v-model="champs.texte_alternatif" class="input input-bordered w-full input-sm"></label>
        </div>
        <div class="grid gap-3 md:grid-cols-3">
          <div v-for="c in ([['fond', 'fond_url', 'Fond (opaque)'], ['couche', 'milieu_url', 'Plan médian (transparent)'], ['couche', 'avant_url', 'Avant-plan (transparent)']] as const)" :key="c[1]" class="flex flex-col">
            <span class="label-text mb-1 font-medium">{{ c[2] }}</span>
            <img v-if="champs[c[1]]" :src="urlConte(champs[c[1]]) ?? ''" alt="" class="mb-1 h-16 w-full rounded bg-base-200 object-cover">
            <input type="file" accept="image/png,image/webp,image/jpeg" class="file-input file-input-bordered w-full file-input-xs" :disabled="envoi"
              @change="televerser(c[0], $event, (url, l, h) => { champs[c[1]] = url; if (c[1] !== 'avant_url' && l && h) { champs.largeur = l; champs.hauteur = h } })">
          </div>
        </div>
        <div class="grid gap-3 md:grid-cols-3">
          <label class="flex flex-col"><span class="label-text mb-1 font-medium">Crédit du décor</span><input v-model="champs.credit_auteur" class="input input-bordered w-full input-sm"></label>
          <label class="flex flex-col"><span class="label-text mb-1 font-medium">Licence</span>
            <select v-model="champs.licence" class="select select-bordered select-sm">
              <option :value="null">—</option>
              <option v-for="l in LICENCES_CONTE" :key="l.valeur" :value="l.valeur">{{ l.libelle }}</option>
            </select>
          </label>
          <label class="flex flex-col"><span class="label-text mb-1 font-medium">Source (lien)</span><input v-model="champs.credit_source_url" class="input input-bordered w-full input-sm"></label>
        </div>
        <div class="grid gap-3 md:grid-cols-3">
          <label class="flex flex-col md:col-span-3"><span class="label-text mb-1 font-medium">Le saviez-vous ? (facultatif)</span><textarea v-model="champs.savez_vous" rows="2" class="textarea textarea-bordered w-full textarea-sm" /></label>
          <label class="flex flex-col"><span class="label-text mb-1 font-medium">Mot en langue</span><input v-model="champs.savez_vous_mot" class="input input-bordered w-full input-sm"></label>
          <label class="flex flex-col md:col-span-2"><span class="label-text mb-1 font-medium">Sa traduction</span><input v-model="champs.savez_vous_traduction" class="input input-bordered w-full input-sm"></label>
        </div>
        <div class="card-actions justify-end">
          <button type="button" class="btn btn-primary btn-sm" :disabled="envoi" @click="enregistrerChamps">Enregistrer le décor et les textes</button>
        </div>
      </div>
    </section>

    <!-- Narration -->
    <section class="card card-bordered bg-base-100">
      <div class="card-body gap-3">
        <h3 class="card-title text-base">Narration</h3>
        <p class="text-xs opacity-70">
          Les fragments « après le pari » ne sont montrés au joueur qu'une fois son pari fait. Une voix (MP3) se rattache à un fragment : le texte sert de sous-titre.
        </p>
        <div v-for="(f, i) in fragments" :key="i" class="flex flex-col gap-2 rounded border border-base-300 p-3" :class="f.moment === 'apres_pari' ? 'border-l-4 border-l-warning' : ''">
          <div class="flex flex-wrap items-center gap-2">
            <span class="text-sm font-semibold">Fragment {{ i + 1 }}</span>
            <select v-model="f.moment" class="select select-bordered select-xs">
              <option value="avant_pari">Avant le pari</option>
              <option value="apres_pari">Après le pari (la vraie suite)</option>
            </select>
            <div class="ml-auto join">
              <button type="button" class="btn join-item btn-xs" :disabled="i === 0" @click="deplacer(i, -1)">Monter</button>
              <button type="button" class="btn join-item btn-xs" :disabled="i === fragments.length - 1" @click="deplacer(i, 1)">Descendre</button>
              <button type="button" class="btn join-item btn-xs" @click="fragments.splice(i, 1)">Retirer</button>
            </div>
          </div>
          <textarea v-model="f.texte" rows="2" class="textarea textarea-bordered w-full textarea-sm" placeholder="Texte en français" />
          <textarea v-model="f.texte_langue" rows="1" class="textarea textarea-bordered w-full textarea-xs" placeholder="Transcription en langue d'origine (facultatif)" />
          <div class="grid gap-2 md:grid-cols-4">
            <div class="flex flex-col">
              <span class="label-text mb-1 font-medium text-xs">Voix (français)</span>
              <audio v-if="f.audio_url" :src="urlConte(f.audio_url) ?? ''" controls class="h-8 w-full" />
              <input type="file" accept="audio/mpeg" class="file-input file-input-bordered w-full file-input-xs" :disabled="envoi" @change="televerser('audio', $event, url => { f.audio_url = url })">
            </div>
            <div class="flex flex-col">
              <span class="label-text mb-1 font-medium text-xs">Voix (langue d'origine)</span>
              <audio v-if="f.audio_langue_url" :src="urlConte(f.audio_langue_url) ?? ''" controls class="h-8 w-full" />
              <input type="file" accept="audio/mpeg" class="file-input file-input-bordered w-full file-input-xs" :disabled="envoi" @change="televerser('audio', $event, url => { f.audio_langue_url = url })">
            </div>
            <label class="flex flex-col"><span class="label-text mb-1 font-medium text-xs">Crédit de la voix</span><input v-model="f.credit_voix" class="input input-bordered w-full input-xs"></label>
            <label class="flex flex-col"><span class="label-text mb-1 font-medium text-xs">Licence de la voix</span>
              <select v-model="f.licence_voix" class="select select-bordered select-xs">
                <option :value="null">—</option>
                <option v-for="l in LICENCES_CONTE" :key="l.valeur" :value="l.valeur">{{ l.libelle }}</option>
              </select>
            </label>
          </div>
        </div>
        <div class="flex flex-wrap gap-2">
          <button type="button" class="btn btn-sm" @click="ajouterFragment('avant_pari')">Ajouter un fragment</button>
          <button v-if="avecPari" type="button" class="btn btn-sm" @click="ajouterFragment('apres_pari')">Ajouter un fragment après le pari</button>
          <button type="button" class="btn btn-primary btn-sm ml-auto" :disabled="envoi" @click="enregistrerFragments">Enregistrer la narration</button>
        </div>
      </div>
    </section>

    <!-- Pari -->
    <section class="card card-bordered bg-base-100">
      <div class="card-body gap-3">
        <label class="label cursor-pointer justify-start gap-3">
          <input v-model="avecPari" type="checkbox" class="toggle toggle-sm">
          <span class="card-title text-base">Pari sur la suite</span>
        </label>
        <template v-if="avecPari">
          <input v-model="pari.question" class="input input-bordered w-full input-sm" placeholder="La question du griot (ex. Que va faire le lièvre ?)">
          <div v-for="(_, i) in pari.suites" :key="i" class="flex items-center gap-2">
            <input v-model="pari.vraie" type="radio" :value="i + 1" class="radio radio-sm" :aria-label="`La suite ${i + 1} est la vraie`">
            <input v-model="pari.suites[i]" class="input input-bordered w-full input-sm flex-1" :placeholder="i < 2 ? `Suite ${i + 1}` : `Suite ${i + 1} (facultative)`">
          </div>
          <p class="text-xs opacity-70">Cochez la vraie suite : c'est celle que racontent les fragments « après le pari ». Le récit ne change jamais selon le pari du joueur.</p>
        </template>
        <div class="card-actions justify-end">
          <button type="button" class="btn btn-primary btn-sm" :disabled="envoi" @click="enregistrerPari">{{ avecPari ? 'Enregistrer le pari' : 'Retirer le pari' }}</button>
        </div>
      </div>
    </section>

    <!-- Placement -->
    <section class="card card-bordered bg-base-100">
      <div class="card-body gap-3">
        <h3 class="card-title text-base">Personnages et détails cachés</h3>
        <AdminContesPlacementScene v-model:placements="placements" v-model:details="details" :scene="{ ...scene, ...champs }" :repertoire="repertoire" />
        <div class="card-actions justify-end">
          <button type="button" class="btn btn-primary btn-sm" :disabled="envoi" @click="enregistrerPlacements">Enregistrer personnages et détails</button>
        </div>
      </div>
    </section>
  </div>
</template>
