<template>
  <!-- Événement d'Africalive dans le fil (note v2, partie 10) : un vrai bouton
       selon le mode de suivi et le moment (avant, pendant, après). -->
  <article class="overflow-hidden rounded-lg border border-af-bordure bg-af-surface" :aria-label="evenement.titre">
    <header class="flex items-center gap-3 px-5 pt-4 pb-3">
      <span class="grid size-11 shrink-0 place-items-center rounded-full bg-[#F8EBCB]">
        <FilIcone nom="rencontrer" class="size-8" />
      </span>
      <div class="min-w-0 flex-1">
        <p class="text-[14px]/[1.4] font-bold text-af-encre">{{ libelleFormat(evenement.type) || t('accueil.cartes.evenement.titre') }}</p>
        <p class="truncate text-[12px]/[1.3] text-af-atone">
          Africalive<template v-if="lieu"> · {{ lieu }}</template>
        </p>
      </div>
      <span v-if="moment === 'pendant'" class="inline-flex shrink-0 items-center gap-1.5 rounded-sm bg-af-live px-2 py-0.5 text-[12px] font-bold text-af-surface">
        <span class="size-1.5 rounded-full bg-af-surface motion-safe:animate-pulse" aria-hidden="true" />
        {{ t('commun.etats.en_direct') }}
      </span>
    </header>

    <NuxtLink :to="`/evenements/${evenement.id}`" class="group block">
      <img
        v-if="evenement.couverture_url"
        :src="evenement.couverture_url"
        alt=""
        loading="lazy"
        class="aspect-[16/9] w-full border-y border-af-bordure object-cover"
      >
      <div class="flex items-start gap-4 px-5 pt-3 pb-3">
        <span class="grid w-16 shrink-0 place-items-center rounded bg-af-fond py-2 text-af-chocolat">
          <span class="text-[24px]/[1] tabular-nums">{{ jour }}</span>
          <span class="text-[13px]/[1.2] font-semibold">{{ mois }}</span>
        </span>
        <div class="min-w-0 flex-1">
          <p role="heading" aria-level="3" class="text-[20px]/[1.35] font-bold text-af-encre group-hover:underline">{{ evenement.titre }}</p>
          <p class="mt-1 text-[14px]/[1.4] font-semibold text-af-corps tabular-nums">
            <template v-if="evenement.ville">{{ evenement.ville }}, </template>{{ heure }}
          </p>
        </div>
      </div>
      <p v-if="evenement.description" class="line-clamp-2 px-5 pb-3 text-[15px]/[1.5] text-af-corps">{{ texteDescription }}</p>
    </NuxtLink>

    <!-- Le bouton du moment. -->
    <div class="px-5 pb-4">
      <!-- Publié avant la question, vu par son auteur : ajouter un lien. -->
      <div v-if="sansReponse && estAuteur" class="rounded border border-dashed border-af-atone-2 p-3">
        <div v-if="!formulaire" class="flex flex-wrap items-center gap-3">
          <font-awesome-icon icon="fa-solid fa-link" class="size-4 text-af-chocolat" aria-hidden="true" />
          <div class="min-w-0 flex-1">
            <p class="text-[14px] font-semibold text-af-encre">{{ t('evenements.suivi.a_distance') }}</p>
            <p class="text-[13px] text-af-atone">{{ t('evenements.suivi.sans_lien') }}</p>
          </div>
          <button type="button" class="inline-flex min-h-10 items-center gap-2 rounded bg-af-chocolat px-4 text-[14px] font-semibold text-af-surface hover:bg-af-encre" @click="formulaire = true">
            <font-awesome-icon icon="fa-solid fa-link" class="size-3.5" aria-hidden="true" />
            {{ t('evenements.suivi.ajouter_lien') }}
          </button>
        </div>
        <form v-else class="flex flex-col gap-3" @submit.prevent="enregistrerSuivi">
          <p class="text-[14px] font-semibold text-af-encre">{{ t('evenements.suivi.question') }}</p>
          <div class="flex flex-wrap gap-2">
            <button
              v-for="s in CHOIX_APRES_COUP"
              :key="s"
              type="button"
              class="min-h-10 rounded-full border px-4 text-[14px] font-semibold transition-colors duration-150"
              :class="choix === s ? 'border-af-chocolat bg-af-chocolat/10 text-af-chocolat' : 'border-af-bordure bg-af-surface text-af-encre hover:border-af-chocolat'"
              :aria-pressed="choix === s"
              @click="choix = s"
            >
              {{ t(`evenements.suivi.choix.${s}`) }}
            </button>
          </div>
          <input
            v-if="choix === 'page'"
            v-model="lien"
            type="url"
            inputmode="url"
            required
            placeholder="https://"
            :aria-label="t('evenements.suivi.lien')"
            class="h-11 rounded border border-af-bordure bg-af-surface px-3 text-[14px] focus:border-af-chocolat focus:outline-none"
          >
          <p v-if="erreur" class="text-[13px] text-af-faux" role="alert">{{ erreur }}</p>
          <div class="flex items-center justify-end gap-4">
            <button type="button" class="text-[14px] font-semibold text-af-encre underline" @click="formulaire = false">{{ t('evenements.suivi.annuler') }}</button>
            <button type="submit" :disabled="envoi" class="min-h-10 rounded bg-af-chocolat px-4 text-[14px] font-semibold text-af-surface hover:bg-af-encre disabled:opacity-60">{{ t('evenements.suivi.ajouter') }}</button>
          </div>
        </form>
      </div>

      <!-- Une page ou un réseau : le même bouton avant, pendant et après. -->
      <a
        v-else-if="suivi === 'page' && lienPose"
        :href="lienPose"
        target="_blank"
        rel="noopener noreferrer nofollow"
        class="inline-flex min-h-11 items-center gap-2 rounded border border-af-encre px-4 text-[14px] font-semibold text-af-encre hover:bg-af-fond"
      >
        <font-awesome-icon icon="fa-solid fa-arrow-up-right-from-square" class="size-3.5 rtl:-scale-x-100" aria-hidden="true" />
        {{ libellePage }}
      </a>

      <!-- Africalive, pendant : rejoindre le direct. -->
      <NuxtLink
        v-else-if="suivi === 'africalive' && moment === 'pendant'"
        :to="`/evenements/${evenement.id}/direct`"
        class="inline-flex min-h-11 items-center gap-2 rounded bg-af-live px-4 text-[14px] font-semibold text-af-surface"
      >
        <font-awesome-icon icon="fa-solid fa-tower-broadcast" class="size-4" aria-hidden="true" />
        {{ t('evenements.suivi.rejoindre_direct') }}
      </NuxtLink>

      <!-- Africalive, après : c'est fini, revoir. -->
      <div v-else-if="suivi === 'africalive' && moment === 'apres'" class="flex flex-wrap items-center gap-3">
        <span class="text-[14px] font-semibold text-af-atone">{{ t('evenements.suivi.fini') }}</span>
        <a v-if="evenement.enregistrement_url" :href="evenement.enregistrement_url" target="_blank" rel="noopener noreferrer nofollow" class="inline-flex min-h-11 items-center gap-2 rounded border border-af-encre px-4 text-[14px] font-semibold text-af-encre hover:bg-af-fond">
          <font-awesome-icon icon="fa-solid fa-play" class="size-3.5 rtl:-scale-x-100" aria-hidden="true" />
          {{ t('evenements.suivi.revoir') }}
        </a>
      </div>

      <!-- Avant (Africalive, sur place ou sans réponse) : « Me prévenir ». -->
      <div v-else-if="moment === 'avant'" class="flex flex-wrap items-center gap-x-4 gap-y-2">
        <span v-if="suivi === 'sur_place'" class="inline-flex items-center gap-1.5 text-[14px] font-semibold text-af-corps">
          <font-awesome-icon icon="fa-solid fa-location-dot" class="size-3.5 text-af-chocolat" aria-hidden="true" />
          {{ t('evenements.suivi.sur_place') }}<template v-if="lieuPrecis"> · {{ lieuPrecis }}</template>
        </span>
        <button
          type="button"
          class="inline-flex min-h-11 items-center gap-2 rounded border px-4 text-[14px] font-semibold transition-colors duration-150"
          :class="rappel.actif ? 'border-af-vert text-af-vert' : 'border-af-encre text-af-encre hover:bg-af-fond'"
          :aria-pressed="rappel.actif"
          :disabled="envoi"
          @click="basculerRappel"
        >
          <font-awesome-icon :icon="rappel.actif ? 'fa-solid fa-check' : 'fa-solid fa-bell'" class="size-3.5" aria-hidden="true" />
          {{ rappel.actif ? t('evenements.suivi.serez_prevenu') : t('evenements.suivi.me_prevenir') }}
        </button>
        <span v-if="compteARebours" class="text-[13px] text-af-atone tabular-nums">{{ compteARebours }}</span>
        <label v-if="rappel.actif" class="inline-flex items-center gap-2 text-[13px] text-af-corps">
          <input type="checkbox" :checked="rappel.par_email" class="accent-af-chocolat" :disabled="envoi" @change="changerEmail(($event.target as HTMLInputElement).checked)">
          {{ t('evenements.suivi.par_email') }}
        </label>
      </div>

      <!-- Sur place, pendant : le lieu. -->
      <p v-else-if="suivi === 'sur_place' && moment === 'pendant'" class="inline-flex items-center gap-1.5 text-[14px] font-semibold text-af-corps">
        <font-awesome-icon icon="fa-solid fa-location-dot" class="size-3.5 text-af-chocolat" aria-hidden="true" />
        {{ t('evenements.suivi.sur_place') }}<template v-if="lieuPrecis"> · {{ lieuPrecis }}</template>
      </p>
      <p v-if="message" class="mt-2 text-[13px] text-af-faux" role="alert">{{ message }}</p>
    </div>

    <footer v-if="reactionsFil" class="flex flex-wrap items-center gap-x-6 gap-y-2 border-t border-af-bordure px-4 py-3">
      <FilReactionsCarte />
    </footer>
  </article>
