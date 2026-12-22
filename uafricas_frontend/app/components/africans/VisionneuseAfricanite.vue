<template>
  <Teleport to="body">
    <Transition
      enter-active-class="transition duration-150 ease-out"
      enter-from-class="opacity-0"
      leave-active-class="transition duration-100 ease-in"
      leave-to-class="opacity-0"
    >
      <div
        v-if="modelValue && groupe && statut"
        ref="boite"
        class="fixed inset-0 z-100 flex justify-center bg-black/95 font-af"
        role="dialog"
        aria-modal="true"
        tabindex="-1"
        :aria-label="t('coquille.visionneuse.aria', { nom: `${groupe.prenom} ${groupe.nom}` })"
      >
        <div class="flex h-full w-full max-w-[560px] flex-col">
          <!-- Une barre par statut de l'auteur. -->
          <div class="flex gap-1 px-3 pt-3">
            <span v-for="(a, i) in groupe.africanites" :key="a.id" class="h-1 flex-1 overflow-hidden rounded-full bg-white/30">
              <span
                class="block h-full rounded-full bg-white"
                :style="{ width: i < index ? '100%' : i === index ? `${progression}%` : '0%' }"
              />
            </span>
          </div>

          <header class="flex items-center gap-3 px-4 py-3">
            <AfricansAvatar :nom="`${groupe.prenom} ${groupe.nom}`" :src="resoudreMedia(groupe.photo_url)" :taille="40" />
            <div class="min-w-0 flex-1">
              <p class="truncate text-[15px]/[1.3] font-semibold text-white">
                {{ groupe.est_moi ? t('coquille.africanites.vous') : `${groupe.prenom} ${groupe.nom}` }}
              </p>
              <p class="text-[13px]/[1.3] text-white/70">{{ quand }}</p>
            </div>
            <button
              v-if="statut.forme === 'video' && statut.media_url"
              type="button"
              class="grid size-10 place-items-center rounded-full text-white hover:bg-white/15"
              :aria-label="muet ? t('accueil.africanite.son_activer') : t('accueil.africanite.son_couper')"
              :aria-pressed="!muet"
              @click="basculerSon"
            >
              <font-awesome-icon :icon="muet ? 'fa-solid fa-volume-xmark' : 'fa-solid fa-volume-high'" />
            </button>
            <button type="button" class="grid size-10 place-items-center rounded-full text-white hover:bg-white/15" :aria-label="t('commun.actions.fermer')" @click="fermer">
              <font-awesome-icon icon="fa-solid fa-xmark" class="text-xl" />
            </button>
          </header>

          <!-- Le statut. Toucher à gauche recule, à droite avance ; appuyer longtemps met en pause. -->
          <div
            class="relative flex-1 touch-none overflow-hidden select-none"
            @pointerdown="appuyer"
            @pointerup="relacher"
            @pointercancel="relacher(null)"
            @pointerleave="enPause && relacher(null)"
          >
            <div class="absolute inset-0 grid place-items-center">
              <img v-if="statut.forme === 'image' && statut.media_url" :src="resoudreMedia(statut.media_url) ?? ''" alt="" class="max-h-full max-w-full object-contain" draggable="false" />
              <video
                v-else-if="statut.forme === 'video' && statut.media_url"
                ref="lecteur"
                :key="statut.id"
                :src="resoudreMedia(statut.media_url) ?? ''"
                :poster="resoudreMedia(statut.vignette_url) ?? undefined"
                class="max-h-full max-w-full"
                playsinline
                :muted="muet"
                @timeupdate="surTemps"
                @ended="suivant"
                @loadedmetadata="lancerVideo"
              />
              <div v-else-if="statut.forme === 'texte'" class="grid size-full max-w-lg place-items-center p-10 text-center" :style="{ backgroundColor: statut.couleur_fond || '#A74916' }">
                <p class="text-[24px]/[1.4] font-bold whitespace-pre-line text-white">{{ statut.texte }}</p>
              </div>
              <p v-else-if="statut.en_preparation" class="max-w-xs px-6 text-center text-[16px]/[1.4] text-white">
                <font-awesome-icon icon="fa-solid fa-spinner" class="mb-3 size-6 animate-spin" aria-hidden="true" /><br />
                {{ t('accueil.africanite.preparation') }}
              </p>
            </div>
            <p v-if="statut.defi" class="absolute top-3 start-3 inline-flex items-center gap-1.5 rounded-full bg-black/60 py-0.5 ps-1 pe-3 text-[13px] font-semibold text-white">
              <FilAnimal :nom="animalDuDefi(statut.defi)" :taille="24" />
              ✦ {{ t(`accueil.africanite.defis.${statut.defi}.titre`) }}
            </p>
            <p v-if="enPause" class="absolute inset-x-0 top-1/2 text-center text-[14px] font-semibold text-white/80" aria-live="polite">{{ t('accueil.africanite.en_pause') }}</p>
          </div>

          <p v-if="statut.legende" class="px-5 pt-3 text-center text-[16px]/[1.4] text-white">{{ statut.legende }}</p>

          <!-- Sous le mien : vu par, retirer. Sous celui d'un ami : réagir, répondre. -->
          <footer class="px-4 pt-3 pb-5">
            <div v-if="groupe.est_moi" class="flex items-center justify-between gap-3 text-[14px]">
              <span class="text-white/80">
                <font-awesome-icon icon="fa-solid fa-eye" class="me-1.5" aria-hidden="true" />
                {{ t('accueil.africanite.vu_par', { n: statut.nombre_vues ?? 0 }, statut.nombre_vues ?? 0) }}
                <template v-if="statut.reactions.total"> · {{ t('accueil.animaux.nombre', { nb: statut.reactions.total }, statut.reactions.total) }}</template>
              </span>
              <button v-if="!confirmer" type="button" class="font-semibold text-af-orange underline underline-offset-[3px]" @click="confirmer = true; pause()">{{ t('accueil.africanite.retirer') }}</button>
              <span v-else class="flex gap-3">
                <button type="button" class="font-semibold text-white underline" @click="retirerStatut">{{ t('accueil.africanite.retirer_oui') }}</button>
                <button type="button" class="text-white/80" @click="confirmer = false; reprendre()">{{ t('commun.actions.annuler') }}</button>
              </span>
            </div>
            <div v-else class="flex flex-col gap-3">
              <div class="rounded-lg bg-af-surface px-3 py-1">
                <FilReactionsStatut :id="statut.id" :resume="statut.reactions" />
              </div>
              <form class="flex gap-2" @submit.prevent="envoyerReponse">
                <label :for="idReponse" class="sr-only">{{ t('accueil.africanite.repondre_a', { nom: groupe.prenom }) }}</label>
                <input
                  :id="idReponse"
                  v-model="reponse"
                  type="text"
                  maxlength="2000"
                  class="min-h-11 flex-1 rounded-full border border-white/30 bg-black/40 px-4 text-[15px] text-white placeholder:text-white/60 focus:border-white focus:outline-none"
                  :placeholder="t('accueil.africanite.repondre_a', { nom: groupe.prenom })"
                  @focus="pause"
                  @blur="!reponse && reprendre()"
                />
                <button type="submit" class="grid size-11 place-items-center rounded-full bg-af-chocolat text-af-surface disabled:opacity-50" :disabled="!reponse.trim() || envoi" :aria-label="t('accueil.africanite.envoyer')">
                  <font-awesome-icon icon="fa-solid fa-paper-plane" class="size-4 rtl:-scale-x-100" />
                </button>
              </form>
            </div>
            <p class="sr-only" aria-live="polite">{{ annonce }}</p>
            <p v-if="annonce" class="mt-2 text-center text-[14px] text-white/90">{{ annonce }}</p>
          </footer>
        </div>
      </div>
    </Transition>
  </Teleport>
