<template>
  <form class="flex flex-col gap-4 rounded-lg border-2 border-af-encre/10 bg-af-surface p-5" @submit.prevent="envoyer">
    <h3 class="text-[19px]/[1.3] font-bold text-af-encre">{{ remplace ? (estVideo ? 'Remplacer ma vidéo' : t('jeu.deposer.remplacer_titre')) : (estVideo ? 'Déposer ma vidéo' : t('jeu.deposer.deposer_titre')) }}</h3>

    <!-- Vidéo (spec 015) -->
    <div v-if="estVideo" class="flex flex-col gap-2">
      <label :for="`video-${concoursId}`" class="text-[14px]/[1.4] font-bold text-af-encre">Vidéo (MP4, MOV ou WebM · 60 secondes et 100 Mo au plus)</label>
      <div
        class="grid min-h-44 place-items-center overflow-hidden rounded-lg border-2 border-dashed border-af-orange/50 bg-af-orange/5"
        :class="apercu ? '' : 'p-6'"
      >
        <!-- Aperçu local : jamais lancé seul, jamais de son sans geste. -->
        <video
          v-if="apercu"
          ref="lecteur"
          :src="apercu"
          :poster="posterRemplace ?? undefined"
          controls
          playsinline
          preload="metadata"
          class="max-h-80 w-full bg-black object-contain"
          @loadedmetadata="metadonneesChargees"
        />
        <span v-else class="text-center text-[14px]/[1.5] text-af-corps">
          <font-awesome-icon icon="fa-solid fa-video" class="mb-2 block text-2xl text-af-atone" />
          Choisissez une vidéo filmée par vous
        </span>
      </div>
      <input
        :id="`video-${concoursId}`"
        type="file"
        accept="video/mp4,video/quicktime,video/webm"
        class="text-[14px] text-af-corps file:mr-3 file:rounded-md file:border-0 file:bg-af-chocolat/10 file:px-3 file:py-2 file:font-bold file:text-af-chocolat"
        @change="choisir"
      >
      <p v-if="avertissement" class="text-[13px]/[1.4] text-af-chocolat">{{ avertissement }}</p>

      <!-- Image d'aperçu : le moment de la vidéo que verront les votants avant de la lancer. -->
      <label v-if="fichier && duree > 0" class="mt-1 flex flex-col gap-1.5">
        <span class="flex justify-between text-[14px]/[1.4] font-bold text-af-encre">
          Image d'aperçu <span class="font-normal text-af-atone">à {{ apercuS.toFixed(1) }} s</span>
        </span>
        <input
          v-model.number="apercuS"
          type="range"
          min="0"
          :max="duree"
          step="0.1"
          class="w-full accent-af-chocolat"
          @input="positionner"
        >
        <span class="text-[13px]/[1.4] text-af-corps">Faites glisser pour choisir l'image affichée avant la lecture.</span>
      </label>
    </div>

    <!-- Photo -->
    <label v-else class="flex flex-col gap-2">
      <span class="text-[14px]/[1.4] font-bold text-af-encre">{{ t('jeu.deposer.photo_formats') }}</span>
      <div
        class="grid min-h-44 place-items-center overflow-hidden rounded-lg border-2 border-dashed border-af-orange/50 bg-af-orange/5"
        :class="apercu ? '' : 'p-6'"
      >
        <img v-if="apercu" :src="apercu" :alt="t('jeu.deposer.apercu_alt')" class="max-h-72 w-full object-contain">
        <span v-else class="text-center text-[14px]/[1.5] text-af-corps">
          <font-awesome-icon icon="fa-solid fa-image" class="mb-2 block text-2xl text-af-atone" />
          {{ memoire ? 'Choisissez une photo ancienne de votre famille' : t('jeu.deposer.choisissez') }}
        </span>
      </div>
      <input type="file" accept="image/jpeg,image/png,image/webp" class="text-[14px] text-af-corps file:me-3 file:rounded-md file:border-0 file:bg-af-chocolat/10 file:px-3 file:py-2 file:font-bold file:text-af-chocolat" @change="choisir">
    </label>

    <label class="flex flex-col gap-1.5">
      <span class="flex justify-between text-[14px]/[1.4] font-bold text-af-encre">
        {{ t('jeu.deposer.legende') }} <span class="font-normal text-af-atone">{{ legende.length }} / 200</span>
      </span>
      <input
        v-model="legende"
        type="text"
        maxlength="200"
        class="rounded-lg border border-af-bordure bg-af-surface px-3 py-2.5 text-[15px] text-af-encre focus-visible:outline-2 focus-visible:outline-af-chocolat"
        :placeholder="estVideo ? 'Un proverbe baoulé, dit par ma mère' : t('jeu.deposer.legende_placeholder')"
      >
    </label>

    <!-- Récit et année (collection « Mémoire des familles », feature 019) -->
    <template v-if="avecRecit">
      <label class="flex flex-col gap-1.5">
        <span class="flex justify-between gap-3 text-[14px]/[1.4] font-bold text-af-encre">
          <span>Récit<template v-if="recitRequis"> (obligatoire)</template></span>
          <span class="font-normal" :class="recitHorsBornes ? 'text-af-live' : 'text-af-atone'">{{ recitLongueur }} / {{ RECIT_MAX }}</span>
        </span>
        <textarea
          v-model="recit"
          rows="5"
          :maxlength="RECIT_MAX"
          class="rounded-lg border border-af-bordure bg-af-surface px-3 py-2.5 text-[15px]/[1.5] text-af-encre focus-visible:outline-2 focus-visible:outline-af-chocolat"
          placeholder="Qui sont ces personnes, où et quand la photo a-t-elle été prise, quelle histoire raconte-t-elle ?"
        />
        <span class="text-[13px]/[1.4] text-af-corps">Entre {{ RECIT_MIN }} et {{ RECIT_MAX }} signes.</span>
      </label>

      <label class="flex flex-col gap-1.5">
        <span class="text-[14px]/[1.4] font-bold text-af-encre">Année approximative de la photo <span class="font-normal text-af-atone">(facultatif)</span></span>
        <input
          v-model="annee"
          type="number"
          inputmode="numeric"
          min="1850"
          :max="anneeCourante"
          class="w-40 rounded-lg border border-af-bordure bg-af-surface px-3 py-2.5 text-[15px] text-af-encre focus-visible:outline-2 focus-visible:outline-af-chocolat"
          placeholder="1965"
        >
      </label>
    </template>

    <p v-if="memoire" class="flex items-start gap-2 rounded-lg bg-af-orange/10 px-3 py-2.5 text-[13px]/[1.5] text-af-encre">
      <font-awesome-icon icon="fa-solid fa-handshake" class="mt-0.5 text-af-chocolat" />
      Si des personnes encore vivantes figurent sur la photo, demandez-leur leur accord avant de la déposer.
    </p>

    <p class="flex items-start gap-2 text-[13px]/[1.5] text-af-corps">
      <font-awesome-icon icon="fa-solid fa-circle-info" class="mt-0.5 text-af-atone" />
      {{ estVideo ? 'Votre vidéo sera relue par l\'équipe avant publication. Vous serez prévenu de la décision.' : t('jeu.deposer.relecture') }}
    </p>

    <p v-if="envoi && estVideo && fichier" class="text-[13px]/[1.4] text-af-corps" aria-live="polite">
      Envoi de la vidéo en cours : cela peut prendre un moment.
    </p>
    <p v-if="erreur" class="text-[14px]/[1.4] text-af-live" role="alert">{{ erreur }}</p>

    <div class="flex justify-end gap-3">
      <AfricansBouton v-if="remplace" variante="secondaire" @click="$emit('annuler')">{{ t('commun.actions.annuler') }}</AfricansBouton>
      <AfricansBouton type="submit" icone="fa-solid fa-paper-plane" :desactive="envoi || (!fichier && !remplace)" :tourne="envoi">
        {{ remplace ? t('jeu.deposer.envoyer_relecture') : t('jeu.deposer.deposer') }}
      </AfricansBouton>
    </div>
  </form>