</template>

<script setup lang="ts">
import { useLibellesEvenement } from '~/composables/useEvenements'
import type { RappelEvenement } from '~/composables/useSuiviEvenement'
import { CLE_REACTIONS_FIL } from '~/utils/reactionsFil'
import { lienHttpsValide, reseauDuLien, type SuiviEvenement } from '~/utils/suiviEvenement'

const reactionsFil = inject(CLE_REACTIONS_FIL, null)

const props = defineProps<{
  evenement: {
    id: string
    titre: string
    description?: string | null
    type?: string | null
    pays?: string | null
    ville?: string | null
    date_heure_debut: string
    date_heure_fin?: string | null
    couverture_url?: string | null
    statut: string
    suivi?: SuiviEvenement | null
    lien_en_ligne?: string | null
    enregistrement_url?: string | null
    user?: { uid: string } | null
    rappel?: RappelEvenement
  }
}>()

/** Après coup, la carte propose les deux suivis à distance (maquette, capture 08). */
const CHOIX_APRES_COUP = ['africalive', 'page'] as const

const { t } = useI18n()
const { localeIntl } = useFormatLocale()
const route = useRoute()
const userStore = useUserStore()
const { libelleFormat } = useLibellesEvenement()
const nomTerritoire = useNomTerritoire()
const { definirSuivi, poserRappel, retirerRappel, messageDe } = useSuiviEvenement()

