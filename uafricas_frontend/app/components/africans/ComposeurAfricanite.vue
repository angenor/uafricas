<template>
  <AfricansModale
    :model-value="modelValue"
    ton="vert"
    :titre="t('accueil.africanite.titre')"
    :sous-titre="t('accueil.africanite.sous_titre')"
    @update:model-value="fermer"
  >
    <input
      ref="choixFichier"
      type="file"
      class="sr-only"
      accept="image/jpeg,image/png,image/webp,video/mp4,video/quicktime,video/webm"
      tabindex="-1"
      @change="surFichier"
    />

    <!-- 1. Que partager ? Deux tuiles qui se lisent comme deux portes. -->
    <div v-if="!fichier" class="flex flex-col gap-5">
      <p class="text-[16px]/[1.4] font-semibold text-af-encre">{{ t('accueil.africanite.question') }}</p>

      <div class="grid gap-3 sm:grid-cols-2">
        <article class="group flex flex-col overflow-hidden rounded-lg border border-af-bordure bg-af-fond transition-colors duration-150 hover:border-af-chocolat focus-within:outline-2 focus-within:outline-af-chocolat">
          <div class="grid h-28 grid-cols-2 gap-0.5" aria-hidden="true">
            <img src="/fil/envies/djenne.webp" alt="" class="row-span-2 size-full object-cover" />
            <img src="/fil/envies/marche.webp" alt="" class="h-[55px] w-full object-cover" />
            <img src="/fil/envies/thieb.webp" alt="" class="h-[55px] w-full object-cover" />
          </div>
          <div class="flex flex-1 flex-col gap-2 p-4">
            <p class="text-[12px]/[1.4] font-semibold tracking-wide text-af-chocolat uppercase">{{ t('accueil.africanite.moment.surtitre') }}</p>
            <h3 class="text-[22px]/[1.15] text-af-encre">{{ t('accueil.africanite.moment.titre') }}</h3>
            <p class="text-[14px]/[1.4] text-af-corps">{{ t('accueil.africanite.moment.texte') }}</p>
            <p class="flex flex-wrap gap-2 text-[13px] text-af-corps">
              <span class="inline-flex items-center gap-1.5 rounded-sm border border-af-bordure bg-af-surface px-2 py-0.5"><font-awesome-icon icon="fa-solid fa-camera" class="size-3" aria-hidden="true" />{{ t('accueil.africanite.moment.photo') }}</span>
              <span class="inline-flex items-center gap-1.5 rounded-sm border border-af-bordure bg-af-surface px-2 py-0.5"><font-awesome-icon icon="fa-solid fa-play" class="size-3" aria-hidden="true" />{{ t('accueil.africanite.moment.video') }}</span>
            </p>
            <button type="button" class="mt-auto inline-flex min-h-11 items-center justify-center gap-2 rounded bg-af-chocolat px-4 font-semibold text-af-surface transition-colors duration-150 group-hover:bg-af-encre" @click="choisir(null)">
              <font-awesome-icon icon="fa-solid fa-camera" class="size-4" aria-hidden="true" />
              {{ t('accueil.africanite.moment.bouton') }}
            </button>
          </div>
        </article>

        <article class="group flex flex-col overflow-hidden rounded-lg border border-af-bordure bg-af-fond transition-colors duration-150 hover:border-af-chocolat focus-within:outline-2 focus-within:outline-af-chocolat">
          <div class="relative grid h-28 place-items-center bg-af-or/20" aria-hidden="true">
            <span class="grid size-24 place-items-center rounded-full border-2 border-dashed border-af-chocolat/50 bg-af-surface">
              <FilAnimal :nom="animalDuDefi(defiJour)" :taille="72" />
            </span>
            <span v-if="heuresRestantes !== null" class="absolute top-2 end-2 inline-flex items-center gap-1 rounded-sm border border-af-bordure bg-af-surface px-2 py-0.5 text-[12px] font-semibold text-af-encre">
              <font-awesome-icon icon="fa-regular fa-clock" class="size-3" />
              {{ t('accueil.africanite.defi.encore', { n: heuresRestantes }, heuresRestantes) }}
            </span>
          </div>
          <div class="flex flex-1 flex-col gap-2 p-4">
            <p class="text-[12px]/[1.4] font-semibold tracking-wide text-af-chocolat uppercase">{{ t('accueil.africanite.defi.du_jour') }}</p>
            <h3 class="text-[22px]/[1.15] text-af-encre">{{ t(`accueil.africanite.defis.${defiJour}.titre`) }}</h3>
            <p class="text-[14px]/[1.4] text-af-corps">{{ t(`accueil.africanite.defis.${defiJour}.sens`) }}</p>
            <p v-if="infosDefi?.amis.length" class="flex items-center gap-2 text-[13px] text-af-atone">
              <span class="flex">
                <AfricansAvatar v-for="a in infosDefi.amis.slice(0, 3)" :key="a.id" :nom="`${a.prenom ?? ''} ${a.nom ?? ''}`" :src="resoudreMedia(a.photo_url)" :taille="24" class="-me-1.5 ring-2 ring-af-fond" />
              </span>
              {{ t('accueil.africanite.defi.amis', { n: infosDefi.amis.length }, infosDefi.amis.length) }}
            </p>
            <button type="button" class="mt-auto inline-flex min-h-11 items-center justify-center gap-2 rounded bg-af-chocolat px-4 font-semibold text-af-surface transition-colors duration-150 group-hover:bg-af-encre" @click="choisir(defiJour)">
              {{ infosDefi?.moi_releve ? t('accueil.africanite.defi.relever_encore') : t('accueil.africanite.defi.relever') }}
              <font-awesome-icon icon="fa-solid fa-arrow-right" class="size-4 rtl:rotate-180" aria-hidden="true" />
            </button>
          </div>
        </article>
      </div>

      <details class="group/d">
        <summary class="cursor-pointer text-[14px] font-semibold text-af-chocolat underline underline-offset-[3px]">{{ t('accueil.africanite.defis_quoi') }}</summary>
        <ul class="mt-3 grid gap-3">
          <li v-for="d in DEFIS_AFRICANITE" :key="d.id" class="flex items-start gap-3">
            <FilAnimal :nom="d.animal" :taille="36" />
            <p class="text-[14px]/[1.4] text-af-corps">
              <strong class="font-semibold text-af-encre">{{ t(`accueil.africanite.defis.${d.id}.titre`) }}</strong> ·
              {{ t(`accueil.africanite.defis.${d.id}.sens`) }}
              <span class="block text-af-atone">{{ t(`accueil.africanite.defis.${d.id}.aide`) }}</span>
            </p>
          </li>
        </ul>
      </details>

      <div class="flex flex-wrap items-center gap-2">
        <span class="text-[14px] text-af-atone">{{ t('accueil.africanite.autre_defi') }}</span>
        <button
          v-for="d in autresDefis"
          :key="d.id"
          type="button"
          class="inline-flex min-h-10 items-center gap-2 rounded-full border border-af-bordure bg-af-surface ps-1 pe-3 text-[14px] font-semibold text-af-encre transition-colors duration-150 hover:border-af-chocolat"
          @click="choisir(d.id)"
        >
          <FilAnimal :nom="d.animal" :taille="30" />
          {{ t(`accueil.africanite.defis.${d.id}.titre`) }}
        </button>
      </div>

      <button type="button" class="self-start text-[14px] font-semibold text-af-chocolat hover:underline" @click="$emit('duel', defiJour)">
        {{ t('accueil.africanite.plutot_duel', { defi: t(`accueil.africanite.defis.${defiJour}.titre`) }) }}
      </button>

      <p v-if="erreur" role="alert" class="text-[14px] text-af-faux">{{ erreur }}</p>
    </div>

    <!-- 2. Aperçu, légende, publier. -->
    <div v-else class="flex flex-col gap-4">
      <p v-if="duel" class="text-[14px] font-semibold text-af-chocolat">{{ t('accueil.africanite.duel_photo', { defi: t(`accueil.africanite.defis.${duel.defi}.titre`) }) }}</p>
      <p v-else-if="defi" class="inline-flex items-center gap-2 self-start rounded-full border border-af-bordure bg-af-fond ps-1 pe-3 text-[14px] font-semibold text-af-encre">
        <FilAnimal :nom="animalDuDefi(defi)" :taille="28" />
        {{ t('accueil.africanite.defi_choisi', { defi: t(`accueil.africanite.defis.${defi}.titre`) }) }}
      </p>

      <div class="relative overflow-hidden rounded-lg bg-af-encre">
        <img v-if="forme === 'image'" :src="apercu" alt="" class="max-h-[50vh] w-full object-contain" />
        <video v-else :src="apercu" class="max-h-[50vh] w-full" muted playsinline controls />
        <span v-if="forme === 'video' && duree" class="absolute top-2 start-2 inline-flex items-center gap-1 rounded-sm bg-black/70 px-2 py-0.5 text-[13px] font-semibold text-white tabular-nums">
          <font-awesome-icon icon="fa-solid fa-play" class="size-2.5" aria-hidden="true" />{{ t('accueil.africanite.secondes', { n: Math.round(duree) }) }}
        </span>
        <button type="button" class="absolute end-2 bottom-12 rounded-sm bg-af-surface px-3 py-1 text-[14px] font-semibold text-af-chocolat underline underline-offset-[3px]" @click="choixFichier?.click()">
          {{ t('accueil.africanite.changer') }}
        </button>
      </div>
      <p v-if="forme === 'video' && duree && duree > 30.5" class="text-[14px] text-af-corps">
        {{ t('accueil.africanite.video_longue', { duree: dureeLisible }) }}
      </p>

      <FilChampMentions
        v-model="legende"
        v-model:mentions="mentions"
        :label="t('accueil.africanite.legende')"
        :placeholder="t('accueil.africanite.legende_placeholder')"
        :rows="1"
        :maxlength="LEGENDE_MAX_AFRICANITE"
      />

      <AfricaliveProgressionEnvoi v-if="enCours && forme === 'video'" :pourcent="progression" />
      <p v-if="erreur" role="alert" class="text-[14px] text-af-faux">{{ erreur }}</p>
    </div>

    <template v-if="fichier" #actions>
      <p class="me-auto text-[14px] text-af-atone">{{ t('accueil.africanite.vus_24h') }}</p>
      <button
        type="button"
        class="inline-flex min-h-11 items-center gap-2 rounded bg-af-chocolat px-5 font-semibold text-af-surface transition-colors duration-150 hover:bg-af-encre disabled:opacity-50"
        :disabled="enCours"
        @click="publier"
      >
        <font-awesome-icon v-if="enCours" icon="fa-solid fa-spinner" class="size-4 animate-spin" aria-hidden="true" />
        {{ defi || duel ? t('accueil.africanite.defi.relever') : t('commun.actions.publier') }}
      </button>
    </template>
  </AfricansModale>