</template>

<script setup lang="ts">
import { messageErreurJeu } from '~/composables/useJeu'
import type { ConcoursPublicAPI, MaParticipationAPI } from '~/composables/useConcours'

/**
 * Dépôt d'une participation de concours : une photo (feature 014) ou une
 * vidéo (spec 015), avec récit et année pour « Mémoire des familles »
 * (feature 019). Le serveur contrôle tout (format, durée mesurée, poids,
 * longueur du récit) ; ses messages d'erreur sont affichés tels quels, ils
 * disent quoi corriger. Les contrôles faits ici évitent seulement d'envoyer
 * 100 Mo pour se les voir refuser.
 */
const props = defineProps<{
  concoursId: string
  format?: ConcoursPublicAPI['format']
  collection?: ConcoursPublicAPI['collection']
  recitRequis?: boolean
  /** Participation remplacée (en attente ou refusée), le cas échéant. */
  remplace?: MaParticipationAPI | null
}>()

const emit = defineEmits<{ depose: [participation: MaParticipationAPI], annuler: [] }>()

const { t } = useI18n()
const RECIT_MIN = 40
const RECIT_MAX = 2000
const VIDEO_POIDS_MAX = 100 * 1024 * 1024
const VIDEO_DUREE_MAX_S = 60

const { deposer, remplacer } = useConcours()