</template>

<script setup lang="ts">
import type { AuteurAfricanitesAPI } from '~/composables/useAfricanite'
import { animalDuDefi } from '~/utils/defisAfricanite'

/**
 * La visionneuse (maquette v2, partie 5.4) : photo 6 s, vidéo sa durée (30 s
 * au plus), barres de progression, passage seul au statut suivant puis à
 * l'ami suivant non vu ; appui long = pause, gauche / droite, flèches, Échap.
 */
const props = defineProps<{ modelValue: boolean, groupes: AuteurAfricanitesAPI[], auteurInitial: string | null }>()
const emit = defineEmits<{ 'update:modelValue': [boolean], vue: [id: string], retire: [id: string], message: [texte: string] }>()

const { t } = useI18n()
const { resoudreMedia, retirer, repondre, messageDe } = useAfricanite()

const PHOTO_MS = 6000
const PAS_MS = 50
const APPUI_LONG_MS = 250
const CLE_MUET = 'uafricas_africanite_muet'

const boite = ref<HTMLElement | null>(null)
const lecteur = ref<HTMLVideoElement | null>(null)
const indexGroupe = ref(0)
const index = ref(0)
const progression = ref(0)
const enPause = ref(false)
const muet = ref(false)
const confirmer = ref(false)
const reponse = ref('')
const envoi = ref(false)
const annonce = ref('')
const idReponse = useId()
let minuteur: ReturnType<typeof setInterval> | null = null
let appuiDebut = 0
let appuiMinuteur: ReturnType<typeof setTimeout> | null = null

