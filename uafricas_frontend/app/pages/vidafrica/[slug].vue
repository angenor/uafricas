<script setup lang="ts">
import type { VideoAfrica, SousTitres, SegmentKaraoke, LecteurControl } from '~/composables/useVidafrica'
import { formaterDuree, formaterTimestamp, LANGUES_LABELS } from '~/mocks/vidafrica'

const route = useRoute()
const slug = route.params.slug as string

const { chargerVideo, chargerSousTitres } = useVidafrica()
const userStore = useUserStore()
const estConnecte = computed(() => userStore.isAuthenticated)
const { t, te } = useI18n()
const { formaterDate } = useFormatLocale()

/** Libellé traduit d'une langue de sous-titre, repli sur la table du mock puis le code. */
const libelleLangue = (code: string): string =>
  te(`vidafrica.langues.${code}`) ? t(`vidafrica.langues.${code}`) : (LANGUES_LABELS[code] || code)

const video = ref<VideoAfrica | null>(null)
const sousTitres = ref<SousTitres | null>(null)
const langueActive = ref('')
const chargement = ref(true)
const erreur = ref('')

// Contribution membre
const showProposer = ref(false)
const showContribution = ref(false)

// Lecteur + synchronisation avec la transcription latérale
const lecteurRef = ref<LecteurControl | null>(null)
const positionActive = ref<number | null>(null)
// État réel de lecture (relayé par le lecteur), pilote le mode « au fil de la lecture ».
const lectureEnCours = ref(false)
// La vidéo a atteint sa fin (permet de sous-titrer le dernier passage jusqu'au bout).
// Pilotée par l'événement `fin` du lecteur : vrai à la fin, faux dès qu'on relit
// ou qu'on déplace la tête ailleurs.
const videoTerminee = ref(false)

// Rechargement des cadeaux affichés après qu'un cadeau vient d'être offert :
// sans lui, l'offreur ne verrait le sien qu'au prochain chargement de page.
const cadeauxRef = ref<{ rafraichir: () => void } | null>(null)

const segments = computed<SegmentKaraoke[]>(() => {
  return sousTitres.value?.segments || []
})

// Clic sur un sous-titre enregistré → déplace la lecture
const allerAuSegment = (seg: SegmentKaraoke) => {
  lecteurRef.value?.seek(seg.debut_ms)
}

const charger = async () => {
  chargement.value = true
  erreur.value = ''
  try {
    video.value = await chargerVideo(slug)
    if (!video.value) {
      erreur.value = t('vidafrica.video.introuvable')
      return
    }
    // Charger les sous-titres dans la première langue disponible
    const premiereLangue = video.value.languesDisponibles[0]
    if (premiereLangue) {
      langueActive.value = premiereLangue
      sousTitres.value = await chargerSousTitres(video.value.id, premiereLangue)
    }
  } catch {
    erreur.value = t('vidafrica.video.erreur_chargement')
  } finally {
    chargement.value = false
  }
}

const changerLangue = async (langue: string) => {
  if (!video.value || langue === langueActive.value) return
  langueActive.value = langue
  sousTitres.value = await chargerSousTitres(video.value.id, langue)
}

// Une piste a été modifiée dans l'atelier : rafraîchir le panneau droit (publiées).
const onPisteModifiee = async () => {
  if (!video.value || !langueActive.value) return
  sousTitres.value = await chargerSousTitres(video.value.id, langueActive.value)
}

onMounted(() => charger())

// Aperçu sur les réseaux : chargé au rendu serveur, seul HTML que lisent leurs
// robots (le contenu de la page, lui, se charge dans le navigateur).
const { data: apercu } = await useAsyncData(`apercu-video-${slug}`, () => chargerVideo(slug), { server: true, lazy: false })
useApercuSocial(() => apercu.value && {
  titre: apercu.value.titre,
  description: apercu.value.description,
  image: apercu.value.vignetteUrl,
  type: 'video.other',
})
</script>

