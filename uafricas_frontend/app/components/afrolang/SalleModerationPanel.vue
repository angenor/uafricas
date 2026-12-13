<template>
  <aside
    class="flex flex-col w-80 bg-af-surface border-s border-af-bordure text-af-encre shadow-md"
    :aria-label="$t('afrolang.seance.moderation.panneau_aria')"
  >
    <header class="flex items-center justify-between px-4 py-3 border-b border-af-bordure bg-af-fond">
      <div class="flex items-center gap-2">
        <font-awesome-icon :icon="['fas', 'shield-halved']" class="w-4 h-4 text-custom-chocolat" />
        <h2 class="font-semibold text-sm">{{ $t('afrolang.seance.moderation.titre') }}</h2>
      </div>
      <button
        type="button"
        class="inline-flex items-center justify-center w-7 h-7 rounded text-af-atone hover:bg-af-bordure focus:outline-none focus:ring-2 focus:ring-af-bordure transition"
        :aria-label="$t('afrolang.seance.moderation.fermer')"
        @click="$emit('fermer')"
      >
        <font-awesome-icon :icon="['fas', 'xmark']" class="w-3 h-3" />
      </button>
    </header>

    <div class="px-4 py-2 text-xs text-af-corps bg-af-or/15 border-b border-af-or/40">
      <i18n-t scope="global" keypath="afrolang.seance.moderation.vous_etes" tag="p">
        <template #niveau>
          <span class="font-semibold">{{ libelleNiveau(monNiveauModerateurSession) }}</span>
        </template>
      </i18n-t>
    </div>

    <section class="flex-1 overflow-y-auto">
      <!-- Micros : coupure appliquée par le SFU, pas par le client visé. -->
      <div class="flex items-center justify-between px-4 py-2">
        <h3 class="text-xs uppercase tracking-wide text-af-atone font-semibold">
          {{ $t('afrolang.seance.moderation.micros') }}
        </h3>
        <button
          type="button"
          class="text-xs px-2 py-1 rounded bg-af-faux text-white hover:bg-af-faux focus:outline-none focus:ring-2 focus:ring-af-faux/30 transition disabled:opacity-50"
          :disabled="coupureGlobaleEnCours"
          :title="$t('afrolang.seance.moderation.tout_couper_titre')"
          @click="couperTout"
        >
          <font-awesome-icon :icon="['fas', 'microphone-slash']" class="w-3 h-3 me-1" />
          {{ $t('afrolang.seance.moderation.tout_couper') }}
        </button>
      </div>

      <div v-if="erreurMicro" class="mx-4 mb-2 px-3 py-2 text-xs rounded bg-af-faux/10 border border-af-faux/30 text-af-faux">
        {{ erreurMicro }}
      </div>
      <div v-if="infoMicro" class="mx-4 mb-2 px-3 py-2 text-xs rounded bg-af-fond border border-af-bordure text-af-corps">
        {{ infoMicro }}
      </div>

      <ul class="divide-y divide-af-bordure">
        <li
          v-for="p in participants"
          :key="`mic-${p.identity}`"
          class="flex items-center gap-3 px-4 py-2"
        >
          <div class="w-8 h-8 rounded-full bg-af-bordure flex items-center justify-center text-xs font-semibold text-af-corps">
            {{ initiales(p.name) }}
          </div>
          <div class="flex-1 min-w-0">
            <p class="text-sm font-medium truncate">{{ p.name || p.identity }}</p>
            <p v-if="p.isLocal" class="text-[11px] text-af-atone">{{ $t('afrolang.salle_privee_carte.vous') }}</p>
          </div>
          <span
            v-if="p.isMuted"
            class="text-[11px] px-2 py-0.5 rounded-full bg-af-fond text-af-atone font-medium shrink-0"
          >
            {{ $t('afrolang.seance.moderation.micro_coupe') }}
          </span>
          <button
            v-else-if="peutCouperMicro(p)"
            type="button"
            class="text-xs px-2 py-1 rounded border border-af-faux/30 text-af-faux hover:bg-af-faux/10 focus:outline-none focus:ring-2 focus:ring-af-faux/30 transition shrink-0 disabled:opacity-50"
            :disabled="microEnCours.has(p.identity)"
            :title="$t('afrolang.seance.moderation.couper_micro_de', { nom: p.name || $t('afrolang.seance.moderation.ce_participant') })"
            @click="couperMicro(p)"
          >
            <font-awesome-icon :icon="['fas', 'microphone-slash']" class="w-3 h-3 me-1" />
            {{ $t('afrolang.seance.moderation.couper') }}
          </button>
          <span
            v-else
            class="text-[11px] px-2 py-0.5 rounded-full bg-af-fond text-af-atone font-medium shrink-0"
            :title="p.isLocal ? $t('afrolang.seance.moderation.utiliser_bouton_micro') : $t('afrolang.seance.moderation.rang_insuffisant')"
          >-</span>
        </li>
      </ul>

      <!-- Co-modérateurs : nommer un participant, révoquer une nomination. -->
      <h3 class="px-4 py-2 mt-4 text-xs uppercase tracking-wide text-af-atone font-semibold border-t border-af-bordure">
        {{ $t('afrolang.seance.moderation.moderateurs_session') }}
      </h3>

      <div v-if="erreurModeration" class="mx-4 mb-2 px-3 py-2 text-xs rounded bg-af-faux/10 border border-af-faux/30 text-af-faux">
        {{ erreurModeration }}
      </div>

      <ul class="divide-y divide-af-bordure">
        <li
          v-for="m in moderateursOffice"
          :key="`mod-${m.utilisateur_id}`"
          class="flex items-center gap-3 px-4 py-2"
        >
          <div class="w-8 h-8 rounded-full bg-af-bordure flex items-center justify-center text-xs font-semibold text-af-corps overflow-hidden">
            <img
              v-if="m.avatar_url"
              :src="m.avatar_url"
              :alt="m.nom_complet"
              class="w-full h-full object-cover"
            >
            <span v-else>{{ initiales(m.nom_complet) }}</span>
          </div>
          <div class="flex-1 min-w-0">
            <p class="text-sm font-medium truncate">{{ m.nom_complet || m.utilisateur_id }}</p>
            <p class="text-[11px] text-custom-chocolat font-semibold uppercase tracking-wide">
              {{ libelleNiveau(m.niveau) }}
            </p>
          </div>
          <button
            v-if="estRevocable(m.niveau)"
            type="button"
            class="text-xs px-2 py-1 rounded border border-af-bordure text-af-corps hover:bg-af-fond focus:outline-none focus:ring-2 focus:ring-af-bordure transition shrink-0 disabled:opacity-50"
            :disabled="moderationEnCours.has(m.utilisateur_id)"
            :title="$t('afrolang.seance.moderation.retirer_titre')"
            @click="revoquerModerateur(m.utilisateur_id)"
          >
            {{ $t('commun.actions.retirer') }}
          </button>
        </li>

        <li
          v-for="p in participantsToggleables"
          :key="`promo-${p.identity}`"
          class="flex items-center gap-3 px-4 py-2"
        >
          <div class="w-8 h-8 rounded-full bg-af-bordure flex items-center justify-center text-xs font-semibold text-af-corps">
            {{ initiales(p.name) }}
          </div>
          <div class="flex-1 min-w-0">
            <p class="text-sm font-medium truncate">{{ p.name || p.identity }}</p>
            <p v-if="p.isLocal" class="text-[11px] text-af-atone">{{ $t('afrolang.salle_privee_carte.vous') }}</p>
          </div>
          <button
            type="button"
            class="text-xs px-2 py-1 rounded bg-custom-chocolat text-white hover:bg-af-chocolat focus:outline-none focus:ring-2 focus:ring-af-or/40 transition shrink-0 disabled:opacity-50"
            :disabled="moderationEnCours.has(p.identity)"
            :title="$t('afrolang.seance.moderation.nommer_titre', { nom: p.name || $t('afrolang.seance.moderation.ce_participant') })"
            @click="nommerModerateur(p)"
          >
            <font-awesome-icon :icon="['fas', 'shield-halved']" class="w-3 h-3 me-1" />
            {{ $t('afrolang.seance.moderation.nommer') }}
          </button>
        </li>
      </ul>

      <h3 class="px-4 py-2 mt-4 text-xs uppercase tracking-wide text-af-atone font-semibold border-t border-af-bordure">
        {{ $t('afrolang.seance.moderation.permissions_tableau') }}
      </h3>

      <div v-if="erreurAffichee" class="mx-4 mb-2 px-3 py-2 text-xs rounded bg-af-faux/10 border border-af-faux/30 text-af-faux">
        {{ erreurAffichee }}
      </div>

      <p class="px-4 pb-2 text-[11px] text-af-atone">
        {{ $t('afrolang.seance.moderation.permissions_aide') }}
      </p>

      <ul class="divide-y divide-af-bordure">
        <li
          v-for="p in participantsToggleables"
          :key="`p-${p.identity}`"
          class="flex items-center gap-3 px-4 py-2"
        >
          <div class="w-8 h-8 rounded-full bg-af-bordure flex items-center justify-center text-xs font-semibold text-af-corps">
            {{ initiales(p.name) }}
          </div>
          <div class="flex-1 min-w-0">
            <p class="text-sm font-medium truncate">{{ p.name || p.identity }}</p>
            <p v-if="p.isLocal" class="text-[11px] text-af-atone">{{ $t('afrolang.salle_privee_carte.vous') }}</p>
          </div>
          <label class="inline-flex items-center cursor-pointer">
            <input
              type="checkbox"
              class="sr-only peer"
              :checked="estAutorise(p.identity)"
              :disabled="enCours.has(p.identity)"
              @change="basculer(p)"
            >
            <span
              class="w-9 h-5 rounded-full bg-af-bordure peer-checked:bg-custom-green relative transition-colors"
              :class="{ 'opacity-50': enCours.has(p.identity) }"
            >
              <span
                class="absolute top-0.5 left-0.5 w-4 h-4 bg-af-surface rounded-full transition-transform"
                :class="{ 'translate-x-4': estAutorise(p.identity) }"
              />
            </span>
          </label>
        </li>

        <li v-if="!participantsToggleables.length" class="px-4 py-6 text-center text-xs text-af-atone">
          {{ $t('afrolang.seance.moderation.aucun_a_autoriser') }}
        </li>
      </ul>

      <!-- Section spotlight (FR-001b + FR-027) :
           visible uniquement pour admin_plateforme | admin_salle ET session publique. -->
      <template v-if="peutSpotlight && estSessionPublique">
        <h3 class="px-4 py-2 mt-4 text-xs uppercase tracking-wide text-af-atone font-semibold border-t border-af-bordure">
          {{ $t('afrolang.seance.moderation.mise_en_evidence') }}
        </h3>

        <div
          v-if="erreurSpotlight"
          class="mx-4 mb-2 px-3 py-2 text-xs rounded bg-af-faux/10 border border-af-faux/30 text-af-faux"
        >
          {{ erreurSpotlight }}
        </div>

        <div
          v-if="spotlightActif"
          class="mx-4 mb-2 px-3 py-2 text-xs rounded bg-af-or/15 border border-af-or/40 text-af-chocolat flex items-center justify-between gap-2"
        >
          <span class="flex items-center gap-2 min-w-0">
            <font-awesome-icon :icon="['fas', 'star']" class="w-3 h-3 text-custom-chocolat shrink-0" />
            <span class="font-medium truncate">{{ spotlightActif.nom_complet || spotlightActif.utilisateur_id }}</span>
          </span>
          <button
            type="button"
            class="text-xs px-2 py-1 rounded bg-af-surface border border-af-bordure hover:bg-af-fond focus:outline-none focus:ring-2 focus:ring-af-bordure transition shrink-0"
            :disabled="spotlightEnCours"
            @click="desactiverSpotlight"
          >
            {{ $t('afrolang.seance.moderation.desactiver') }}
          </button>
        </div>

        <ul class="divide-y divide-af-bordure">
          <li
            v-for="p in participants"
            :key="`s-${p.identity}`"
            class="flex items-center gap-3 px-4 py-2"
          >
            <div class="w-8 h-8 rounded-full bg-af-bordure flex items-center justify-center text-xs font-semibold text-af-corps">
              {{ initiales(p.name) }}
            </div>
            <div class="flex-1 min-w-0">
              <p class="text-sm font-medium truncate">{{ p.name || p.identity }}</p>
              <p v-if="p.isLocal" class="text-[11px] text-af-atone">{{ $t('afrolang.salle_privee_carte.vous') }}</p>
            </div>
            <button
              v-if="!estEnVedette(p.identity)"
              type="button"
              class="text-xs px-2 py-1 rounded bg-custom-chocolat text-white hover:bg-af-chocolat focus:outline-none focus:ring-2 focus:ring-af-or/40 transition shrink-0"
              :disabled="spotlightEnCours"
              @click="activerSpotlight(p)"
            >
              <font-awesome-icon :icon="['fas', 'star']" class="w-3 h-3 me-1" />
              {{ $t('afrolang.seance.moderation.mettre_en_evidence') }}
            </button>
            <span
              v-else
              class="text-[11px] px-2 py-0.5 rounded-full bg-af-or/15 text-af-chocolat font-medium"
            >
              {{ $t('afrolang.seance.grille.en_vedette') }}
            </span>
          </li>
        </ul>
      </template>
    </section>
  </aside>
