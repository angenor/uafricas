<template>
  <section class="flex flex-col gap-4" aria-live="polite">
    <div v-if="chargement" class="h-80 animate-pulse rounded-lg bg-af-bordure" />

    <!-- Plus rien à départager pour ce votant -->
    <div v-else-if="tirage && 'termine' in tirage" class="rounded-lg border border-af-bordure bg-af-surface p-6 text-center">
      <font-awesome-icon icon="fa-solid fa-circle-check" class="text-3xl text-af-vert" />
      <p class="mt-3 text-[17px]/[1.4] font-bold text-af-encre">
        {{ tirage.raison === 'plafond' ? t('jeu.confrontation.plafond') : t('jeu.confrontation.toutes_vues') }}
      </p>
      <p class="mt-1 text-[14px]/[1.5] text-af-corps">{{ t('jeu.confrontation.merci') }}</p>
    </div>

    <template v-else-if="tirage && 'id' in tirage">
      <div class="flex items-center justify-between gap-3">
        <p class="text-[19px]/[1.3] font-bold text-af-encre">{{ estVideo ? 'Laquelle préférez-vous ?' : t('jeu.confrontation.question') }}</p>
        <p class="rounded-full bg-af-bordure/50 px-3 py-1 text-[12.5px] font-bold tabular-nums text-af-corps">
          {{ t('jeu.confrontation.votes', tirage.votes_exprimes) }}<template v-if="tirage.votes_max"> {{ t('jeu.confrontation.sur', { max: tirage.votes_max }) }}</template>
        </p>
      </div>

      <!-- Face-à-face : la pastille VS entre les deux, comme « Qui l'emporte ? ». -->
      <div class="relative grid grid-cols-1 gap-3 sm:grid-cols-2 sm:gap-5">
        <span
          class="absolute top-[42%] left-1/2 z-10 hidden size-14 -translate-x-1/2 -translate-y-1/2 place-items-center rounded-full border-4 border-af-fond bg-af-orange text-[17px] font-bold text-af-encre shadow-md sm:grid"
          aria-hidden="true"
        >VS</span>
        <article
          v-for="cote in COTES"
          :key="tirage[cote].id"
          class="flex flex-col overflow-hidden rounded-lg border-2 bg-af-surface transition motion-safe:"
          :class="choisi === cote ? 'border-af-orange ring-2 ring-af-or/50' : 'border-af-encre/10 hover:border-af-orange/60'"
        >
          <!-- Vidéo : image d'aperçu tant qu'elle n'est pas lancée, puis lecteur natif.
               Cadre entier (object-contain) : verticale ou horizontale, rien n'est recadré. -->
          <template v-if="tirage[cote].media_type === 'video'">
            <video
              v-if="lancees[cote]"
              :ref="(el) => { lecteurs[cote] = el as HTMLVideoElement | null }"
              :src="urlMedia(tirage[cote].media_url) ?? undefined"
              :poster="urlMedia(tirage[cote].vignette_url) ?? undefined"
              controls
              playsinline
              preload="metadata"
              class="h-80 w-full bg-black object-contain sm:h-96"
              @play="enLecture(cote)"
            />
            <button
              v-else
              type="button"
              class="group relative h-80 w-full overflow-hidden bg-black focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-af-chocolat sm:h-96"
              :aria-label="`Lancer la vidéo de ${cote}${tirage[cote].legende ? ' : ' + tirage[cote].legende : ''}`"
              @click="lancer(cote)"
            >
              <img
                v-if="tirage[cote].vignette_url"
                :src="urlMedia(tirage[cote].vignette_url) ?? undefined"
                alt=""
                class="size-full object-contain"
              >
              <span class="absolute inset-0 grid place-items-center">
                <span class="grid size-16 place-items-center rounded-full bg-black/60 text-white transition group-hover:bg-af-chocolat">
                  <font-awesome-icon icon="fa-solid fa-play" class="ml-1 text-2xl" />
                </span>
              </span>
              <span v-if="tirage[cote].duree_ms" class="absolute bottom-2 right-2 rounded bg-black/70 px-1.5 py-0.5 text-[12px] font-bold text-white">
                {{ dureeLisible(tirage[cote].duree_ms!) }}
              </span>
            </button>
          </template>

          <!-- Photo : un clic sur l'image vaut un choix, comme avant. -->
          <button
            v-else
            type="button"
            class="block focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-af-chocolat disabled:opacity-60"
            :disabled="envoi"
            :aria-label="t(cote === 'gauche' ? 'jeu.confrontation.choisir_gauche' : 'jeu.confrontation.choisir_droite') + (tirage[cote].legende ? ' : ' + tirage[cote].legende : '')"
            @click="choisir(cote)"
          >
            <img :src="urlMedia(tirage[cote].media_url) ?? undefined" alt="" class="aspect-[4/3] w-full bg-af-encre object-contain">
          </button>

          <div class="flex flex-1 flex-col gap-2 p-3">
            <button
              v-if="tirage[cote].media_type === 'video'"
              type="button"
              class="w-fit text-[12px]/[1.4] text-af-atone underline underline-offset-2 hover:text-af-chocolat disabled:opacity-60"
              :disabled="envoi"
              @click="illisible(cote)"
            >
              Cette vidéo ne se lit pas
            </button>
            <p class="text-[14px]/[1.4] text-af-encre">{{ tirage[cote].legende || t('jeu.confrontation.sans_legende') }}</p>
            <JeuRecitParticipation :recit="tirage[cote].recit" :annee="tirage[cote].annee" />
            <div class="mt-auto flex justify-center pt-1">
              <JeuBoutonJeu icone="fa-solid fa-heart" :desactive="!peutChoisir" @click="choisir(cote)">
                {{ t('jeu.confrontation.je_prefere') }}
              </JeuBoutonJeu>
            </div>
          </div>
        </article>
      </div>

      <p v-if="estVideo && !deuxLancees" class="flex items-center justify-center gap-2 text-center text-[14px]/[1.4] text-af-corps">
        <font-awesome-icon icon="fa-solid fa-circle-info" class="text-af-atone" />
        Regardez les deux vidéos pour pouvoir choisir.
      </p>

      <div class="flex justify-between">
        <JeuSignalerParticipation :key="`g-${tirage.gauche.id}`" :concours-id="concoursId" :participation-id="tirage.gauche.id" />
        <JeuSignalerParticipation :key="`d-${tirage.droite.id}`" :concours-id="concoursId" :participation-id="tirage.droite.id" />
      </div>
      <p class="hidden text-center text-[12px]/[1.4] text-af-atone sm:block">
        <template v-if="estVideo">Au clavier : ← pour la vidéo de gauche, → pour celle de droite.</template>
        <template v-else>{{ t('jeu.confrontation.clavier') }}</template>
      </p>
    </template>

    <p v-if="erreur" class="text-[14px]/[1.4] text-af-live" role="alert">{{ erreur }}</p>
  </section>
