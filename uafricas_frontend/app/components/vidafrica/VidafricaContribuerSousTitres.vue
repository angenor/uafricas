<script setup lang="ts">
import { LANGUES_LABELS, formaterTimestamp } from '~/mocks/vidafrica'
import type { PisteSousTitre, SegmentSousTitre, TimingMot } from '~/mocks/vidafrica'
import type { LecteurControl } from '~/composables/useVidafrica'

const props = defineProps<{
  videoId: string
  videoUrl: string
  // Poignée du lecteur unique (pour le mode « au fil de la lecture »).
  lecteur?: LecteurControl | null
  // État réel de lecture relayé par la page.
  enLecture?: boolean
  // La vidéo a atteint sa fin (pour sous-titrer le tout dernier passage).
  videoTerminee?: boolean
}>()

const emit = defineEmits<{
  'piste-modifiee': []
}>()

// Stratégie de saisie : « direct » (au fil de la lecture) ou « manuel » (timecodes).
const modeSaisie = ref<'direct' | 'manuel'>('direct')

const {
  mesPistes, creerPiste, supprimerPiste,
  chargerSegments, creerSegment, modifierSegment, supprimerSegment,
  enregistrerTimingsMot, supprimerTimingsMot,
} = useVidafricaContribution()
const { t, te } = useI18n()

/** Libellé traduit d'une langue de sous-titre, repli sur la table du mock puis le code. */
const libelleLangue = (code: string): string =>
  te(`vidafrica.langues.${code}`) ? t(`vidafrica.langues.${code}`) : (LANGUES_LABELS[code] || code)

// ── État ────────────────────────────────────────────────────
const pistes = ref<PisteSousTitre[]>([])
const languesPrises = ref<string[]>([])
const pisteSelectionnee = ref<PisteSousTitre | null>(null)
const segments = ref<SegmentSousTitre[]>([])
const nouvelleLangue = ref('')
const erreur = ref('')
const chargement = ref(false)
const pisteLoading = ref(false)
const segmentLoading = ref(false)

// Ajout / édition de segment
const showAjoutSegment = ref(false)
const nouveauSegment = reactive({ texte: '', debut_ms: 0, fin_ms: 0 })
const segmentEdite = ref<string | null>(null)
const segmentEditeData = reactive({ texte: '', debut_ms: 0, fin_ms: 0 })

// Tap-to-mark
const showTapToMark = ref(false)
const tapToMarkSegment = ref<SegmentSousTitre | null>(null)

// ── Dérivés ─────────────────────────────────────────────────
const languesDisponibles = computed(() =>
  Object.entries(LANGUES_LABELS)
    .filter(([code]) => !languesPrises.value.includes(code))
    .map(([code]) => ({ code, label: libelleLangue(code) })),
)

// Repère de reprise du mode direct = fin du dernier segment existant (contiguïté).
// Dérivé des segments ⇒ toujours à jour après une capture directe OU une édition manuelle.
const curseurDepart = computed(() =>
  segments.value.reduce((m, s) => Math.max(m, s.fin_ms), 0),
)

// L'auteur peut éditer sa piste en brouillon ET après publication (modif en direct) ;
// seule une piste masquée par un admin est gelée.
const pisteEditable = computed(() => !!pisteSelectionnee.value && pisteSelectionnee.value.etat !== 'masque')

const labelEtat = (etat?: string): string => {
  if (etat === 'publie') return t('vidafrica.contribuer.etats.publie')
  if (etat === 'masque') return t('vidafrica.contribuer.etats.masque')
  return t('vidafrica.contribuer.etats.en_attente')
}

// ── Chargement ──────────────────────────────────────────────
const charger = async () => {
  chargement.value = true
  erreur.value = ''
  try {
    const res = await mesPistes(props.videoId)
    pistes.value = res.pistes
    languesPrises.value = res.langues_prises
    if (pisteSelectionnee.value) {
      const maj = pistes.value.find(p => p.id === pisteSelectionnee.value!.id)
      pisteSelectionnee.value = maj || null
      if (!maj) segments.value = []
    }
  } catch (e: any) {
    erreur.value = e?.data?.error || e?.message || t('vidafrica.contribuer.erreurs.chargement')
  } finally {
    chargement.value = false
  }
}

