<script setup lang="ts">
/**
 * Formulaire d'un concours (back-office, daisyUI).
 *
 * Une fois l'appel ouvert, seuls le thème, le règlement, le visuel et les dates
 * encore à venir restent modifiables (FR-024) : les autres champs sont
 * désactivés, et le serveur refuse de toute façon de les changer.
 */
import type { PhaseConcours } from '~/composables/useAdminConcours'
import { LIBELLES_COLLECTION, LIBELLES_FORMAT_CONCOURS, type ConcoursFormEvenement, type FormatConcours } from '~/composables/useAdminJeuEvenements'
import { MODULES_PLATEFORME } from '~/utils/modulesPlateforme'

const form = defineModel<ConcoursFormEvenement>({ required: true })
const props = defineProps<{ phase?: PhaseConcours | null }>()

/** Avant l'ouverture de l'appel (ou à la création), tout se modifie. */
const libre = computed(() => !props.phase || props.phase === 'a_venir')

/** Le mode tournoi a besoin d'une taille et d'une durée ; le mode aveugle d'aucune. */
const ajusterMode = () => {
  if (form.value.mode === 'tournoi') {
    form.value.taille_tableau ??= 16
    form.value.duree_tour_heures ??= 24
  }
  else {
    form.value.taille_tableau = null
    form.value.duree_tour_heures = null
  }
}

/**
 * Format et collection (feature 019). Le serveur refuse vidéo + tournoi, et
 * « Mémoire des familles » hors photo : le formulaire ne les laisse pas choisir.
 */
const formats = Object.keys(LIBELLES_FORMAT_CONCOURS) as FormatConcours[]
const changerFormat = (f: FormatConcours) => {
  form.value.format = f
  if (f === 'video') {
    form.value.collection = null
    if (form.value.mode === 'tournoi') {
      form.value.mode = 'aveugle'
      ajusterMode()
    }
  }
}
/** « Mémoire des familles » coche « Récit obligatoire » par défaut. */
const changerCollection = (ev: Event) => {
  const v = (ev.target as HTMLSelectElement).value
  form.value.collection = v === 'memoire_familles' ? 'memoire_familles' : null
  if (form.value.collection) form.value.recit_requis = true
}
const unite = computed(() => (form.value.format === 'video' ? 'vidéo' : 'photo'))

const maintenant = Date.now()
const dateFigee = (iso: string) => !libre.value && new Date(iso).getTime() <= maintenant

/** `datetime-local` ↔ ISO : le champ parle en heure locale, l'API en UTC. */
const versLocal = (iso: string) => {
  if (!iso) return ''
  const d = new Date(iso)
  return new Date(d.getTime() - d.getTimezoneOffset() * 60000).toISOString().slice(0, 16)
}
const champDate = (cle: 'appel_debut' | 'vote_debut' | 'vote_fin') => computed({
  get: () => versLocal(form.value[cle]),
  set: (v: string) => { form.value[cle] = v ? new Date(v).toISOString() : '' },
})
const appelDebut = champDate('appel_debut')
const voteDebut = champDate('vote_debut')
const voteFin = champDate('vote_fin')

/** Contrôle immédiat ; le serveur refait les mêmes. */
const alerteDates = computed(() => {
  const a = new Date(form.value.appel_debut).getTime()
  const v = new Date(form.value.vote_debut).getTime()
  const f = new Date(form.value.vote_fin).getTime()
  if (!a || !v || !f) return ''
  if (a >= v) return 'L\'appel à participation doit s\'ouvrir avant le vote.'
  if (f - v < 24 * 3600 * 1000) return 'Le vote dure au moins 24 heures.'
  return ''
})

const primesPodium = computed({
  get: () => form.value.prime_podium !== null,
  set: (v: boolean) => { form.value.prime_podium = v ? [30, 20, 10] : null },
})
</script>