</template>

<script setup lang="ts">
import { messageErreurJeu } from '~/composables/useJeu'
import type { TirageAPI } from '~/composables/useConcours'

/**
 * Le vote à l'aveugle (feature 014, US5) : deux photos ou deux vidéos
 * (spec 015), sans auteur ni décompte ; on choisit, la paire suivante arrive
 * aussitôt. Le serveur décide de tout (paire, équilibre, admissibilité de la
 * voix) : ce composant n'affiche que ce qu'il reçoit.
 *
 * Vidéos : rien ne se lance seul, jamais de son sans geste. Lancer l'une met
 * l'autre en pause. Le choix reste fermé tant que les DEUX n'ont pas été
 * lancées. « Cette vidéo ne se lit pas » écarte la paire sans vote.
 */
const props = defineProps<{ concoursId: string }>()

type Cote = 'gauche' | 'droite'
const COTES = ['gauche', 'droite'] as const

const { t } = useI18n()
const { confrontation, voter, declarerIllisible } = useConcours()

const tirage = ref<TirageAPI | null>(null)
const chargement = ref(true)
const envoi = ref(false)
const choisi = ref<Cote | null>(null)
const erreur = ref('')

const lancees = reactive<Record<Cote, boolean>>({ gauche: false, droite: false })
const lecteurs: Record<Cote, HTMLVideoElement | null> = { gauche: null, droite: null }

const paire = computed(() => (tirage.value && 'id' in tirage.value ? tirage.value : null))
const estVideo = computed(() => paire.value?.gauche.media_type === 'video' || paire.value?.droite.media_type === 'video')
const deuxLancees = computed(() => lancees.gauche && lancees.droite)
const peutChoisir = computed(() => !!paire.value && !envoi.value && (!estVideo.value || deuxLancees.value))

// Nouvelle paire : tout repart à l'image d'aperçu.
watch(() => paire.value?.id, () => {
  lancees.gauche = false
  lancees.droite = false
  lecteurs.gauche = null
  lecteurs.droite = null
})

const autre = (cote: Cote): Cote => (cote === 'gauche' ? 'droite' : 'gauche')

/** Le clic du votant est le geste qui autorise la lecture avec le son. */
const lancer = async (cote: Cote) => {
  lancees[cote] = true
  await nextTick()
  lecteurs[cote]?.play().catch(() => {})
}

const enLecture = (cote: Cote) => {
  lancees[cote] = true
  lecteurs[autre(cote)]?.pause()
}

const dureeLisible = (ms: number) => {
  const s = Math.round(ms / 1000)
  return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')}`
}

const charger = async () => {
  try {
    tirage.value = await confrontation(props.concoursId)
  }
  catch (e) {
    erreur.value = messageErreurJeu(e, t('jeu.confrontation.echec_chargement'))
  }
  finally {
    chargement.value = false
  }
}

const choisir = async (cote: Cote) => {
  if (!paire.value || !peutChoisir.value) return
  envoi.value = true
  choisi.value = cote
  erreur.value = ''
  try {
    tirage.value = await voter(props.concoursId, paire.value.id, cote)
  }
  catch (e) {
    erreur.value = messageErreurJeu(e, t('jeu.confrontation.echec_vote'))
  }
  finally {
    envoi.value = false
    choisi.value = null
  }
}

const illisible = async (cote: Cote) => {
  if (!paire.value || envoi.value) return
  envoi.value = true
  erreur.value = ''
  try {
    tirage.value = await declarerIllisible(props.concoursId, paire.value.id, paire.value[cote].id)
  }
  catch (e) {
    erreur.value = messageErreurJeu(e, 'Le signalement n\'a pas pu être enregistré.')
  }
  finally {
    envoi.value = false
  }
}

const clavier = (e: KeyboardEvent) => {
  const cible = e.target as HTMLElement | null
  if (cible && ['INPUT', 'TEXTAREA', 'SELECT', 'VIDEO'].includes(cible.tagName)) return
  if (e.key === 'ArrowLeft') choisir('gauche')
  else if (e.key === 'ArrowRight') choisir('droite')
}

onMounted(() => {
  charger()
  window.addEventListener('keydown', clavier)
})
onBeforeUnmount(() => window.removeEventListener('keydown', clavier))
</script>