</template>

<script setup lang="ts">
import type { NiveauModerateur } from '~/composables/useAfrolang'
import type { RoomParticipant } from '~/components/afrolang/AfrolangRoom.vue'

const props = defineProps<{
  sessionId: string
  participants: RoomParticipant[]
  /** Session publique (FR-027 : spotlight indisponible en privé). */
  estSessionPublique: boolean
}>()

defineEmits<{
  fermer: []
}>()

const {
  monNiveauModerateurSession,
  permissionsTableauBlanc,
  moderateursOffice,
  spotlightActif,
  accorderPermissionTableauBlanc,
  retirerPermissionTableauBlanc,
  mettreEnEvidence,
  retirerMiseEnEvidence,
  listerPermissionsTableauBlanc,
  transfererModerationSession,
  retirerModerateurSession,
  couperMicroParticipant,
  couperTousLesMicros,
} = useAfrolang()
const { t } = useI18n()

// ── Micros (coupure autoritaire par le serveur LiveKit) ──────────────────

const microEnCours = ref(new Set<string>())
const erreurMicro = ref('')
const infoMicro = ref('')

/** Rang hiérarchique : miroir de `NiveauModerateur::rang()` côté serveur. Sert
 *  seulement à masquer une action que le backend refuserait ; l'autorisation,
 *  elle, reste tranchée par le serveur. */