// Le suivi et le rappel changent sur place, sans recharger le fil.
const suivi = ref<SuiviEvenement | null>(props.evenement.suivi ?? null)
const lienPose = ref<string | null>(props.evenement.lien_en_ligne ?? null)
const rappel = reactive<RappelEvenement>({ actif: props.evenement.rappel?.actif ?? false, par_email: props.evenement.rappel?.par_email ?? false })

const estAuteur = computed(() => !!userStore.user?.id && userStore.user.id === props.evenement.user?.uid)
const sansReponse = computed(() => !suivi.value)

// L'heure avance : le bouton passe d'« avant » à « pendant » sans recharger.
const maintenant = ref(Date.now())
let minuteur: ReturnType<typeof setInterval> | undefined
onMounted(() => { minuteur = setInterval(() => { maintenant.value = Date.now() }, 30_000) })
onBeforeUnmount(() => clearInterval(minuteur))

const debut = computed(() => new Date(props.evenement.date_heure_debut).getTime())
const fin = computed(() => props.evenement.date_heure_fin ? new Date(props.evenement.date_heure_fin).getTime() : debut.value + 3 * 3_600_000)
const moment = computed<'avant' | 'pendant' | 'apres'>(() => {
  if (props.evenement.statut === 'termine' || maintenant.value >= fin.value) return 'apres'
  if (props.evenement.statut === 'en_cours' || maintenant.value >= debut.value) return 'pendant'
  return 'avant'
})

