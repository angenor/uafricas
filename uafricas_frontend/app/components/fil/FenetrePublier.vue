<template>
  <AfricansModale :model-value="modelValue" :titre="t('accueil.publier.titre')" @update:model-value="fermer">
    <div class="flex flex-col gap-4" @dragover.prevent @drop.prevent="ajouter($event.dataTransfer?.files)">
      <!-- Qui publie, avec l'humeur et le lieu choisis. -->
      <div class="flex items-center gap-3">
        <AfricansAvatar :nom="moi.nom" :src="moi.photo" :taille="44" />
        <div class="min-w-0">
          <p class="text-[15px]/[1.4] font-semibold text-af-encre">
            {{ humeur ? t('accueil.publier.vous_humeur', { humeur: t(`accueil.animaux.noms.${humeur}`) }) : t('accueil.publier.vous') }}
            <span v-if="pays" class="font-normal text-af-atone">({{ nomPays(pays) }})</span>
          </p>
          <p class="text-[12px]/[1.4] text-af-atone">{{ t('accueil.publier.sur_le_fil') }}</p>
        </div>
        <FilAnimal v-if="humeur" :nom="humeur" :taille="36" class="ms-auto" />
      </div>

      <div class="border-b border-af-bordure pb-2">
        <FilChampMentions
          ref="champ"
          v-model="texte"
          v-model:mentions="mentions"
          :label="t('accueil.publier.message')"
          :placeholder="t('accueil.publier.placeholder')"
          :rows="photos.length || video ? 2 : 4"
          :maxlength="TEXTE_MAX"
        />
        <p class="text-end text-[12px]/[1.4] tabular-nums" :class="reste < 40 ? 'text-af-chocolat' : 'text-af-atone'" aria-live="polite">
          {{ t('accueil.publier.reste', { n: reste }, reste) }}
        </p>
      </div>

      <!-- Photos : chacune avec sa description, pour qui ne la voit pas. -->
      <ul v-if="photos.length" class="grid gap-3" :class="photos.length > 1 ? 'grid-cols-2' : 'grid-cols-1'">
        <li v-for="(p, i) in photos" :key="p.apercu" class="flex flex-col gap-1.5">
          <div class="relative overflow-hidden rounded bg-af-bordure" :class="photos.length > 1 ? 'aspect-square' : 'aspect-[16/10]'">
            <img :src="p.apercu" alt="" class="size-full object-cover">
            <button
              type="button"
              class="absolute end-2 top-2 grid size-8 place-items-center rounded-full bg-black/65 text-white"
              :aria-label="t('accueil.publier.retirer_photo', { n: i + 1 })"
              @click="retirerPhoto(i)"
            >
              <font-awesome-icon icon="fa-solid fa-xmark" />
            </button>
          </div>
          <input
            v-model="p.alt"
            maxlength="140"
            :aria-label="t('accueil.publier.decrire_photo_label', { n: i + 1 })"
            :placeholder="t('accueil.publier.decrire_photo')"
            class="w-full rounded-sm border border-af-bordure px-2 py-1.5 text-[13px]/[1.4] text-af-encre placeholder:text-af-atone focus:border-af-chocolat focus:outline-none"
          >
        </li>
      </ul>

      <div v-if="video" class="relative overflow-hidden rounded bg-af-encre">
        <video :src="video.apercu" controls playsinline preload="metadata" class="max-h-[360px] w-full" :aria-label="t('accueil.publier.votre_video')" />
        <button
          type="button"
          class="absolute end-2 top-2 grid size-8 place-items-center rounded-full bg-black/65 text-white"
          :aria-label="t('accueil.publier.retirer_video')"
          @click="retirerVideo"
        >
          <font-awesome-icon icon="fa-solid fa-xmark" />
        </button>
      </div>

      <div v-if="lienVu" class="relative overflow-hidden rounded border border-af-bordure">
        <FilLecteurLienVideo :lien="lienVu" />
        <button
          type="button"
          class="absolute end-2 top-2 grid size-8 place-items-center rounded-full bg-black/65 text-white"
          :aria-label="t('accueil.publier.retirer_apercu')"
          @click="retirerLien"
        >
          <font-awesome-icon icon="fa-solid fa-xmark" />
        </button>
      </div>

      <p v-if="souci" class="text-[14px]/[1.4] text-af-faux" role="alert">{{ souci }}</p>

      <!-- Ce qu'on ajoute au message, puis « Publier ». -->
      <div class="flex flex-wrap items-center gap-1">
        <label
          class="inline-flex cursor-pointer items-center gap-2 rounded px-2.5 py-2 text-[14px]/[1.4] text-af-encre hover:bg-af-fond focus-within:outline-2 focus-within:outline-af-chocolat"
          :class="plein ? 'pointer-events-none opacity-40' : ''"
        >
          <font-awesome-icon icon="fa-solid fa-photo-film" class="text-af-chocolat" />
          {{ t('accueil.publier.photo_video') }}
          <input
            type="file"
            accept="image/jpeg,image/png,image/webp,video/*"
            multiple
            class="sr-only"
            :disabled="plein"
            @change="choisirFichiers"
          >
        </label>
        <button type="button" :aria-expanded="montre === 'humeur'" class="inline-flex items-center gap-2 rounded px-2.5 py-2 text-[14px]/[1.4] text-af-encre hover:bg-af-fond" @click="montrer('humeur')">
          <FilAnimal nom="jaime" :taille="20" />
          {{ t('accueil.publier.humeur') }}
        </button>
        <button type="button" :aria-expanded="montre === 'pays'" class="inline-flex items-center gap-2 rounded px-2.5 py-2 text-[14px]/[1.4] text-af-encre hover:bg-af-fond" @click="montrer('pays')">
          <font-awesome-icon icon="fa-solid fa-location-dot" class="text-af-chocolat" />
          {{ t('accueil.publier.lieu') }}
        </button>
        <button
          type="button"
          :aria-expanded="montre === 'lien'"
          class="inline-flex items-center gap-2 rounded px-2.5 py-2 text-[14px]/[1.4] text-af-encre hover:bg-af-fond"
          :class="photos.length || video ? 'pointer-events-none opacity-40' : ''"
          :disabled="!!photos.length || !!video"
          @click="montrer('lien')"
        >
          <font-awesome-icon icon="fa-solid fa-link" class="text-af-chocolat" />
          {{ t('accueil.publier.lien') }}
        </button>
      </div>

      <div v-if="montre === 'humeur'" role="group" :aria-label="t('accueil.publier.humeur_groupe')" class="flex flex-wrap items-center gap-1">
        <button
          v-for="h in (tousLesAnimaux ? ANIMAUX : HUMEURS)"
          :key="h"
          type="button"
          :aria-pressed="humeur === h"
          :aria-label="t(`accueil.animaux.noms.${h}`)"
          :title="t(`accueil.animaux.noms.${h}`)"
          class="flex flex-col items-center gap-0.5 rounded p-1.5 transition-colors duration-150"
          :class="humeur === h ? 'bg-af-fond outline-2 outline-af-chocolat' : 'hover:bg-af-fond'"
          @click="humeur = humeur === h ? '' : h; montre = ''"
        >
          <FilAnimal :nom="h" :taille="36" />
          <span v-if="tousLesAnimaux" class="text-[11px]/[1.2] text-af-atone">{{ t(`accueil.animaux.noms.${h}`) }}</span>
        </button>
        <button
          v-if="!tousLesAnimaux"
          type="button"
          class="grid size-12 place-items-center rounded-full border border-af-bordure text-af-atone"
          :aria-label="t('accueil.publier.tous_animaux')"
          :title="t('accueil.publier.tous_animaux')"
          @click="tousLesAnimaux = true"
        >
          <font-awesome-icon icon="fa-solid fa-plus" />
        </button>
      </div>

      <div v-if="montre === 'pays'" class="flex items-center gap-3">
        <label class="sr-only" :for="idPays">{{ t('accueil.publier.pays') }}</label>
        <select
          :id="idPays"
          v-model="pays"
          class="w-full rounded border border-af-bordure bg-af-surface px-3 py-2 text-[15px]/[1.4] text-af-encre focus:border-af-chocolat focus:outline-none"
          @change="montre = ''"
        >
          <option value="">{{ t('accueil.publier.choisir_pays') }}</option>
          <option v-for="p in listePays" :key="p.iso" :value="p.iso">{{ p.nom }}</option>
        </select>
      </div>

      <form v-if="montre === 'lien'" class="flex flex-col gap-1.5" @submit.prevent="collerLien">
        <label class="sr-only" :for="idLien">{{ t('accueil.publier.lien_label') }}</label>
        <div class="flex gap-2">
          <input
            :id="idLien"
            ref="champLien"
            v-model="collage"
            type="url"
            inputmode="url"
            :placeholder="t('accueil.publier.lien_coller')"
            class="min-w-0 flex-1 rounded border border-af-bordure px-3 py-2 text-[15px]/[1.4] text-af-encre placeholder:text-af-atone focus:border-af-chocolat focus:outline-none"
          >
          <button class="rounded border border-af-encre px-4 text-[14px]/[1.4] font-semibold text-af-encre disabled:opacity-40" :disabled="!collage.trim()">
            {{ t('accueil.publier.lien_ajouter') }}
          </button>
        </div>
        <p class="text-[12px]/[1.4] text-af-atone">{{ Object.values(NOMS_RESEAUX).join(' · ') }}</p>
      </form>

      <div class="flex flex-col gap-2 border-t border-af-bordure pt-4">
        <span class="text-[13px]/[1.4] text-af-atone">{{ t('accueil.audience.visible_par') }}</span>
        <FilChoixAudience v-model="audience" />
      </div>

      <AfricaliveProgressionEnvoi v-if="envoi && (video || photos.length)" :pourcent="progression" />

      <div class="flex items-center justify-end gap-6">
        <button type="button" class="text-[15px]/[1.4] font-semibold text-af-chocolat hover:underline" @click="fermer(false)">
          {{ t('commun.actions.annuler') }}
        </button>
        <button
          type="button"
          class="rounded bg-af-chocolat px-5 py-2.5 text-[15px]/[1.4] font-semibold text-af-surface disabled:opacity-40"
          :disabled="vide || envoi"
          @click="publier"
        >
          {{ envoi ? t('commun.etats.envoi') : audience.genre === 'moi' ? t('accueil.publier.garder') : t('accueil.publier.publier') }}
        </button>
      </div>
    </div>
  </AfricansModale>