function rangNiveau(n: NiveauModerateur | null | undefined): number {
  switch (n) {
    case 'admin_plateforme': return 5
    case 'admin_salle': return 4
    case 'createur_salle_privee': return 3
    case 'moderateur_attitre': return 2
    case 'demarreur':
    case 'promu_session': return 1
    default: return 0
  }
}

function niveauDe(identity: string): NiveauModerateur | null {
  return moderateursOffice.value.find(m => m.utilisateur_id === identity)?.niveau ?? null
}

/** Un modérateur ne se coupe qu'avec un rang strictement supérieur (cf. backend). */
function peutCouperMicro(p: RoomParticipant): boolean {
  if (p.isLocal || p.isMuted) return false
  const niveauCible = niveauDe(p.identity)
  if (!niveauCible) return true
  return rangNiveau(monNiveauModerateurSession.value) > rangNiveau(niveauCible)
}

async function couperMicro(p: RoomParticipant): Promise<void> {
  erreurMicro.value = ''
  infoMicro.value = ''
  microEnCours.value = new Set([...microEnCours.value, p.identity])
  try {
    const res = await couperMicroParticipant(props.sessionId, p.identity)
    if ('erreur' in res) {
      erreurMicro.value = res.erreur === 'interdit'
        ? t('afrolang.seance.moderation.erreurs.rang_insuffisant_micro')
        : t('afrolang.seance.moderation.erreurs.echec_coupure')
    }
    else if (!res.coupe) {
      infoMicro.value = t('afrolang.seance.moderation.pas_de_micro_ouvert', { nom: p.name || t('afrolang.seance.moderation.ce_participant_majuscule') })
    }
  }
  finally {
    const next = new Set(microEnCours.value)
    next.delete(p.identity)
    microEnCours.value = next
  }
}