/** « dans 40 min », « dans 3 h » : seulement le dernier jour. */
const compteARebours = computed(() => {
  const ms = debut.value - maintenant.value
  if (ms <= 0 || ms > 86_400_000) return ''
  const minutes = Math.ceil(ms / 60_000)
  return minutes < 60 ? t('evenements.suivi.dans_min', { n: minutes }) : t('evenements.suivi.dans_h', { n: Math.round(minutes / 60) })
})

const lieu = computed(() =>
  [props.evenement.ville, props.evenement.pays ? nomTerritoire(props.evenement.pays) : null].filter(Boolean).join(', '))
const lieuPrecis = computed(() => props.evenement.ville || (props.evenement.pays ? nomTerritoire(props.evenement.pays) : ''))
const date = computed(() => new Date(props.evenement.date_heure_debut))
const jour = computed(() => new Intl.DateTimeFormat(localeIntl.value, { day: 'numeric' }).format(date.value))
const mois = computed(() => new Intl.DateTimeFormat(localeIntl.value, { month: 'short' }).format(date.value))
const heure = computed(() => new Intl.DateTimeFormat(localeIntl.value, { hour: '2-digit', minute: '2-digit' }).format(date.value))
const texteDescription = computed(() => (props.evenement.description ?? '').replace(/<[^>]+>/g, ' ').replace(/\s+/g, ' ').trim())

const libellePage = computed(() => {
  const r = reseauDuLien(lienPose.value)
  if (!r) return t('evenements.suivi.voir_page')
  return r.verbe === 'rejoindre' ? t('evenements.suivi.rejoindre_sur', { nom: r.nom }) : t('evenements.suivi.suivre_sur', { nom: r.nom })
})

// ── Me prévenir ──
const envoi = ref(false)
const message = ref('')
async function basculerRappel() {
  if (!userStore.isAuthenticated) return navigateTo(`/login?redirect=${encodeURIComponent(route.fullPath)}`)
  envoi.value = true
  message.value = ''
  try {
    Object.assign(rappel, rappel.actif ? await retirerRappel(props.evenement.id) : await poserRappel(props.evenement.id, false))
  }
  catch (e) { message.value = messageDe(e, t('evenements.suivi.erreurs.rappel')) }
  finally { envoi.value = false }
}
async function changerEmail(parEmail: boolean) {
  envoi.value = true
  message.value = ''
  try { Object.assign(rappel, await poserRappel(props.evenement.id, parEmail)) }
  catch (e) { message.value = messageDe(e, t('evenements.suivi.erreurs.rappel')) }
  finally { envoi.value = false }
}

// ── Ajouter un lien (l'auteur seul ; le serveur le vérifie aussi) ──
const formulaire = ref(false)
const choix = ref<'africalive' | 'page'>('page')
const lien = ref('')
const erreur = ref('')
async function enregistrerSuivi() {
  erreur.value = ''
  if (choix.value === 'page' && !lienHttpsValide(lien.value)) {
    erreur.value = t('evenements.suivi.erreurs.lien')
    return
  }
  envoi.value = true
  try {
    const r = await definirSuivi(props.evenement.id, choix.value, choix.value === 'page' ? lien.value.trim() : undefined)
    suivi.value = r.suivi
    lienPose.value = r.lien_en_ligne
    formulaire.value = false
  }
  catch (e) { erreur.value = messageDe(e, t('evenements.suivi.erreurs.enregistrer')) }
  finally { envoi.value = false }
}
</script>