</template>

<script setup lang="ts">
import { ANIMAUX, type Animal } from '~/utils/reactionsFil'
import { NOMS_PAYS_FR, nomTerritoireLocalise } from '~/utils/carteAfrique'
import { NOMS_RESEAUX, lienDansTexte, reconnaitreLien, type LienVideo } from '~/utils/liensVideo'
import { audienceGardee, type ChoixAudience, type Publication } from '~/composables/usePublications'
import type { MentionChoisie } from './ChampMentions.vue'

const TEXTE_MAX = 600
const PHOTOS_MAX = 4
const PHOTO_POIDS_MAX = 15 * 1024 * 1024
const VIDEO_POIDS_MAX = 200 * 1024 * 1024
const VIDEO_DUREE_MAX_S = 181
/** Les huit humeurs rapides de la maquette ; « + » ouvre les douze. */
const HUMEURS: Animal[] = [...ANIMAUX.slice(0, 7), 'force']

const props = defineProps<{
  modelValue: boolean
  /** Fichiers choisis depuis la case « Photo » avant l'ouverture. */
  fichiers?: File[] | null
  /** Texte de départ (repris d'une saisie ailleurs). */
  texteDepart?: string
}>()
const emit = defineEmits<{ 'update:modelValue': [ouvert: boolean], publiee: [p: Publication] }>()