const groupe = computed(() => props.groupes[indexGroupe.value])
const statut = computed(() => groupe.value?.africanites[index.value])

const quand = computed(() => {
  const a = statut.value
  if (!a) return ''
  const ms = Date.now() - new Date(a.created_at).getTime()
  const heures = Math.floor(ms / 3_600_000)
  if (heures < 1) return t('coquille.visionneuse.il_y_a_minutes', { n: Math.max(1, Math.floor(ms / 60_000)) })
  return t('commun.temps.il_y_a_heures', { n: heures })
})

function arreter() {
  if (minuteur) clearInterval(minuteur)
  minuteur = null
}

/** Photo et texte : chronométrés. La vidéo avance sur son propre temps. */
function demarrer() {
  arreter()
  progression.value = 0
  if (statut.value?.forme === 'video') return
  minuteur = setInterval(() => {
    if (enPause.value) return
    progression.value += (PAS_MS / PHOTO_MS) * 100
    if (progression.value >= 100) suivant()
  }, PAS_MS)
}

async function lancerVideo() {
  const v = lecteur.value
  if (!v || enPause.value) return
  try { await v.play() }
  catch {
    // Le navigateur refuse le son sans geste : on démarre sans le son.
    muet.value = true
    v.muted = true
    try { await v.play() }
    catch { /* lecture impossible : l'utilisateur avancera à la main */ }
  }
}

function surTemps() {
  const v = lecteur.value
  if (!v) return
  const fin = Math.min(v.duration || 30, 30)
  progression.value = Math.min(100, (v.currentTime / fin) * 100)
  if (v.currentTime >= 30) suivant()
}

function basculerSon() {
  muet.value = !muet.value
  if (lecteur.value) lecteur.value.muted = muet.value
  try { localStorage.setItem(CLE_MUET, muet.value ? '1' : '0') }
  catch { /* stockage indisponible */ }
}

function pause() {
  enPause.value = true
  lecteur.value?.pause()
}

function reprendre() {
  enPause.value = false
  if (lecteur.value && statut.value?.forme === 'video') lancerVideo()
}

function appuyer(e: PointerEvent) {
  if ((e.target as HTMLElement).closest('button, input, a')) return
  appuiDebut = Date.now()
  appuiMinuteur = setTimeout(pause, APPUI_LONG_MS)
}