<template>
  <div class="bg-af-fond min-h-screen lg:h-screen lg:overflow-hidden lg:flex lg:flex-col">
    <!-- Barre d'outils (dégage la NavBar absolue) -->
    <header class="shrink-0 text-white shadow-md bg-custom-chocolat">
      <div class="px-4 pt-20 pb-3 flex items-center justify-between gap-4">
        <div class="min-w-0">
          <NuxtLink to="/vidafrica" class="inline-flex items-center gap-1 text-white/75 hover:text-white text-xs transition-colors">
            <font-awesome-icon icon="arrow-left" /> {{ $t('vidafrica.video.catalogue') }}
          </NuxtLink>
          <h1 class="text-lg md:text-2xl font-bold font-['Oswald'] leading-tight truncate">
            {{ video?.titre || 'Vidafrica' }}
          </h1>
        </div>

        <!-- Actions atelier -->
        <div v-if="video" class="flex items-center gap-2 shrink-0">
          <button
            v-if="estConnecte && video.fichierVideoUrl"
            class="px-3 py-1.5 rounded-lg text-xs md:text-sm font-medium transition-colors"
            :class="showContribution
              ? 'bg-af-surface text-custom-chocolat'
              : 'bg-white/15 text-white hover:bg-white/25 ring-1 ring-white/30'"
            @click="showContribution = !showContribution"
          >
            <font-awesome-icon icon="closed-captioning" class="me-1" />
            <span class="hidden lg:inline">{{ showContribution ? $t('commun.actions.fermer') : $t('vidafrica.video.proposer_sous_titre_long') }}</span>
            <span class="hidden sm:inline lg:hidden">{{ showContribution ? $t('commun.actions.fermer') : $t('vidafrica.video.proposer_sous_titre') }}</span>
          </button>
          <button
            v-if="estConnecte"
            class="px-3 py-1.5 rounded-lg text-xs md:text-sm font-medium bg-white/15 text-white hover:bg-white/25 ring-1 ring-white/30 transition-colors"
            @click="showProposer = true"
          >
            <font-awesome-icon icon="plus" class="me-1" /><span class="hidden sm:inline">{{ $t('vidafrica.proposer.titre') }}</span>
          </button>
        </div>
      </div>
    </header>

    <!-- Chargement -->
    <div v-if="chargement" class="flex-1 flex justify-center items-center py-32">
      <div class="animate-spin rounded-full h-12 w-12 border-b-2 border-custom-chocolat" />
    </div>

    <!-- Erreur -->
    <div v-else-if="erreur" class="flex-1 flex flex-col justify-center items-center px-4 py-32 text-center">
      <p class="text-xl text-af-atone">{{ erreur }}</p>
      <NuxtLink to="/vidafrica" class="mt-4 inline-block text-custom-chocolat hover:underline">
        ← {{ $t('vidafrica.video.retour_catalogue') }}
      </NuxtLink>
    </div>

    <!-- ESPACE DE TRAVAIL (3 panneaux) -->
    <div v-else-if="video" class="lg:flex-1 lg:min-h-0 p-3">
      <div class="grid gap-3 lg:grid-cols-[19rem_minmax(0,1fr)_22rem] lg:h-full">
        <!-- ── PANNEAU GAUCHE : options & infos ─────────────────── -->
        <aside class="order-2 lg:order-1 lg:min-h-0 lg:overflow-y-auto flex flex-col gap-3">
          <!-- Langues de sous-titrage -->
          <div class="rounded-lg bg-af-surface shadow-sm p-4">
            <h2 class="flex items-center gap-2 text-sm font-bold text-af-encre font-['Oswald'] uppercase tracking-wide mb-3">
              <font-awesome-icon icon="language" class="text-custom-chocolat" /> {{ $t('vidafrica.video.sous_titres') }}
            </h2>
            <div v-if="video.languesDisponibles.length" class="flex flex-col gap-1.5">
              <button
                v-for="langue in video.languesDisponibles" :key="langue"
                class="flex items-center justify-between px-3 py-2 rounded-lg text-sm font-medium transition-all text-start"
                :class="langue === langueActive
                  ? 'bg-custom-chocolat text-white shadow-sm'
                  : 'bg-af-fond text-af-corps hover:bg-af-fond'"
                @click="changerLangue(langue)"
              >
                <span>{{ libelleLangue(langue) }}</span>
                <font-awesome-icon v-if="langue === langueActive" icon="check" class="text-xs" />
              </button>
            </div>
            <p v-else class="text-sm text-af-atone">{{ $t('vidafrica.video.aucun_sous_titre') }}</p>
          </div>

          <!-- Réactions -->
          <div class="rounded-lg bg-af-surface shadow-sm p-4">
            <VidafricaReactionsBar :video="video" :peut-interagir="estConnecte" />
            <div class="mt-3">
              <EngagementOffrirCadeauBouton
                type-objet="video"
                :objet-id="video.id"
                :destinataire="video.titre"
                taille="sm"
                @offert="cadeauxRef?.rafraichir()"
              />
            </div>
          </div>

          <!-- Cadeaux reçus par la vidéo -->
          <div class="rounded-lg bg-af-surface shadow-sm p-4">
            <EngagementCadeauxRecus ref="cadeauxRef" type-objet="video" :objet-id="video.id" />
          </div>

          <!-- Infos vidéo -->
          <div class="rounded-lg bg-af-surface shadow-sm p-4">
            <h2 class="flex items-center gap-2 text-sm font-bold text-af-encre font-['Oswald'] uppercase tracking-wide mb-3">
              <font-awesome-icon icon="circle-info" class="text-custom-chocolat" /> {{ $t('vidafrica.video.informations') }}
            </h2>

            <div class="flex items-center gap-4 text-xs text-af-atone mb-3">
              <span v-if="video.dureeSecondes">
                <font-awesome-icon icon="clock" class="me-1" />{{ formaterDuree(video.dureeSecondes) }}
              </span>
              <span v-if="video.languesDisponibles.length">
                <font-awesome-icon icon="language" class="me-1" />{{ $t('vidafrica.video.nombre_langues', { n: video.languesDisponibles.length }, video.languesDisponibles.length) }}
              </span>
            </div>

            <p v-if="video.description" class="text-sm text-af-corps leading-relaxed mb-3">
              {{ video.description }}
            </p>

            <dl class="space-y-3 text-sm border-t border-af-bordure pt-3">
              <div v-if="video.territoires.length">
                <dt class="flex items-center gap-1.5 text-af-atone font-medium mb-1">
                  <font-awesome-icon icon="location-dot" class="text-af-atone" /> {{ $t('vidafrica.proposer.territoires') }}
                </dt>
                <dd class="flex flex-wrap gap-1.5">
                  <span
                    v-for="t in video.territoires" :key="t"
                    class="inline-block px-2 py-0.5 rounded-full bg-custom-chocolat/10 text-custom-chocolat text-xs font-medium"
                  >{{ t }}</span>
                </dd>
              </div>

              <div v-if="video.langueOriginale">
                <dt class="flex items-center gap-1.5 text-af-atone font-medium mb-0.5">
                  <font-awesome-icon icon="language" class="text-af-atone" /> {{ $t('vidafrica.video.langue_video') }}
                </dt>
                <dd class="font-medium text-af-encre">{{ video.langueOriginale }}</dd>
              </div>

              <div v-if="video.auteurReel">
                <dt class="flex items-center gap-1.5 text-af-atone font-medium mb-0.5">
                  <font-awesome-icon icon="user" class="text-af-atone" /> {{ $t('vidafrica.video.auteur') }}
                </dt>
                <dd class="font-medium text-af-encre">{{ video.auteurReel }}</dd>
              </div>

              <div>
                <dt class="flex items-center gap-1.5 text-af-atone font-medium mb-0.5">
                  <font-awesome-icon icon="calendar-days" class="text-af-atone" /> {{ $t('vidafrica.video.ajoutee_le') }}
                </dt>
                <dd class="text-af-corps">
                  {{ formaterDate(video.createdAt) }}
                </dd>
              </div>
            </dl>

            <div class="mt-3 pt-3 border-t border-af-bordure space-y-1">
              <p class="text-xs italic text-af-atone">
                {{ $t('vidafrica.video.mention_droits') }}
              </p>
              <p class="text-xs italic text-af-atone">
                {{ $t('vidafrica.video.mention_courtoisie') }}
              </p>
            </div>

            <i18n-t scope="global" v-if="!estConnecte" keypath="vidafrica.video.connexion_requise" tag="p" class="mt-3 pt-3 border-t border-af-bordure text-xs text-af-atone">
              <template #lien>
                <NuxtLink to="/login" class="text-custom-chocolat hover:underline">{{ $t('vidafrica.reactions.connectez_vous') }}</NuxtLink>
              </template>
            </i18n-t>
          </div>
        </aside>

        <!-- ── CANVAS CENTRAL : lecteur vidéo (pleine taille) ────── -->
        <main class="order-1 lg:order-2 lg:min-h-0 flex flex-col rounded-lg bg-af-encre shadow-sm overflow-hidden">
          <div class="lg:flex-1 min-h-0 flex items-center justify-center p-3 lg:p-4">
            <VidafricaLecteur
              v-if="video.fichierVideoUrl"
              ref="lecteurRef"
              class="w-full"
              :video-url="video.fichierVideoUrl!"
              :segments="segments"
              @segment-change="positionActive = $event"
              @lecture="lectureEnCours = $event"
              @fin="videoTerminee = $event"
            />
            <p v-else class="text-af-atone text-sm">{{ $t('vidafrica.video.indisponible') }}</p>
          </div>

          <!-- Mention auteur -->
          <p v-if="sousTitres?.auteur" class="shrink-0 px-4 pb-3 text-xs text-af-atone text-center">
            <font-awesome-icon icon="closed-captioning" class="me-1" />
            <i18n-t scope="global" :keypath="langueActive ? 'vidafrica.video.mention_auteur_langue' : 'vidafrica.video.mention_auteur'" tag="span">
              <template #langue>{{ libelleLangue(langueActive) }}</template>
              <template #auteur>
                <span class="font-medium text-af-atone-2">{{ sousTitres.auteur }}</span>
              </template>
            </i18n-t>
          </p>
        </main>

        <!-- ── PANNEAU DROIT : sous-titres enregistrés (+ atelier en overlay) ── -->
        <aside class="order-3 lg:min-h-0 relative flex flex-col rounded-lg bg-af-surface shadow-sm overflow-hidden">
          <header class="shrink-0 flex items-center justify-between gap-2 px-4 py-3 border-b border-af-bordure">
            <h2 class="flex items-center gap-2 text-sm font-bold text-af-encre font-['Oswald'] uppercase tracking-wide">
              <font-awesome-icon icon="closed-captioning" class="text-custom-chocolat" /> {{ $t('vidafrica.video.sous_titres_enregistres') }}
            </h2>
            <span
              v-if="langueActive"
              class="px-2 py-0.5 rounded-full bg-af-fond text-af-corps text-xs font-medium shrink-0"
            >{{ libelleLangue(langueActive) }}</span>
          </header>

          <div class="lg:flex-1 lg:min-h-0 lg:overflow-y-auto p-2">
            <p v-if="!segments.length" class="text-sm text-af-atone text-center py-8 px-3">
              {{ $t('vidafrica.video.aucun_enregistre') }}
            </p>
            <ul v-else class="space-y-1">
              <li
                v-for="seg in segments" :key="seg.position"
                class="rounded-lg p-2.5 cursor-pointer transition-colors border"
                :class="seg.position === positionActive
                  ? 'bg-custom-chocolat/10 border-custom-chocolat/40'
                  : 'border-transparent hover:bg-af-fond'"
                @click="allerAuSegment(seg)"
              >
                <div class="flex items-center gap-2 mb-0.5">
                  <span
                    class="inline-flex items-center gap-1 text-xs font-mono"
                    :class="seg.position === positionActive ? 'text-custom-chocolat' : 'text-af-atone'"
                  >
                    <font-awesome-icon icon="play" class="text-[0.6rem]" />
                    {{ formaterTimestamp(seg.debut_ms) }}
                  </span>
                </div>
                <p
                  class="text-sm leading-snug"
                  :class="seg.position === positionActive ? 'text-af-encre font-medium' : 'text-af-corps'"
                >{{ seg.texte }}</p>
              </li>
            </ul>
          </div>

          <!-- Atelier de sous-titrage : superposé au widget (desktop) / empilé (mobile) -->
          <Transition name="atelier">
            <section
              v-if="estConnecte && showContribution && video.fichierVideoUrl"
              class="static lg:absolute lg:inset-0 lg:z-20 flex flex-col overflow-hidden rounded-lg lg:shadow-md bg-custom-chocolat"
            >
              <header class="shrink-0 flex items-center justify-between gap-2 px-4 py-2.5 text-white border-b border-white/15">
                <span class="flex items-center gap-2 text-sm font-bold font-['Oswald'] uppercase tracking-wide">
                  <font-awesome-icon icon="closed-captioning" /> {{ $t('vidafrica.video.proposer_sous_titre') }}
                </span>
                <button
                  class="w-7 h-7 inline-flex items-center justify-center rounded-lg bg-white/15 hover:bg-white/30 transition-colors"
                  :title="$t('vidafrica.video.fermer_atelier')"
                  @click="showContribution = false"
                >
                  <font-awesome-icon icon="xmark" />
                </button>
              </header>
              <div class="lg:flex-1 lg:min-h-0 overflow-y-auto p-2">
                <VidafricaContribuerSousTitres
                  :video-id="video.id"
                  :video-url="video.fichierVideoUrl!"
                  :lecteur="lecteurRef"
                  :en-lecture="lectureEnCours"
                  :video-terminee="videoTerminee"
                  @piste-modifiee="onPisteModifiee"
                />
              </div>
            </section>
          </Transition>
        </aside>
      </div>
    </div>

    <!-- Modale : proposer une vidéo -->
    <VidafricaProposerVideoModal v-model="showProposer" />
  </div>
</template>

<style scoped>
/* Apparition / disparition de l'atelier docké */
.atelier-enter-active,
.atelier-leave-active {
  transition: opacity 0.25s ease, transform 0.25s ease;
}
.atelier-enter-from,
.atelier-leave-to {
  opacity: 0;
  transform: translateY(16px);
}
</style>