const coupureGlobaleEnCours = ref(false)

async function couperTout(): Promise<void> {
  erreurMicro.value = ''
  infoMicro.value = ''
  coupureGlobaleEnCours.value = true
  try {
    const res = await couperTousLesMicros(props.sessionId)
    if ('erreur' in res) {
      erreurMicro.value = res.erreur === 'interdit'
        ? t('afrolang.seance.moderation.erreurs.moderateur_requis')
        : t('afrolang.seance.moderation.erreurs.echec_coupure_generale')
    }
    else {
      infoMicro.value = res.coupes === 0
        ? t('afrolang.seance.moderation.aucun_micro_ouvert')
        : t('afrolang.seance.moderation.micros_coupes', res.coupes)
    }
  }
  finally {
    coupureGlobaleEnCours.value = false
  }
}

// ── Co-modérateurs de session ────────────────────────────────────────────

const moderationEnCours = ref(new Set<string>())
const erreurModeration = ref('')

/** Seul un co-modérateur nommé en séance est révocable ici : les autres tiennent
 *  leur rôle de la salle (admin, attitré, créateur) ou de l'ouverture de la
 *  session (démarreur), et le retirer casserait la passation. */
function estRevocable(niveau: NiveauModerateur): boolean {
  return niveau === 'promu_session'
}