const selectionnerPiste = async (piste: PisteSousTitre) => {
  pisteSelectionnee.value = piste
  segmentEdite.value = null
  showAjoutSegment.value = false
  // Vider avant chargement : curseurDepart (computed) retombe à 0 le temps du
  // fetch, si bien que la bande directe (keyée par piste, remontée) part d'un
  // repère neuf et converge vers le max réel de LA piste choisie (jamais celui,
  // périmé, de la piste précédente).
  segments.value = []
  segmentLoading.value = true
  try {
    segments.value = await chargerSegments(piste.id)
  } catch (e: any) {
    erreur.value = e?.data?.error || e?.message || t('vidafrica.contribuer.erreurs.generique')
  } finally {
    segmentLoading.value = false
  }
}

// Segment créé par le mode direct : rafraîchir la liste (curseurDepart suit via computed).
const onSegmentDirectCree = async () => {
  if (!pisteSelectionnee.value) return
  try {
    segments.value = await chargerSegments(pisteSelectionnee.value.id)
    await charger()
    emit('piste-modifiee')
  } catch (e: any) {
    erreur.value = e?.data?.error || e?.message || t('vidafrica.contribuer.erreurs.rafraichissement')
  }
}

// ── Pistes ──────────────────────────────────────────────────
const ajouterPiste = async () => {
  if (!nouvelleLangue.value) return
  pisteLoading.value = true
  erreur.value = ''
  try {
    await creerPiste(props.videoId, nouvelleLangue.value)
    nouvelleLangue.value = ''
    await charger()
    emit('piste-modifiee')
  } catch (e: any) {
    erreur.value = e?.data?.error || e?.message || t('vidafrica.contribuer.erreurs.generique')
  } finally {
    pisteLoading.value = false
  }
}

const supprimerPisteAction = async (pisteId: string) => {
  if (!confirm(t('vidafrica.contribuer.confirmer_suppression_piste'))) return
  try {
    await supprimerPiste(pisteId)
    if (pisteSelectionnee.value?.id === pisteId) {
      pisteSelectionnee.value = null
      segments.value = []
    }
    await charger()
    emit('piste-modifiee')
  } catch (e: any) {
    erreur.value = e?.data?.error || e?.message || t('vidafrica.contribuer.erreurs.generique')
  }
}

// ── Segments ────────────────────────────────────────────────
const ajouterSegment = async () => {
  if (!pisteSelectionnee.value || !nouveauSegment.texte.trim()) return
  if (nouveauSegment.debut_ms >= nouveauSegment.fin_ms) {
    erreur.value = t('vidafrica.contribuer.erreurs.debut_fin')
    return
  }
  if (chevaucheExistant(nouveauSegment.debut_ms, nouveauSegment.fin_ms)) {
    erreur.value = t('vidafrica.contribuer.erreurs.chevauchement_existant')
    return
  }
  segmentLoading.value = true
  erreur.value = ''
  try {
    await creerSegment(pisteSelectionnee.value.id, {
      texte: nouveauSegment.texte.trim(),
      debut_ms: nouveauSegment.debut_ms,
      fin_ms: nouveauSegment.fin_ms,
    })
    nouveauSegment.texte = ''
    nouveauSegment.debut_ms = 0
    nouveauSegment.fin_ms = 0
    showAjoutSegment.value = false
    segments.value = await chargerSegments(pisteSelectionnee.value.id)
    await charger()
  } catch (e: any) {
    erreur.value = e?.data?.error || e?.message || t('vidafrica.contribuer.erreurs.generique')
  } finally {
    segmentLoading.value = false
  }
}

// Capture le temps courant de la vidéo (en millisecondes) dans un champ, pour
// éviter la saisie manuelle de ms (source d'erreurs d'unité : secondes tapées
// dans un champ ms → sous-titre d'une poignée de ms qui « flashe » et disparaît).
const capturerDansNouveau = (champ: 'debut_ms' | 'fin_ms') => {
  if (props.lecteur) nouveauSegment[champ] = props.lecteur.positionMs()
}
const capturerDansEdition = (champ: 'debut_ms' | 'fin_ms') => {
  if (props.lecteur) segmentEditeData[champ] = props.lecteur.positionMs()
}