</template>

<script setup lang="ts">
import type { DuelAPI, DefiDuJourAPI } from '~/composables/useAfricanite'
import { LEGENDE_MAX_AFRICANITE, VIDEO_POIDS_MAX_AFRICANITE } from '~/composables/useAfricanite'
import { DEFIS_AFRICANITE, animalDuDefi, type DefiAfricanite } from '~/utils/defisAfricanite'
import type { MentionChoisie } from '~/components/fil/ChampMentions.vue'

/**
 * « Mon Africanité » (maquette v2, partie 5.3) : partager un moment ou
 * relever un défi, puis l'aperçu et la légende. `duel` : la photo d'un duel
 * fixé (le défi est alors celui du duel).
 */
const props = defineProps<{ modelValue: boolean, duel?: DuelAPI | null, defiDemande?: DefiAfricanite | null }>()
const emit = defineEmits<{ 'update:modelValue': [boolean], publiee: [message: string], duel: [defi: DefiAfricanite] }>()

const { t } = useI18n()
const { publier: envoyer, defiDuJour, resoudreMedia } = useAfricanite()

const choixFichier = ref<HTMLInputElement | null>(null)
const infosDefi = ref<DefiDuJourAPI | null>(null)
const fichier = ref<File | null>(null)
const apercu = ref('')
const forme = ref<'image' | 'video'>('image')
const duree = ref<number | null>(null)
const defi = ref<DefiAfricanite | null>(null)
const legende = ref('')
const mentions = ref<MentionChoisie[]>([])
const enCours = ref(false)
const progression = ref(0)
const erreur = ref('')