const { t } = useI18n()
const { localeIntl } = useFormatLocale()
const userStore = useUserStore()
const { publier: envoyer } = usePublications()
const idPays = useId()
const idLien = useId()

const champ = ref<{ focus: () => void } | null>(null)
const champLien = ref<HTMLInputElement | null>(null)
const texte = ref('')
const mentions = ref<MentionChoisie[]>([])
const photos = ref<{ fichier: File, apercu: string, alt: string }[]>([])
const video = ref<{ fichier: File, apercu: string } | null>(null)
const lien = ref<LienVideo | null>(null)
/** Lien trouvé dans le texte dont l'aperçu a été retiré : il reste un lien simple. */
const sansApercu = ref('')
const humeur = ref<Animal | ''>('')
const pays = ref('')
const audience = ref<ChoixAudience>(audienceGardee())
const montre = ref<'' | 'humeur' | 'pays' | 'lien'>('')
const tousLesAnimaux = ref(false)
const collage = ref('')
const souci = ref('')
const envoi = ref(false)
const progression = ref(0)

const moi = computed(() => ({
  nom: userStore.fullName || userStore.displayName || '',
  photo: userStore.user?.photo_url ?? null,
}))
const reste = computed(() => TEXTE_MAX - texte.value.length)
const plein = computed(() => photos.value.length >= PHOTOS_MAX || !!video.value || !!lien.value)
const vide = computed(() => !texte.value.trim() && !photos.value.length && !video.value && !lienVu.value)
const nomPays = (iso: string) => nomTerritoireLocalise(iso, localeIntl.value, NOMS_PAYS_FR[iso])
const listePays = computed(() =>
  Object.keys(NOMS_PAYS_FR).map((iso) => ({ iso, nom: nomPays(iso) })).sort((a, b) => a.nom.localeCompare(b.nom, localeIntl.value)))