// Chevauchement RÉEL avec un autre segment (les bornes qui se touchent sont OK,
// c'est le cas des segments contigus). Retour immédiat avant l'appel serveur.
const chevaucheExistant = (debut: number, fin: number, exclureId?: string) =>
  segments.value.some(s => s.id !== exclureId && debut < s.fin_ms && fin > s.debut_ms)

const debutEdition = (seg: SegmentSousTitre) => {
  segmentEdite.value = seg.id
  segmentEditeData.texte = seg.texte
  segmentEditeData.debut_ms = seg.debut_ms
  segmentEditeData.fin_ms = seg.fin_ms
}

const sauvegarderSegment = async () => {
  if (!segmentEdite.value || !pisteSelectionnee.value) return
  if (segmentEditeData.debut_ms >= segmentEditeData.fin_ms) {
    erreur.value = t('vidafrica.contribuer.erreurs.debut_fin')
    return
  }
  if (chevaucheExistant(segmentEditeData.debut_ms, segmentEditeData.fin_ms, segmentEdite.value)) {
    erreur.value = t('vidafrica.contribuer.erreurs.chevauchement_autre')
    return
  }
  erreur.value = ''
  segmentLoading.value = true
  try {
    await modifierSegment(segmentEdite.value, {
      texte: segmentEditeData.texte.trim(),
      debut_ms: segmentEditeData.debut_ms,
      fin_ms: segmentEditeData.fin_ms,
    })
    segmentEdite.value = null
    segments.value = await chargerSegments(pisteSelectionnee.value.id)
  } catch (e: any) {
    erreur.value = e?.data?.error || e?.message || t('vidafrica.contribuer.erreurs.generique')
  } finally {
    segmentLoading.value = false
  }
}

const supprimerSegmentAction = async (segId: string) => {
  if (!confirm(t('vidafrica.contribuer.confirmer_suppression_segment')) || !pisteSelectionnee.value) return
  await supprimerSegment(segId)
  segments.value = await chargerSegments(pisteSelectionnee.value.id)
  await charger()
}

// ── Tap-to-mark ─────────────────────────────────────────────
const ouvrirTapToMark = (seg: SegmentSousTitre) => {
  tapToMarkSegment.value = seg
  showTapToMark.value = true
}

const onTimingsEnregistres = async (timings: TimingMot[]) => {
  if (!tapToMarkSegment.value || !pisteSelectionnee.value) return
  await enregistrerTimingsMot(tapToMarkSegment.value.id, timings)
  showTapToMark.value = false
  tapToMarkSegment.value = null
  segments.value = await chargerSegments(pisteSelectionnee.value.id)
  await charger()
}

const supprimerTimingsAction = async (segId: string) => {
  if (!confirm(t('vidafrica.contribuer.confirmer_suppression_timings')) || !pisteSelectionnee.value) return
  await supprimerTimingsMot(segId)
  segments.value = await chargerSegments(pisteSelectionnee.value.id)
  await charger()
}

onMounted(() => charger())
</script>

