<script setup lang="ts">
/**
 * Contenu de la cloche (note, partie 14) : regroupé par jour, visages des amis,
 * filtres Tout, Non lues, Jeu, Amis, Applications, actions sur place et
 * « Régler ». Monté dans le panneau de la cloche (`compact`) et sur la page
 * `/notifications`. Filtres, « Plus tard » et réglages sont tenus par le serveur.
 */
import { iconeNotification } from '~/mocks/notifications'
import {
  cleMessageCloche, lienCloche,
  type FiltreCloche, type NotificationCloche, type ReglagesNotifications,
} from '~/composables/useNotifications'

const props = defineProps<{ compact?: boolean }>()
const emit = defineEmits<{ fermer: [] }>()

const { t } = useI18n()
const { formaterDate } = useFormatLocale()
const {
  nbNonLues, listerCloche, marquerLue, plusTard, toutMarquerLu, accepter,
  lireReglages, enregistrerReglages,
} = useNotifications()

const FILTRES: FiltreCloche[] = ['tout', 'non_lues', 'jeu', 'amis', 'applications']
const filtre = ref<FiltreCloche>('tout')
const liste = ref<NotificationCloche[]>([])
const page = ref(1)
const suite = ref(false)
const chargement = ref(false)
const erreur = ref(false)
/** Ce qui vient d'être fait sur une ligne, dit à sa place. */
const faits = reactive<Record<string, string>>({})
const enCours = ref<string | null>(null)

const charger = async (depuisDebut = true) => {
  chargement.value = true
  erreur.value = false
  try {
    if (depuisDebut) page.value = 1
    const r = await listerCloche(filtre.value, page.value)
    liste.value = depuisDebut ? r.notifications : [...liste.value, ...r.notifications]
    suite.value = r.suite
  }
  catch {
    erreur.value = true
  }
  finally {
    chargement.value = false
  }
}
const plus = () => { page.value += 1; charger(false) }
watch(filtre, () => charger())
onMounted(() => charger())

// ── Regroupement : aujourd'hui, cette semaine, plus tôt ──
const groupes = computed(() => {
  const minuit = new Date()
  minuit.setHours(0, 0, 0, 0)
  const semaine = minuit.getTime() - 6 * 864e5
  const g: Record<'aujourdhui' | 'semaine' | 'plus_tot', NotificationCloche[]> = { aujourdhui: [], semaine: [], plus_tot: [] }
  for (const n of liste.value) {
    const q = new Date(n.quand).getTime()
    g[q >= minuit.getTime() ? 'aujourdhui' : q >= semaine ? 'semaine' : 'plus_tot'].push(n)
  }
  return (Object.keys(g) as Array<keyof typeof g>).filter(k => g[k].length).map(k => ({ cle: k, items: g[k] }))
})

const quand = (iso: string) => {
  const minutes = Math.floor((Date.now() - new Date(iso).getTime()) / 60000)
  if (minutes < 1) return t('commun.temps.a_l_instant')
  if (minutes < 60) return t('social.temps.il_y_a_minutes', { n: minutes })
  const heures = Math.floor(minutes / 60)
  if (heures < 24) return t('commun.temps.il_y_a_heures', { n: heures })
  const jours = Math.floor(heures / 24)
  if (jours < 7) return t('commun.temps.il_y_a_jours', { n: jours })
  return formaterDate(iso)
}

/** Heure courte, comme la maquette : « 12 min », « 5 h », « 2 j ». */
const quandCourt = (iso: string) => {
  const minutes = Math.floor((Date.now() - new Date(iso).getTime()) / 60000)
  if (minutes < 1) return t('commun.temps.a_l_instant')
  if (minutes < 60) return t('coquille.cloche.court.minutes', { n: minutes })
  const heures = Math.floor(minutes / 60)
  if (heures < 24) return t('coquille.cloche.court.heures', { n: heures })
  const jours = Math.floor(heures / 24)
  if (jours < 7) return t('coquille.cloche.court.jours', { n: jours })
  return formaterDate(iso)
}

const nomActeur = (n: NotificationCloche) => n.acteur ? `${n.acteur.prenom} ${n.acteur.nom}`.trim() : t('social.amis.un_membre')
const texte = (n: NotificationCloche) => {
  const cle = cleMessageCloche(n)
  return cle ? t(cle, { acteur: nomActeur(n) }) : (n.message ?? '')
}