<template>
  <fieldset class="space-y-6">
    <p v-if="!libre" class="alert alert-info text-sm">
      L'appel à participation est ouvert : seuls le thème, le règlement, le visuel et les dates encore à venir se modifient.
    </p>

    <div class="grid gap-4 md:grid-cols-3">
      <label class="flex flex-col md:col-span-2">
        <span class="label-text mb-1 font-medium">Titre *</span>
        <input v-model="form.titre" type="text" maxlength="150" class="input input-bordered input-sm w-full" :disabled="!libre" placeholder="Mon plat du dimanche" required>
      </label>
      <label class="flex flex-col">
        <span class="label-text mb-1 font-medium">Module de rattachement</span>
        <select v-model="form.rattachement" class="select select-bordered select-sm w-full" :disabled="!libre">
          <option :value="null">Aucun (espace Activités seulement)</option>
          <option v-for="m in MODULES_PLATEFORME" :key="m.code" :value="m.code">{{ m.libelle }}</option>
        </select>
      </label>
    </div>

    <label class="flex flex-col">
      <span class="label-text mb-1 font-medium">Thème *</span>
      <textarea v-model="form.theme" rows="2" class="textarea textarea-bordered w-full" placeholder="Le plat qui réunit votre famille le dimanche." required />
    </label>

    <label class="flex flex-col">
      <span class="label-text mb-1 font-medium">Règlement *</span>
      <textarea v-model="form.reglement" rows="4" class="textarea textarea-bordered w-full" placeholder="Une photo par membre, prise par vous, sans visage reconnaissable d'un mineur…" required />
      <span class="mt-1 text-xs text-base-content/60">
        Les règles d'admissibilité des voix (comptes récents, adresses non vérifiées, votes trop rapides) sont ajoutées automatiquement à la page publique.
      </span>
    </label>

    <!-- Format et collection (feature 019) -->
    <div class="grid gap-4 md:grid-cols-3">
      <fieldset class="flex flex-col gap-2">
        <legend class="label-text mb-1 font-medium">Format</legend>
        <div class="flex flex-wrap gap-4">
          <label v-for="f in formats" :key="f" class="flex cursor-pointer items-center gap-2 text-sm">
            <input type="radio" class="radio radio-sm" name="format-concours" :value="f" :checked="form.format === f" :disabled="!libre" @change="changerFormat(f)">
            {{ LIBELLES_FORMAT_CONCOURS[f] }}
          </label>
        </div>
        <span v-if="form.format === 'video'" class="text-xs text-base-content/60">
          Une vidéo de 60 secondes au plus par participation, vote à l'aveugle seulement.
        </span>
      </fieldset>
      <label class="flex flex-col">
        <span class="label-text mb-1 font-medium">Collection</span>
        <select class="select select-bordered select-sm w-full" :value="form.collection ?? ''" :disabled="!libre || form.format !== 'photo'" @change="changerCollection">
          <option value="">Aucune</option>
          <option value="memoire_familles">{{ LIBELLES_COLLECTION.memoire_familles }} (photo seulement)</option>
        </select>
      </label>
      <label class="flex items-center gap-2 self-end pb-1">
        <input v-model="form.recit_requis" type="checkbox" class="checkbox checkbox-sm" :disabled="!libre">
        <span class="label-text">Récit obligatoire</span>
      </label>
    </div>

    <!-- Mode du concours (feature 017) : vote à l'aveugle ou tournoi -->
    <div class="grid gap-4 md:grid-cols-3">
      <label class="flex flex-col">
        <span class="label-text mb-1 font-medium">Déroulement</span>
        <select v-model="form.mode" class="select select-bordered select-sm w-full" :disabled="!libre" @change="ajusterMode">
          <option value="aveugle">Vote à l'aveugle (classement)</option>
          <option value="tournoi" :disabled="form.format === 'video'">Tournoi à élimination directe{{ form.format === 'video' ? ' (photo seulement)' : '' }}</option>
        </select>
      </label>
      <template v-if="form.mode === 'tournoi'">
        <label class="flex flex-col">
          <span class="label-text mb-1">Taille du tableau</span>
          <select v-model.number="form.taille_tableau" class="select select-bordered select-sm w-full" :disabled="!libre">
            <option :value="8">8 photos</option>
            <option :value="16">16 photos</option>
            <option :value="32">32 photos</option>
          </select>
        </label>
        <label class="flex flex-col">
          <span class="label-text mb-1">Durée d'un tour (heures)</span>
          <input v-model.number="form.duree_tour_heures" type="number" min="12" max="72" class="input input-bordered input-sm w-full" :disabled="!libre">
        </label>
        <p class="text-xs opacity-70 md:col-span-3">
          À l'ouverture du vote : s'il y a plus de photos que de places, le vote à l'aveugle sert de qualification
          jusqu'à la clôture du vote, puis le tableau commence ; sinon le tableau commence tout de suite, avec des
          exemptions pour les meilleures têtes de série.
        </p>
      </template>
    </div>

    <div class="grid gap-4 md:grid-cols-3">
      <label class="flex flex-col">
        <span class="label-text mb-1 font-medium">Ouverture de l'appel *</span>
        <input v-model="appelDebut" type="datetime-local" class="input input-bordered input-sm w-full" :disabled="dateFigee(form.appel_debut)" required>
      </label>
      <label class="flex flex-col">
        <span class="label-text mb-1 font-medium">Ouverture du vote *</span>
        <input v-model="voteDebut" type="datetime-local" class="input input-bordered input-sm w-full" :disabled="dateFigee(form.vote_debut)" required>
      </label>
      <label class="flex flex-col">
        <span class="label-text mb-1 font-medium">Clôture du vote *</span>
        <input v-model="voteFin" type="datetime-local" class="input input-bordered input-sm w-full" :disabled="dateFigee(form.vote_fin)" required>
      </label>
    </div>
    <p v-if="alerteDates" class="text-sm text-error" role="alert">{{ alerteDates }}</p>

    <details class="collapse collapse-arrow border border-base-300 bg-base-100">
      <summary class="collapse-title text-sm font-medium">Réglages du concours</summary>
      <div class="collapse-content grid gap-4 md:grid-cols-3">
        <label class="flex flex-col">
          <span class="label-text mb-1">{{ unite === 'vidéo' ? 'Vidéos' : 'Photos' }} par membre</span>
          <input v-model.number="form.participations_max" type="number" min="1" max="10" class="input input-bordered input-sm w-full" :disabled="!libre">
        </label>
        <label class="flex flex-col">
          <span class="label-text mb-1">Minimum de {{ unite }}s publiées pour ouvrir le vote</span>
          <input v-model.number="form.minimum_participations" type="number" min="2" class="input input-bordered input-sm w-full" :disabled="!libre">
        </label>
        <label class="flex flex-col">
          <span class="label-text mb-1">Plafond de votes par membre (vide : aucun)</span>
          <input v-model.number="form.votes_max" type="number" min="10" class="input input-bordered input-sm w-full" :disabled="!libre">
        </label>
        <label class="flex flex-col">
          <span class="label-text mb-1">Duels minimum pour accéder au podium</span>
          <input v-model.number="form.presentations_min" type="number" min="1" class="input input-bordered input-sm w-full" :disabled="!libre">
        </label>
        <label class="flex items-center gap-2 md:col-span-2">
          <input v-model="form.jury" type="checkbox" class="checkbox checkbox-sm" :disabled="!libre">
          <span class="label-text">Un jury fixe le podium parmi les finalistes du vote</span>
        </label>
        <template v-if="form.jury">
          <label class="flex flex-col">
            <span class="label-text mb-1">Finalistes soumis au jury</span>
            <input v-model.number="form.jury_finalistes" type="number" min="3" max="30" class="input input-bordered input-sm w-full" :disabled="!libre">
          </label>
          <label class="flex flex-col">
            <span class="label-text mb-1">Délai de délibération (jours)</span>
            <input v-model.number="form.jury_delai_jours" type="number" min="1" max="30" class="input input-bordered input-sm w-full" :disabled="!libre">
          </label>
        </template>
        <label class="flex flex-col">
          <span class="label-text mb-1">Prime de participation (vide : règle du jeu)</span>
          <input v-model.number="form.prime_participation" type="number" min="0" class="input input-bordered input-sm w-full" :disabled="!libre">
        </label>
        <label class="flex items-center gap-2 md:col-span-2">
          <input v-model="primesPodium" type="checkbox" class="checkbox checkbox-sm" :disabled="!libre">
          <span class="label-text">Primes de podium propres à ce concours</span>
        </label>
        <div v-if="form.prime_podium" class="flex gap-2 md:col-span-3">
          <label v-for="(_, i) in form.prime_podium" :key="i" class="flex flex-col">
            <span class="label-text mb-1">{{ i + 1 }}{{ i === 0 ? 're' : 'e' }} place</span>
            <input v-model.number="form.prime_podium[i]" type="number" min="0" class="input input-bordered input-sm w-28" :disabled="!libre">
          </label>
        </div>
      </div>
    </details>
  </fieldset>
</template>