async function nommerModerateur(p: RoomParticipant): Promise<void> {
  erreurModeration.value = ''
  moderationEnCours.value = new Set([...moderationEnCours.value, p.identity])
  try {
    const ok = await transfererModerationSession(props.sessionId, p.identity)
    if (!ok) erreurModeration.value = t('afrolang.seance.moderation.erreurs.echec_nomination')
    await listerPermissionsTableauBlanc(props.sessionId)
  }
  finally {
    const next = new Set(moderationEnCours.value)
    next.delete(p.identity)
    moderationEnCours.value = next
  }
}

async function revoquerModerateur(utilisateurId: string): Promise<void> {
  erreurModeration.value = ''
  moderationEnCours.value = new Set([...moderationEnCours.value, utilisateurId])
  try {
    const res = await retirerModerateurSession(props.sessionId, utilisateurId)
    if (typeof res === 'object' && 'erreur' in res) {
      erreurModeration.value = res.erreur === 'irrevocable'
        ? t('afrolang.seance.moderation.erreurs.irrevocable')
        : res.erreur === 'interdit'
          ? t('afrolang.seance.moderation.erreurs.moderateur_requis')
          : t('afrolang.seance.moderation.erreurs.echec_retrait')
    }
    await listerPermissionsTableauBlanc(props.sessionId)
  }
  finally {
    const next = new Set(moderationEnCours.value)
    next.delete(utilisateurId)
    moderationEnCours.value = next
  }
}

const spotlightEnCours = ref(false)
const erreurSpotlight = ref('')

/** FR-001b : seuls admin_plateforme et admin_salle peuvent activer le spotlight. */
const peutSpotlight = computed(() => {
  const n = monNiveauModerateurSession.value
  return n === 'admin_plateforme' || n === 'admin_salle'
})