const defiJour = computed<DefiAfricanite>(() => infosDefi.value?.defi ?? 'mode')
const autresDefis = computed(() => DEFIS_AFRICANITE.filter(d => d.id !== defiJour.value))
const heuresRestantes = computed(() => {
  if (!infosDefi.value) return null
  return Math.max(1, Math.ceil((new Date(infosDefi.value.fin_at).getTime() - Date.now()) / 3_600_000))
})
const dureeLisible = computed(() => {
  const s = Math.round(duree.value ?? 0)
  return `${Math.floor(s / 60)} min ${String(s % 60).padStart(2, '0')}`
})

function choisir(d: DefiAfricanite | null) {
  defi.value = d
  erreur.value = ''
  choixFichier.value?.click()
}

function viderFichier() {
  if (apercu.value) URL.revokeObjectURL(apercu.value)
  fichier.value = null
  apercu.value = ''
  duree.value = null
}

/** La durée d'une vidéo, lue par le navigateur ; `null` s'il ne la lit pas. */
function lireDuree(url: string): Promise<number | null> {
  return new Promise((resolve) => {
    const v = document.createElement('video')
    v.preload = 'metadata'
    v.onloadedmetadata = () => resolve(Number.isFinite(v.duration) ? v.duration : null)
    v.onerror = () => resolve(null)
    v.src = url
  })
}