/** Un appui court avance ou recule selon le côté ; un appui long a mis en pause. */
function relacher(e: PointerEvent | null) {
  if (appuiMinuteur) clearTimeout(appuiMinuteur)
  appuiMinuteur = null
  if (!appuiDebut) return
  const court = Date.now() - appuiDebut < APPUI_LONG_MS
  appuiDebut = 0
  if (enPause.value && !confirmer.value && !reponse.value) reprendre()
  if (!court || !e) return
  const cadre = (e.currentTarget as HTMLElement).getBoundingClientRect()
  const x = e.clientX - cadre.left
  const rtl = document.documentElement.dir === 'rtl'
  const aGauche = x < cadre.width / 3
  if (aGauche !== rtl) precedent()
  else suivant()
}

function fermer() {
  arreter()
  emit('update:modelValue', false)
}

/** Le prochain ami qui a du nouveau, sinon le suivant, sinon fin. */
function suivant() {
  const g = groupe.value
  if (!g) return fermer()
  if (index.value < g.africanites.length - 1) {
    index.value += 1
    return
  }
  const apres = props.groupes.findIndex((x, i) => i > indexGroupe.value && x.a_du_nouveau)
  const prochain = apres >= 0 ? apres : indexGroupe.value + 1
  if (prochain >= props.groupes.length) return fermer()
  indexGroupe.value = prochain
  index.value = 0
}

function precedent() {
  if (index.value > 0) index.value -= 1
  else if (indexGroupe.value > 0) {
    indexGroupe.value -= 1
    index.value = Math.max(0, (groupe.value?.africanites.length ?? 1) - 1)
  }
  else demarrer()
}

function surTouche(e: KeyboardEvent) {
  if ((e.target as HTMLElement)?.tagName === 'INPUT') {
    if (e.key === 'Escape') (e.target as HTMLElement).blur()
    return
  }
  const rtl = document.documentElement.dir === 'rtl'
  if (e.key === 'Escape') fermer()
  else if (e.key === 'ArrowRight') (rtl ? precedent : suivant)()
  else if (e.key === 'ArrowLeft') (rtl ? suivant : precedent)()
  else if (e.key === ' ') { e.preventDefault(); (enPause.value ? reprendre : pause)() }
}

async function retirerStatut() {
  const a = statut.value
  if (!a) return
  try {
    await retirer(a.id)
    emit('retire', a.id)
    emit('message', t('accueil.africanite.toasts.retire'))
    confirmer.value = false
    fermer()
  }
  catch (e) {
    annonce.value = messageDe(e, t('accueil.africanite.erreurs.envoi'))
  }
}

async function envoyerReponse() {
  const a = statut.value
  const g = groupe.value
  if (!a || !g || !reponse.value.trim() || envoi.value) return
  envoi.value = true
  try {
    await repondre(a.id, reponse.value.trim())
    reponse.value = ''
    annonce.value = t('accueil.africanite.reponse_envoyee', { nom: g.prenom })
    reprendre()
  }
  catch (e) {
    annonce.value = messageDe(e, t('accueil.africanite.erreurs.envoi'))
  }
  finally {
    envoi.value = false
  }
}

// Vu à l'AFFICHAGE : fermer au milieu laisserait des statuts regardés comme non vus.
watch(statut, (a) => {
  if (!a) return
  confirmer.value = false
  annonce.value = ''
  enPause.value = false
  demarrer()
  if (!a.vue && !groupe.value?.est_moi) emit('vue', a.id)
}, { immediate: true })

watch(() => props.modelValue, async (ouvert) => {
  if (import.meta.server) return
  if (ouvert) {
    try { muet.value = localStorage.getItem(CLE_MUET) === '1' }
    catch { muet.value = false }
    const depart = props.groupes.findIndex(g => g.auteur_id === props.auteurInitial)
    indexGroupe.value = depart >= 0 ? depart : 0
    index.value = 0
    document.addEventListener('keydown', surTouche)
    document.body.style.overflow = 'hidden'
    demarrer()
    await nextTick()
    boite.value?.focus()
  }
  else {
    document.removeEventListener('keydown', surTouche)
    document.body.style.overflow = ''
    arreter()
  }
})

onUnmounted(() => {
  if (import.meta.server) return
  document.removeEventListener('keydown', surTouche)
  document.body.style.overflow = ''
  arreter()
})
</script>