function estEnVedette(identity: string): boolean {
  return spotlightActif.value?.utilisateur_id === identity
}

async function activerSpotlight(p: RoomParticipant): Promise<void> {
  erreurSpotlight.value = ''
  spotlightEnCours.value = true
  try {
    const res = await mettreEnEvidence(props.sessionId, p.identity)
    if (typeof res === 'object' && 'erreur' in res) {
      erreurSpotlight.value = libelleErreurSpotlight(res.erreur)
    }
  }
  finally {
    spotlightEnCours.value = false
  }
}

async function desactiverSpotlight(): Promise<void> {
  erreurSpotlight.value = ''
  spotlightEnCours.value = true
  try {
    const res = await retirerMiseEnEvidence(props.sessionId)
    if (typeof res === 'object' && 'erreur' in res) {
      erreurSpotlight.value = libelleErreurSpotlight(res.erreur)
    }
  }
  finally {
    spotlightEnCours.value = false
  }
}

function libelleErreurSpotlight(code: string): string {
  switch (code) {
    case 'interdit': return t('afrolang.seance.moderation.erreurs.reserve_admins')
    case 'session_privee': return t('afrolang.seance.moderation.erreurs.spotlight_prive')
    case 'absent': return t('afrolang.seance.moderation.erreurs.participant_absent')
    default: return t('afrolang.seance.moderation.erreurs.echec_operation')
  }
}

const enCours = ref(new Set<string>())
const erreurAffichee = ref('')

function initiales(nom: string | null | undefined): string {
  if (!nom) return '?'
  return nom
    .split(/\s+/)
    .map(s => s[0])
    .filter(Boolean)
    .slice(0, 2)
    .join('')
    .toUpperCase()
}

function libelleNiveau(n: NiveauModerateur | null | undefined): string {
  switch (n) {
    case 'admin_plateforme': return t('afrolang.seance.moderation.niveaux.admin_plateforme')
    case 'admin_salle': return t('afrolang.seance.moderation.niveaux.admin_salle')
    case 'moderateur_attitre': return t('afrolang.seance.moderation.niveaux.moderateur_attitre')
    case 'createur_salle_privee': return t('afrolang.seance.moderation.niveaux.createur_salle_privee')
    case 'demarreur': return t('afrolang.seance.moderation.niveaux.demarreur')
    case 'promu_session': return t('afrolang.seance.moderation.niveaux.promu_session')
    default: return t('afrolang.seance.moderation.niveaux.aucun')
  }
}

function estModerateurOffice(identity: string): boolean {
  return moderateursOffice.value.some(m => m.utilisateur_id === identity)
}

function estAutorise(identity: string): boolean {
  return permissionsTableauBlanc.value.some(p => p.utilisateur_id === identity)
}

// Participants à exposer (toggleables) : exclure les modérateurs d'office.
const participantsToggleables = computed(() =>
  props.participants.filter(p => !estModerateurOffice(p.identity)),
)

async function basculer(p: RoomParticipant): Promise<void> {
  erreurAffichee.value = ''
  enCours.value = new Set([...enCours.value, p.identity])
  try {
    if (estAutorise(p.identity)) {
      const res = await retirerPermissionTableauBlanc(props.sessionId, p.identity)
      if (typeof res === 'object' && 'erreur' in res) {
        erreurAffichee.value = res.erreur === 'conflit'
          ? t('afrolang.seance.moderation.erreurs.permission_moderateur')
          : t('afrolang.erreurs.retrait')
      }
    }
    else {
      const res = await accorderPermissionTableauBlanc(props.sessionId, p.identity)
      if (typeof res === 'object' && 'erreur' in res) {
        erreurAffichee.value = res.erreur === 'conflit'
          ? t('afrolang.seance.moderation.erreurs.deja_moderateur')
          : t('afrolang.seance.moderation.erreurs.attribution')
      }
    }
  }
  finally {
    const next = new Set(enCours.value)
    next.delete(p.identity)
    enCours.value = next
  }
}
</script>