async function surFichier(e: Event) {
  const f = (e.target as HTMLInputElement).files?.[0]
  ;(e.target as HTMLInputElement).value = ''
  if (!f) return
  erreur.value = ''
  const video = f.type.startsWith('video/')
  if (video && f.size > VIDEO_POIDS_MAX_AFRICANITE) {
    erreur.value = t('accueil.africanite.erreurs.trop_lourde')
    return
  }
  const url = URL.createObjectURL(f)
  if (video) {
    const d = await lireDuree(url)
    if (d === null) {
      URL.revokeObjectURL(url)
      erreur.value = t('accueil.africanite.erreurs.illisible')
      return
    }
    duree.value = d
  }
  if (apercu.value) URL.revokeObjectURL(apercu.value)
  fichier.value = f
  forme.value = video ? 'video' : 'image'
  apercu.value = url
}

async function publier() {
  if (!fichier.value || enCours.value) return
  enCours.value = true
  erreur.value = ''
  progression.value = 0
  try {
    const d = props.duel?.defi ?? defi.value
    const r = await envoyer(
      { fichier: fichier.value, forme: forme.value, legende: legende.value, defi: d, duelId: props.duel?.id ?? null },
      (p) => { progression.value = p },
    )
    const message = r.en_preparation
      ? t('accueil.africanite.toasts.preparation')
      : d
        ? t('accueil.africanite.toasts.defi', { defi: t(`accueil.africanite.defis.${d}.titre`) })
        : t('accueil.africanite.toasts.en_ligne')
    emit('publiee', message)
    emit('update:modelValue', false)
  }
  catch (e) {
    erreur.value = e instanceof Error ? e.message : t('accueil.africanite.erreurs.envoi')
  }
  finally {
    enCours.value = false
  }
}

function fermer(v: boolean) {
  if (!v && enCours.value) return
  emit('update:modelValue', v)
}

watch(() => props.modelValue, async (ouvert) => {
  if (!ouvert) {
    viderFichier()
    defi.value = null
    legende.value = ''
    mentions.value = []
    erreur.value = ''
    return
  }
  // Ouvert depuis un défi ou un duel : droit au fichier, tout de suite (le
  // navigateur n'ouvre le choix de fichier que juste après un geste).
  if (props.duel) choisir(props.duel.defi)
  else if (props.defiDemande) choisir(props.defiDemande)
  try { infosDefi.value = await defiDuJour() }
  catch { infosDefi.value = null }
})
</script>