/** Le lien collé, sinon le premier lien vidéo trouvé dans le texte. */
const lienVu = computed<LienVideo | null>(() => {
  if (photos.value.length || video.value) return null
  if (lien.value) return lien.value
  const l = lienDansTexte(texte.value)
  return l && l.url !== sansApercu.value ? l : null
})

watch(() => props.modelValue, (ouvert) => {
  if (!ouvert) return
  souci.value = ''
  audience.value = audienceGardee()
  if (props.texteDepart && !texte.value) texte.value = props.texteDepart.slice(0, TEXTE_MAX)
  if (props.fichiers?.length) ajouter(props.fichiers)
  nextTick(() => champ.value?.focus())
}, { immediate: true })

function montrer(quoi: 'humeur' | 'pays' | 'lien') {
  montre.value = montre.value === quoi ? '' : quoi
  if (montre.value === 'lien') nextTick(() => champLien.value?.focus())
}

function choisirFichiers(e: Event) {
  const champFichier = e.target as HTMLInputElement
  ajouter(champFichier.files)
  champFichier.value = ''
}

/** Durée d'une vidéo lue par le navigateur ; `null` s'il ne sait pas la lire (le serveur tranchera). */
function dureeVideo(url: string): Promise<number | null> {
  return new Promise((resolve) => {
    const v = document.createElement('video')
    v.preload = 'metadata'
    v.onloadedmetadata = () => resolve(Number.isFinite(v.duration) ? v.duration : null)
    v.onerror = () => resolve(null)
    v.src = url
  })
}