/** Titre en gras, détail dessous (maquette) : la phrase est coupée au premier « : ». */
const decoupe = (n: NotificationCloche) => {
  const phrase = texte(n).trim()
  const i = phrase.indexOf(' : ')
  if (i < 0) return { titre: phrase.replace(/\.$/, ''), detail: '' }
  const detail = phrase.slice(i + 3).trim().replace(/\.$/, '')
  return { titre: phrase.slice(0, i), detail: detail.charAt(0).toLocaleUpperCase() + detail.slice(1) }
}

// ── Actions sur place ──
type Geste = 'accepter' | 'plus_tard' | 'voir_ligue'
const gestes = (n: NotificationCloche): Geste[] => {
  if (faits[n.id]) return []
  if (n.source === 'amitie' && n.type === 'demande_recue' && n.demande_en_attente) return ['accepter', 'plus_tard']
  if (n.type === 'jeu.duel_propose' && !n.lu && /^\/activites\/duels\//.test(n.lien_action ?? '')) return ['accepter', 'plus_tard']
  if (n.type === 'jeu_ligue') return ['voir_ligue']
  return []
}

const ouvrir = async (n: NotificationCloche) => {
  marquerLue(n).catch(() => {})
  const lien = lienCloche(n)
  if (lien) {
    emit('fermer')
    await navigateTo(lien)
  }
}

const agir = async (n: NotificationCloche, g: Geste) => {
  if (g === 'voir_ligue') return ouvrir(n)
  enCours.value = n.id
  try {
    if (g === 'accepter') {
      await accepter(n)
      faits[n.id] = n.source === 'amitie' ? t('coquille.cloche.fait_ami') : t('coquille.cloche.fait_duel')
    }
    else {
      await plusTard(n)
      faits[n.id] = t('coquille.cloche.fait_plus_tard')
    }
  }
  catch {
    faits[n.id] = t('coquille.cloche.echec')
  }
  finally {
    enCours.value = null
  }
}

const toutLire = async () => {
  await toutMarquerLu()
  liste.value.forEach((n) => { n.lu = true })
}

// ── Régler ──
const regler = ref(false)
const reglages = ref<ReglagesNotifications | null>(null)
const reglageDit = ref('')
const ouvrirReglages = async () => {
  regler.value = !regler.value
  reglageDit.value = ''
  if (regler.value && !reglages.value) reglages.value = await lireReglages().catch(() => null)
}
const changerReglage = async (cle: keyof ReglagesNotifications) => {
  if (!reglages.value) return
  const avant = reglages.value[cle]
  reglages.value[cle] = !avant
  try {
    await enregistrerReglages(reglages.value)
    reglageDit.value = t('coquille.cloche.enregistre')
    charger()
  }
  catch {
    reglages.value[cle] = avant
    reglageDit.value = t('coquille.cloche.echec')
  }
}
const REGLAGES: Array<{ cle: keyof ReglagesNotifications, libelle: string }> = [
  { cle: 'jeu', libelle: 'coquille.cloche.reglage_jeu' },
  { cle: 'amis', libelle: 'coquille.cloche.reglage_amis' },
  { cle: 'applications', libelle: 'coquille.cloche.reglage_applications' },
]
</script>

<template>
  <section :aria-label="t('coquille.cloche.titre')" class="flex min-h-0 flex-1 flex-col">
    <header class="flex shrink-0 items-center gap-2.5 pb-2.5 pe-3.5 ps-[18px] pt-4">
      <h2 class="text-[21px]/[1.1] text-af-encre">{{ t('coquille.cloche.titre') }}</h2>
      <span v-if="nbNonLues" class="rounded-full bg-af-sable px-2 py-0.5 text-[12.5px] font-bold text-af-tampon">
        {{ t('coquille.cloche.nouvelles', { n: nbNonLues }, nbNonLues) }}
      </span>
      <button
        type="button"
        class="ms-auto grid size-9 place-items-center rounded transition-colors duration-150 ease-out hover:bg-af-fond hover:text-af-chocolat"
        :class="regler ? 'bg-af-fond text-af-chocolat' : 'text-af-atone'"
        :aria-pressed="regler"
        :aria-label="t('coquille.cloche.regler')"
        :title="t('coquille.cloche.regler')"
        @click="ouvrirReglages"
      >
        <AfricansIconeMenu nom="adjustments-horizontal" class="size-5" />
      </button>
    </header>

    <!-- Régler -->
    <div v-if="regler" class="border-t border-af-bordure px-[18px] pb-4 pt-1">
      <p class="mb-1.5 mt-3 text-[12px] font-bold uppercase tracking-[.08em] text-af-atone">{{ t('coquille.cloche.prevenir') }}</p>
      <p v-if="!reglages" class="py-3 text-[14px] text-af-atone">{{ t('commun.etats.chargement') }}</p>
      <template v-else>
        <label v-for="r in REGLAGES" :key="r.cle" class="flex min-h-[46px] cursor-pointer items-center justify-between gap-4 text-[14.5px]/[1.4] text-af-encre">
          <span>{{ t(r.libelle) }}</span>
          <input type="checkbox" role="switch" class="size-4 accent-af-chocolat" :checked="reglages[r.cle]" @change="changerReglage(r.cle)">
        </label>
        <label class="mt-1.5 flex min-h-[46px] cursor-pointer items-center justify-between gap-4 border-t border-af-bordure pt-2 text-[14.5px]/[1.4] text-af-encre">
          <span>
            {{ t('coquille.cloche.courriel') }}
            <small class="block text-[12px] text-af-atone">{{ t('coquille.cloche.courriel_aide') }}</small>
          </span>
          <input type="checkbox" role="switch" class="size-4 accent-af-chocolat" :checked="reglages.courriel" @change="changerReglage('courriel')">
        </label>
      </template>
      <p class="mt-2 min-h-5 text-[12px] text-af-atone" aria-live="polite">{{ reglageDit }}</p>
    </div>

    <template v-else>
      <div class="flex shrink-0 gap-1.5 overflow-x-auto border-b border-af-bordure px-[18px] pb-3 [scrollbar-width:none]" role="tablist" :aria-label="t('coquille.cloche.filtres_aria')">
        <button
          v-for="f in FILTRES"
          :key="f"
          type="button"
          role="tab"
          :aria-selected="filtre === f"
          class="flex min-h-[30px] shrink-0 items-center gap-1.5 rounded-full border px-[11px] text-[13.5px] font-semibold transition-colors duration-150 ease-out"
          :class="filtre === f ? 'border-af-encre bg-af-encre text-af-surface' : 'border-af-bordure text-af-corps hover:border-af-chocolat hover:text-af-chocolat'"
          @click="filtre = f"
        >
          {{ t(`coquille.cloche.filtre.${f}`) }}
          <b v-if="f === 'non_lues' && nbNonLues" class="min-w-[17px] rounded-full bg-af-chocolat px-1 text-center text-[11px]/[17px] tabular-nums text-af-surface">{{ nbNonLues }}</b>
        </button>
      </div>

      <div class="pb-1.5" :class="props.compact ? 'min-h-0 flex-1 overflow-y-auto [scrollbar-width:thin]' : ''">
        <p v-if="chargement && !liste.length" class="p-5 text-center text-[14px] text-af-atone">{{ t('commun.etats.chargement') }}</p>
        <p v-else-if="erreur" class="p-5 text-center text-[14px] text-af-faux">{{ t('coquille.cloche.echec') }}</p>
        <div v-else-if="!liste.length" class="grid justify-items-center gap-1 px-5 py-9 text-center">
          <span class="grid size-11 place-items-center rounded-full bg-af-fond text-af-atone"><AfricansIconeMenu nom="bell" class="size-[22px]" /></span>
          <p class="mt-2 font-af-titre text-[17px] text-af-encre">{{ filtre === 'tout' ? t('coquille.cloche.aucune') : t('coquille.cloche.aucune_filtre') }}</p>
        </div>

        <template v-for="g in groupes" :key="g.cle">
          <p role="heading" aria-level="3" class="px-[18px] pb-1.5 pt-3.5 text-[11.5px]/[1] font-bold uppercase tracking-[.08em] text-af-atone">
            {{ t(`coquille.cloche.groupe.${g.cle}`) }}
          </p>
          <ul>
            <li
              v-for="n in g.items"
              :key="n.source + n.id"
              class="relative"
              :class="!n.lu && 'bg-af-sable/35 before:absolute before:inset-y-0 before:start-0 before:w-[3px] before:bg-af-chocolat'"
            >
              <button
                type="button"
                class="grid w-full grid-cols-[46px_minmax(0,1fr)_auto] items-start gap-3 pb-[11px] pe-4 ps-[18px] pt-[11px] text-start transition-colors duration-150 ease-out hover:bg-af-fond"
                @click="ouvrir(n)"
              >
                <span class="relative size-11">
                  <AfricansAvatar v-if="n.acteur" :nom="nomActeur(n)" :src="urlMedia(n.acteur.photo_url)" :taille="44" />
                  <span v-else class="grid size-11 place-items-center rounded-full bg-af-sable text-af-chocolat">
                    <font-awesome-icon :icon="['fas', iconeNotification(n.type)]" class="text-[17px]" />
                  </span>
                  <span
                    v-if="n.acteur"
                    class="absolute -bottom-[3px] -end-1 grid size-[22px] place-items-center rounded-full border-2 bg-af-chocolat text-[10px] text-af-surface"
                    :class="n.lu ? 'border-af-surface' : 'border-af-sable'"
                    aria-hidden="true"
                  >
                    <font-awesome-icon :icon="['fas', iconeNotification(n.type)]" />
                  </span>
                </span>
                <span class="grid min-w-0 gap-0.5 pt-0.5">
                  <b class="text-[15px]/[1.3] text-af-encre" :class="n.lu ? 'font-semibold' : 'font-bold'">{{ decoupe(n).titre }}</b>
                  <small v-if="decoupe(n).detail" class="text-[13.5px]/[1.35] text-af-atone">{{ decoupe(n).detail }}</small>
                </span>
                <span class="flex flex-col items-end gap-2 pt-[3px]">
                  <time :datetime="n.quand" :title="quand(n.quand)" class="whitespace-nowrap text-[12.5px] tabular-nums text-af-atone">{{ quandCourt(n.quand) }}</time>
                  <i v-if="!n.lu" class="size-[9px] rounded-full bg-af-chocolat"><span class="sr-only">{{ t('social.notifications.non_lue') }}</span></i>
                </span>
              </button>
              <div v-if="gestes(n).length || faits[n.id]" class="-mt-[3px] flex flex-wrap items-center gap-2 pb-3 pe-4 ps-[76px]" aria-live="polite">
                <p v-if="faits[n.id]" class="flex items-center gap-1.5 text-[13.5px] font-semibold text-af-vert">
                  <AfricansIconeMenu nom="check" class="size-4" />{{ faits[n.id] }}
                </p>
                <button
                  v-for="(g2, i) in gestes(n)"
                  :key="g2"
                  type="button"
                  :disabled="enCours === n.id"
                  class="min-h-8 rounded border px-3.5 text-[13.5px] font-bold transition-colors duration-150 ease-out disabled:opacity-50"
                  :class="i === 0 ? 'border-af-chocolat bg-af-chocolat text-af-surface hover:bg-af-chocolat-fonce' : 'border-af-encre text-af-encre hover:bg-af-fond'"
                  @click="agir(n, g2)"
                >
                  {{ t(`coquille.cloche.${g2}`) }}
                </button>
              </div>
            </li>
          </ul>
        </template>

        <div v-if="suite" class="p-3 text-center">
          <button type="button" class="text-[13.5px] font-semibold text-af-chocolat hover:underline" :disabled="chargement" @click="plus">
            {{ t('coquille.cloche.plus_anciennes') }}
          </button>
        </div>
      </div>

      <footer v-if="nbNonLues || props.compact" class="flex shrink-0 justify-between gap-3 border-t border-af-bordure px-[18px] py-3">
        <button v-if="nbNonLues" type="button" class="text-[13.5px] font-semibold text-af-atone hover:text-af-chocolat hover:underline" @click="toutLire">
          {{ t('coquille.cloche.tout_lu') }}
        </button>
        <NuxtLink v-if="props.compact" to="/notifications" class="ms-auto text-[13.5px] font-bold text-af-chocolat hover:underline" @click="emit('fermer')">
          {{ t('coquille.cloche.voir_toutes') }}
        </NuxtLink>
      </footer>
    </template>
  </section>
</template>