<template>
  <div class="bg-af-surface rounded-lg p-6 shadow-sm">
    <h2 class="text-lg font-bold text-af-encre font-['Oswald'] mb-1">{{ $t('vidafrica.contribuer.titre') }}</h2>
    <p class="text-sm text-af-atone mb-3">
      {{ $t('vidafrica.contribuer.intro') }}
    </p>

    <!-- Stratégie de sous-titrage -->
    <div class="mb-1 inline-flex rounded-lg bg-af-fond p-1">
      <button
        class="px-3 py-1.5 rounded-md text-sm font-medium transition-colors"
        :class="modeSaisie === 'direct' ? 'bg-af-surface text-custom-chocolat shadow-sm' : 'text-af-atone hover:text-af-corps'"
        @click="modeSaisie = 'direct'"
      >
        <font-awesome-icon icon="wand-magic-sparkles" class="me-1" /> {{ $t('vidafrica.capture.titre') }}
      </button>
      <button
        class="px-3 py-1.5 rounded-md text-sm font-medium transition-colors"
        :class="modeSaisie === 'manuel' ? 'bg-af-surface text-custom-chocolat shadow-sm' : 'text-af-atone hover:text-af-corps'"
        @click="modeSaisie = 'manuel'"
      >
        <font-awesome-icon icon="stopwatch" class="me-1" /> {{ $t('vidafrica.contribuer.saisie_manuelle') }}
      </button>
    </div>
    <p class="text-xs text-af-atone mb-4">
      {{ modeSaisie === 'direct'
        ? $t('vidafrica.contribuer.aide_direct')
        : $t('vidafrica.contribuer.aide_manuel') }}
    </p>

    <div v-if="erreur" class="rounded-lg bg-af-faux/10 border border-af-faux/30 px-3 py-2 text-sm text-af-faux mb-4">
      {{ erreur }}
      <button class="ms-2 underline" @click="erreur = ''">{{ $t('commun.actions.fermer') }}</button>
    </div>

    <!-- Mes pistes -->
    <div v-if="chargement" class="flex justify-center py-6">
      <div class="animate-spin rounded-full h-8 w-8 border-b-2 border-custom-chocolat" />
    </div>

    <div v-else>
      <div v-if="pistes.length === 0" class="text-sm text-af-atone py-2">
        {{ $t('vidafrica.contribuer.aucune_piste') }}
      </div>

      <div v-else class="space-y-2">
        <div
          v-for="piste in pistes" :key="piste.id"
          class="flex items-center gap-3 p-3 rounded-lg cursor-pointer border transition-colors"
          :class="pisteSelectionnee?.id === piste.id
            ? 'border-custom-chocolat bg-custom-chocolat/5'
            : 'border-af-bordure hover:bg-af-fond'"
          @click="selectionnerPiste(piste)"
        >
          <span class="font-medium text-af-encre">{{ libelleLangue(piste.langue) }}</span>
          <span
            class="px-2 py-0.5 rounded-full text-xs font-medium"
            :class="{
              'bg-af-or/15 text-af-chocolat': piste.etat === 'brouillon',
              'bg-custom-green/10 text-custom-green': piste.etat === 'publie',
              'bg-af-bordure text-af-corps': piste.etat === 'masque',
            }"
          >
            {{ labelEtat(piste.etat) }}
          </span>
          <span class="text-xs text-af-atone">{{ $t('vidafrica.contribuer.segments', { n: piste.nombre_segments }, piste.nombre_segments) }}</span>
          <button
            v-if="piste.etat !== 'masque'"
            class="ms-auto text-af-atone hover:text-af-faux transition-colors"
            :title="$t('vidafrica.contribuer.supprimer_piste')"
            @click.stop="supprimerPisteAction(piste.id)"
          >
            <font-awesome-icon icon="trash" />
          </button>
        </div>
      </div>

      <!-- Ajouter une langue -->
      <div v-if="languesDisponibles.length > 0" class="flex items-end gap-2 mt-4 pt-4 border-t border-af-bordure">
        <div class="flex-1">
          <label class="block text-sm font-medium text-af-corps mb-1">{{ $t('vidafrica.contribuer.ajouter_langue') }}</label>
          <select
            v-model="nouvelleLangue"
            class="w-full px-3 py-2 rounded-lg border border-af-bordure text-sm text-af-encre focus:outline-none focus:ring-2 focus:ring-custom-chocolat/40 focus:border-custom-chocolat"
          >
            <option value="">{{ $t('vidafrica.contribuer.choisir_langue') }}</option>
            <option v-for="l in languesDisponibles" :key="l.code" :value="l.code">{{ l.label }}</option>
          </select>
        </div>
        <button
          class="px-4 py-2 rounded-lg bg-custom-chocolat text-white text-sm font-medium hover:bg-custom-chocolat/90 transition-colors disabled:opacity-60"
          :disabled="!nouvelleLangue || pisteLoading"
          @click="ajouterPiste"
        >
          <font-awesome-icon icon="plus" class="me-1" /> {{ $t('commun.actions.ajouter') }}
        </button>
      </div>
    </div>

    <!-- Segments de la piste sélectionnée -->
    <div v-if="pisteSelectionnee" class="mt-6 pt-6 border-t border-af-bordure">
      <div class="flex items-center justify-between mb-3">
        <h3 class="font-semibold text-af-encre">
          {{ $t('vidafrica.contribuer.segments_de', { langue: libelleLangue(pisteSelectionnee.langue) }) }}
        </h3>
        <button
          v-if="pisteEditable && modeSaisie === 'manuel'"
          class="px-3 py-1.5 rounded-lg bg-custom-chocolat text-white text-sm font-medium hover:bg-custom-chocolat/90 transition-colors"
          @click="showAjoutSegment = !showAjoutSegment"
        >
          <font-awesome-icon icon="plus" class="me-1" /> {{ $t('vidafrica.contribuer.nouveau_segment') }}
        </button>
      </div>

      <!-- Mode « au fil de la lecture » : bande de capture pilotant le lecteur -->
      <VidafricaCaptureSequentielle
        v-if="modeSaisie === 'direct'"
        :key="pisteSelectionnee.id"
        :lecteur="lecteur"
        :piste-id="pisteSelectionnee.id"
        :piste-editable="pisteEditable"
        :curseur-initial="curseurDepart"
        :en-lecture="!!enLecture"
        :video-terminee="!!videoTerminee"
        @segment-cree="onSegmentDirectCree"
        @erreur="erreur = $event"
      />

      <p v-if="modeSaisie === 'direct' && pisteEditable" class="text-xs text-af-chocolat mb-3 -mt-1">
        <font-awesome-icon icon="circle-info" /> {{ $t('vidafrica.contribuer.aide_karaoke') }}
      </p>

      <p v-if="!pisteEditable" class="text-sm text-af-atone rounded-lg bg-af-fond px-3 py-2">
        {{ $t('vidafrica.contribuer.piste_gelee', { etat: labelEtat(pisteSelectionnee.etat).toLowerCase() }) }}
      </p>

      <!-- Formulaire ajout segment (mode manuel) -->
      <div v-if="showAjoutSegment && pisteEditable && modeSaisie === 'manuel'" class="bg-af-fond rounded-lg p-4 mb-3">
        <label class="block text-sm font-medium text-af-corps mb-1">{{ $t('vidafrica.contribuer.texte_segment') }}</label>
        <textarea
          v-model="nouveauSegment.texte"
          rows="2"
          :placeholder="$t('vidafrica.contribuer.texte_placeholder')"
          class="w-full px-3 py-2 rounded-lg border border-af-bordure text-sm focus:outline-none focus:ring-2 focus:ring-custom-chocolat/40 focus:border-custom-chocolat mb-2"
        />
        <p v-if="lecteur" class="text-xs text-af-atone mb-2">
          <font-awesome-icon icon="circle-info" class="text-custom-chocolat" />
          <i18n-t scope="global" keypath="vidafrica.contribuer.astuce" tag="span">
            <template #icone>
              <font-awesome-icon icon="stopwatch" />
            </template>
          </i18n-t>
        </p>
        <div class="flex gap-3">
          <div class="flex-1">
            <label class="block text-xs font-medium text-af-corps mb-1">{{ $t('vidafrica.contribuer.debut_ms') }}</label>
            <div class="flex items-center gap-1">
              <input v-model.number="nouveauSegment.debut_ms" type="number" min="0" class="w-full px-2 py-1.5 rounded-lg border border-af-bordure text-sm focus:outline-none focus:ring-2 focus:ring-custom-chocolat/40">
              <button v-if="lecteur" type="button" class="shrink-0 w-8 h-8 inline-flex items-center justify-center rounded-lg bg-af-surface border border-af-bordure text-af-corps hover:bg-af-fond" :title="$t('vidafrica.contribuer.capturer_position')" @click="capturerDansNouveau('debut_ms')">
                <font-awesome-icon icon="stopwatch" />
              </button>
            </div>
            <p class="text-[0.7rem] text-af-atone mt-0.5 font-mono">= {{ formaterTimestamp(nouveauSegment.debut_ms || 0) }}</p>
          </div>
          <div class="flex-1">
            <label class="block text-xs font-medium text-af-corps mb-1">{{ $t('vidafrica.contribuer.fin_ms') }}</label>
            <div class="flex items-center gap-1">
              <input v-model.number="nouveauSegment.fin_ms" type="number" min="0" class="w-full px-2 py-1.5 rounded-lg border border-af-bordure text-sm focus:outline-none focus:ring-2 focus:ring-custom-chocolat/40">
              <button v-if="lecteur" type="button" class="shrink-0 w-8 h-8 inline-flex items-center justify-center rounded-lg bg-af-surface border border-af-bordure text-af-corps hover:bg-af-fond" :title="$t('vidafrica.contribuer.capturer_position')" @click="capturerDansNouveau('fin_ms')">
                <font-awesome-icon icon="stopwatch" />
              </button>
            </div>
            <p class="text-[0.7rem] text-af-atone mt-0.5 font-mono">= {{ formaterTimestamp(nouveauSegment.fin_ms || 0) }}</p>
          </div>
        </div>
        <div class="flex justify-end gap-2 mt-3">
          <button class="px-3 py-1.5 rounded-lg text-sm text-af-corps hover:bg-af-fond" @click="showAjoutSegment = false">{{ $t('commun.actions.annuler') }}</button>
          <button class="px-3 py-1.5 rounded-lg bg-custom-chocolat text-white text-sm font-medium hover:bg-custom-chocolat/90 disabled:opacity-60" :disabled="segmentLoading" @click="ajouterSegment">{{ $t('commun.actions.ajouter') }}</button>
        </div>
      </div>

      <!-- Liste des segments -->
      <div v-if="segmentLoading" class="flex justify-center py-4">
        <div class="animate-spin rounded-full h-6 w-6 border-b-2 border-custom-chocolat" />
      </div>

      <div v-else-if="segments.length === 0" class="text-sm text-af-atone py-4 text-center">
        {{ $t('vidafrica.contribuer.aucun_segment') }}
      </div>

      <div v-else class="space-y-2">
        <div v-for="seg in segments" :key="seg.id" class="border border-af-bordure rounded-lg p-3">
          <!-- Affichage -->
          <div v-if="segmentEdite !== seg.id">
            <div class="flex items-start justify-between gap-2">
              <div>
                <span class="inline-block px-1.5 py-0.5 rounded border border-af-bordure text-xs text-af-atone me-2">#{{ seg.position }}</span>
                <span class="text-sm font-medium text-af-encre">{{ seg.texte }}</span>
              </div>
              <div v-if="pisteEditable" class="flex gap-1 shrink-0">
                <button class="p-1.5 rounded text-af-atone hover:bg-af-fond" :title="$t('vidafrica.contribuer.marquer_timings')" @click="ouvrirTapToMark(seg)">
                  <font-awesome-icon icon="stopwatch" />
                </button>
                <button class="p-1.5 rounded text-af-atone hover:bg-af-fond" :title="$t('commun.actions.modifier')" @click="debutEdition(seg)">
                  <font-awesome-icon icon="pen" />
                </button>
                <button class="p-1.5 rounded text-af-atone hover:text-af-faux hover:bg-af-fond" :title="$t('commun.actions.supprimer')" @click="supprimerSegmentAction(seg.id)">
                  <font-awesome-icon icon="trash" />
                </button>
              </div>
            </div>
            <div class="text-xs text-af-atone mt-1">
              {{ formaterTimestamp(seg.debut_ms) }} → {{ formaterTimestamp(seg.fin_ms) }}
            </div>

            <!-- Timings mot -->
            <div v-if="seg.timings_mot.length > 0" class="mt-2 flex flex-wrap items-center gap-1">
              <span
                v-for="t in seg.timings_mot" :key="t.position"
                class="px-1.5 py-0.5 rounded border border-af-bordure text-xs text-af-corps"
                :title="`${formaterTimestamp(t.debut_ms)} → ${formaterTimestamp(t.fin_ms)}`"
              >
                {{ t.mot }}
              </span>
              <button v-if="pisteEditable" class="p-1 rounded text-af-chocolat hover:bg-af-fond" :title="$t('vidafrica.contribuer.remarquer')" @click="ouvrirTapToMark(seg)">
                <font-awesome-icon icon="redo" />
              </button>
              <button v-if="pisteEditable" class="p-1 rounded text-af-faux hover:bg-af-fond" :title="$t('vidafrica.contribuer.supprimer_timings')" @click="supprimerTimingsAction(seg.id)">
                <font-awesome-icon icon="xmark" />
              </button>
            </div>
            <div v-else-if="pisteEditable" class="text-xs text-af-chocolat mt-1">
              <font-awesome-icon icon="exclamation-triangle" />
              <i18n-t scope="global" keypath="vidafrica.contribuer.pas_de_timings" tag="span">
                <template #icone>
                  <font-awesome-icon icon="stopwatch" />
                </template>
              </i18n-t>
            </div>
          </div>

          <!-- Édition -->
          <div v-else>
            <textarea v-model="segmentEditeData.texte" rows="2" class="w-full px-3 py-2 rounded-lg border border-af-bordure text-sm mb-2 focus:outline-none focus:ring-2 focus:ring-custom-chocolat/40" />
            <div class="flex gap-3 mb-1">
              <div class="flex-1">
                <div class="flex items-center gap-1">
                  <input v-model.number="segmentEditeData.debut_ms" type="number" min="0" :placeholder="$t('vidafrica.contribuer.debut_ms')" class="w-full px-2 py-1.5 rounded-lg border border-af-bordure text-sm focus:outline-none focus:ring-2 focus:ring-custom-chocolat/40">
                  <button v-if="lecteur" type="button" class="shrink-0 w-8 h-8 inline-flex items-center justify-center rounded-lg bg-af-surface border border-af-bordure text-af-corps hover:bg-af-fond" :title="$t('vidafrica.contribuer.capturer_position')" @click="capturerDansEdition('debut_ms')">
                    <font-awesome-icon icon="stopwatch" />
                  </button>
                </div>
                <p class="text-[0.7rem] text-af-atone mt-0.5 font-mono">= {{ formaterTimestamp(segmentEditeData.debut_ms || 0) }}</p>
              </div>
              <div class="flex-1">
                <div class="flex items-center gap-1">
                  <input v-model.number="segmentEditeData.fin_ms" type="number" min="0" :placeholder="$t('vidafrica.contribuer.fin_ms')" class="w-full px-2 py-1.5 rounded-lg border border-af-bordure text-sm focus:outline-none focus:ring-2 focus:ring-custom-chocolat/40">
                  <button v-if="lecteur" type="button" class="shrink-0 w-8 h-8 inline-flex items-center justify-center rounded-lg bg-af-surface border border-af-bordure text-af-corps hover:bg-af-fond" :title="$t('vidafrica.contribuer.capturer_position')" @click="capturerDansEdition('fin_ms')">
                    <font-awesome-icon icon="stopwatch" />
                  </button>
                </div>
                <p class="text-[0.7rem] text-af-atone mt-0.5 font-mono">= {{ formaterTimestamp(segmentEditeData.fin_ms || 0) }}</p>
              </div>
            </div>
            <div class="flex justify-end gap-2">
              <button class="px-3 py-1.5 rounded-lg text-sm text-af-corps hover:bg-af-fond" @click="segmentEdite = null">{{ $t('commun.actions.annuler') }}</button>
              <button class="px-3 py-1.5 rounded-lg bg-custom-chocolat text-white text-sm font-medium hover:bg-custom-chocolat/90" @click="sauvegarderSegment">{{ $t('commun.actions.enregistrer') }}</button>
            </div>
          </div>
        </div>
      </div>
    </div>

    <!-- Modale Tap-to-mark -->
    <Teleport to="body">
      <div v-if="showTapToMark && tapToMarkSegment" class="fixed inset-0 z-50 flex items-center justify-center p-4">
        <div class="absolute inset-0 bg-black/50" @click="showTapToMark = false" />
        <div class="relative w-full max-w-3xl bg-af-surface rounded-lg shadow-md max-h-[90vh] overflow-y-auto">
          <div class="flex items-center justify-between px-6 py-4 border-b border-af-bordure">
            <h3 class="text-lg font-bold text-af-encre font-['Oswald']">{{ $t('vidafrica.contribuer.marquer_titre') }}</h3>
            <button class="text-af-atone hover:text-af-corps" :aria-label="$t('commun.actions.fermer')" @click="showTapToMark = false">
              <font-awesome-icon icon="xmark" class="text-xl" />
            </button>
          </div>
          <div class="px-6 py-5">
            <VidafricaTapToMarkPublic
              :video-url="props.videoUrl"
              :mots="tapToMarkSegment.texte.split(/\s+/).filter(Boolean)"
              :debut-ms="tapToMarkSegment.debut_ms"
              :fin-ms="tapToMarkSegment.fin_ms"
              @timings-enregistres="onTimingsEnregistres"
              @annuler="showTapToMark = false"
            />
          </div>
        </div>
      </div>
    </Teleport>
  </div>
</template>