const estVideo = computed(() => props.format === 'video')
const memoire = computed(() => props.collection === 'memoire_familles')
const avecRecit = computed(() => !!props.recitRequis || memoire.value)
const anneeCourante = new Date().getFullYear()

const fichier = ref<File | null>(null)
const apercu = ref<string | null>(props.remplace ? urlMedia(props.remplace.media_url) : null)
const posterRemplace = computed(() => fichier.value ? null : urlMedia(props.remplace?.vignette_url))
const legende = ref(props.remplace?.legende ?? '')
const recit = ref(props.remplace?.recit ?? '')
const annee = ref<number | string>(props.remplace?.annee ?? '')
const lecteur = ref<HTMLVideoElement | null>(null)
const duree = ref(0)
const apercuS = ref(0)
const avertissement = ref('')
const envoi = ref(false)
const erreur = ref('')

const recitLongueur = computed(() => recit.value.trim().length)
const recitHorsBornes = computed(() =>
  (recitLongueur.value > 0 || !!props.recitRequis) && (recitLongueur.value < RECIT_MIN || recitLongueur.value > RECIT_MAX))

const choisir = (e: Event) => {
  const f = (e.target as HTMLInputElement).files?.[0] ?? null
  fichier.value = f
  duree.value = 0
  apercuS.value = 0
  avertissement.value = ''
  if (apercu.value?.startsWith('blob:')) URL.revokeObjectURL(apercu.value)
  apercu.value = f ? URL.createObjectURL(f) : (props.remplace ? urlMedia(props.remplace.media_url) : null)
  if (f && estVideo.value && f.size > VIDEO_POIDS_MAX) {
    avertissement.value = 'Cette vidéo dépasse 100 Mo : elle sera refusée. Raccourcissez-la ou réduisez sa qualité.'
  }
}

const metadonneesChargees = () => {
  const v = lecteur.value
  if (!v || !fichier.value) return
  duree.value = Number.isFinite(v.duration) ? Math.floor(v.duration * 10) / 10 : 0
  if (duree.value > VIDEO_DUREE_MAX_S + 0.5) {
    avertissement.value = `Cette vidéo dure ${Math.round(duree.value)} secondes : 60 secondes au plus sont acceptées.`
  }
}

/** Le curseur déplace la vidéo à l'image choisie, sans la lancer. */
const positionner = () => {
  const v = lecteur.value
  if (!v) return
  v.pause()
  v.currentTime = apercuS.value
}

const envoyer = async () => {
  erreur.value = ''
  if (avecRecit.value && recitHorsBornes.value) {
    erreur.value = recitLongueur.value === 0
      ? `Récit : il est obligatoire pour ce concours (${RECIT_MIN} signes au moins).`
      : `Récit : entre ${RECIT_MIN} et ${RECIT_MAX} signes.`
    return
  }
  if (fichier.value && estVideo.value && fichier.value.size > VIDEO_POIDS_MAX) {
    erreur.value = 'Vidéo : 100 Mo au plus.'
    return
  }
  const anneeSaisie = annee.value === '' || annee.value == null ? null : Number(annee.value)
  const donnees = {
    photo: estVideo.value ? null : fichier.value,
    video: estVideo.value ? fichier.value : null,
    legende: legende.value.trim(),
    // Envoyé seulement si le champ est affiché : vide, il efface l'ancien récit.
    recit: avecRecit.value ? recit.value.trim() : undefined,
    annee: anneeSaisie,
    apercu_s: apercuS.value,
  }
  envoi.value = true
  try {
    const p = props.remplace
      ? await remplacer(props.concoursId, props.remplace.id, donnees)
      : await deposer(props.concoursId, donnees)
    if (p) emit('depose', p)
  }
  catch (e) {
    erreur.value = messageErreurJeu(e, estVideo.value ? 'Votre vidéo n\'a pas pu être envoyée.' : t('jeu.deposer.echec'))
  }
  finally {
    envoi.value = false
  }
}

onBeforeUnmount(() => { if (apercu.value?.startsWith('blob:')) URL.revokeObjectURL(apercu.value) })
</script>