async function ajouter(liste: FileList | File[] | null | undefined) {
  souci.value = ''
  const fichiers = [...(liste ?? [])]
  if (!fichiers.length) return
  const clip = fichiers.find((f) => f.type.startsWith('video/'))
  if (clip) {
    if (photos.value.length || video.value || lien.value || fichiers.length > 1) {
      souci.value = t('accueil.publier.erreurs.une_video')
      return
    }
    if (clip.size > VIDEO_POIDS_MAX) { souci.value = t('accueil.publier.erreurs.video_lourde'); return }
    const apercu = URL.createObjectURL(clip)
    const duree = await dureeVideo(apercu)
    if (duree !== null && duree > VIDEO_DUREE_MAX_S) {
      URL.revokeObjectURL(apercu)
      souci.value = t('accueil.publier.erreurs.video_longue')
      return
    }
    video.value = { fichier: clip, apercu }
    return
  }
  if (video.value || lien.value) { souci.value = t('accueil.publier.erreurs.une_video'); return }
  for (const f of fichiers) {
    if (photos.value.length >= PHOTOS_MAX) { souci.value = t('accueil.publier.erreurs.quatre'); break }
    if (!['image/jpeg', 'image/png', 'image/webp'].includes(f.type)) { souci.value = t('accueil.publier.erreurs.format_photo'); continue }
    if (f.size > PHOTO_POIDS_MAX) { souci.value = t('accueil.publier.erreurs.photo_lourde'); continue }
    photos.value.push({ fichier: f, apercu: URL.createObjectURL(f), alt: '' })
  }
}

function retirerPhoto(i: number) {
  const [p] = photos.value.splice(i, 1)
  if (p) URL.revokeObjectURL(p.apercu)
}

function retirerVideo() {
  if (video.value) URL.revokeObjectURL(video.value.apercu)
  video.value = null
}

function retirerLien() {
  if (lien.value) lien.value = null
  else if (lienVu.value) sansApercu.value = lienVu.value.url
}

function collerLien() {
  const brut = collage.value.trim()
  if (!brut.startsWith('https://')) { souci.value = t('accueil.publier.erreurs.lien_https'); return }
  const l = reconnaitreLien(brut)
  if (!l) { souci.value = t('accueil.publier.erreurs.lien_inconnu'); return }
  souci.value = ''
  lien.value = l
  collage.value = ''
  montre.value = ''
}

function vider() {
  for (const p of photos.value) URL.revokeObjectURL(p.apercu)
  retirerVideo()
  texte.value = ''
  mentions.value = []
  photos.value = []
  lien.value = null
  sansApercu.value = ''
  humeur.value = ''
  pays.value = ''
  montre.value = ''
  tousLesAnimaux.value = false
  collage.value = ''
  souci.value = ''
  progression.value = 0
}

/** Fermer garde le brouillon (sauf pendant un envoi, qui retient la fenêtre). */
function fermer(ouvert: boolean) {
  if (envoi.value) return
  emit('update:modelValue', ouvert)
}

async function publier() {
  if (vide.value || envoi.value) return
  if (audience.value.genre === 'choix' && !audience.value.cercles.length && !audience.value.personnes.length) {
    souci.value = t('accueil.publier.erreurs.choisir')
    return
  }
  souci.value = ''
  envoi.value = true
  progression.value = 0
  try {
    const p = await envoyer({
      texte: texte.value.trim(),
      humeur: humeur.value,
      pays: pays.value,
      audience: audience.value,
      photos: photos.value.map((x) => ({ fichier: x.fichier, alt: x.alt })),
      video: video.value?.fichier ?? null,
      lien: lienVu.value?.url ?? '',
      mentions: mentions.value,
    }, (n) => { progression.value = n })
    envoi.value = false
    vider()
    emit('publiee', p)
    emit('update:modelValue', false)
  }
  catch (e) {
    souci.value = (e as Error).message
    envoi.value = false
  }
}

onBeforeUnmount(() => {
  for (const p of photos.value) URL.revokeObjectURL(p.apercu)
  if (video.value) URL.revokeObjectURL(video.value.apercu)
})
</script>
