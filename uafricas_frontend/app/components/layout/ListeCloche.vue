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

const nomActeur = (n: NotificationCloche) => n.acteur ? `${n.acteur.prenom} ${n.acteur.nom}`.trim() : t('social.amis.un_membre')
const texte = (n: NotificationCloche) => {
  const cle = cleMessageCloche(n)
  return cle ? t(cle, { acteur: nomActeur(n) }) : (n.message ?? '')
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
  <section :aria-label="t('coquille.cloche.titre')">
    <header class="flex items-center gap-2 border-b border-af-bordure px-4 py-3">
      <h2 class="text-[17px]/[1.3] text-af-encre">{{ t('coquille.cloche.titre') }}</h2>
      <span v-if="nbNonLues" class="rounded-full bg-af-chocolat/10 px-2 py-0.5 text-[12px] font-semibold text-af-chocolat">
        {{ t('coquille.cloche.nouvelles', { n: nbNonLues }, nbNonLues) }}
      </span>
      <span class="flex-1" />
      <button
        v-if="nbNonLues && !regler"
        type="button"
        class="text-[13px] text-af-chocolat hover:underline"
        @click="toutLire"
      >
        {{ t('coquille.cloche.tout_lu') }}
      </button>
      <button
        type="button"
        class="grid size-8 place-items-center rounded-full border transition-colors duration-150"
        :class="regler ? 'border-af-chocolat bg-af-chocolat text-af-surface' : 'border-af-bordure text-af-atone hover:border-af-chocolat hover:text-af-chocolat'"
        :aria-pressed="regler"
        :aria-label="t('coquille.cloche.regler')"
        :title="t('coquille.cloche.regler')"
        @click="ouvrirReglages"
      >
        <font-awesome-icon icon="fa-solid fa-sliders" class="text-[13px]" />
      </button>
    </header>

    <!-- Régler -->
    <div v-if="regler" class="px-4 py-3">
      <p class="mb-2 text-[13px] font-semibold text-af-atone">{{ t('coquille.cloche.prevenir') }}</p>
      <p v-if="!reglages" class="py-3 text-[14px] text-af-atone">{{ t('commun.etats.chargement') }}</p>
      <template v-else>
        <label v-for="r in REGLAGES" :key="r.cle" class="flex cursor-pointer items-center gap-3 py-2 text-[14px]/[1.4] text-af-encre">
          <span class="flex-1">{{ t(r.libelle) }}</span>
          <input type="checkbox" role="switch" class="size-4 accent-af-chocolat" :checked="reglages[r.cle]" @change="changerReglage(r.cle)">
        </label>
        <label class="mt-1 flex cursor-pointer items-start gap-3 border-t border-af-bordure pt-3 text-[14px]/[1.4] text-af-encre">
          <span class="flex-1">
            {{ t('coquille.cloche.courriel') }}
            <small class="block text-[12px] text-af-atone">{{ t('coquille.cloche.courriel_aide') }}</small>
          </span>
          <input type="checkbox" role="switch" class="mt-1 size-4 accent-af-chocolat" :checked="reglages.courriel" @change="changerReglage('courriel')">
        </label>
      </template>
      <p class="mt-2 min-h-5 text-[12px] text-af-atone" aria-live="polite">{{ reglageDit }}</p>
    </div>

    <template v-else>
      <div class="flex gap-1 overflow-x-auto border-b border-af-bordure px-3 py-2" role="tablist" :aria-label="t('coquille.cloche.filtres_aria')">
        <button
          v-for="f in FILTRES"
          :key="f"
          type="button"
          role="tab"
          :aria-selected="filtre === f"
          class="flex shrink-0 items-center gap-1.5 rounded-full border px-3 py-1 text-[13px] transition-colors duration-150"
          :class="filtre === f ? 'border-af-encre bg-af-encre text-af-surface' : 'border-af-bordure text-af-corps hover:border-af-chocolat hover:text-af-chocolat'"
          @click="filtre = f"
        >
          {{ t(`coquille.cloche.filtre.${f}`) }}
          <b v-if="f === 'non_lues' && nbNonLues" class="tabular-nums">{{ nbNonLues }}</b>
        </button>
      </div>

      <div :class="props.compact ? 'max-h-[60vh] overflow-y-auto' : ''">
        <p v-if="chargement && !liste.length" class="p-5 text-center text-[14px] text-af-atone">{{ t('commun.etats.chargement') }}</p>
        <p v-else-if="erreur" class="p-5 text-center text-[14px] text-af-faux">{{ t('coquille.cloche.echec') }}</p>
        <div v-else-if="!liste.length" class="p-6 text-center">
          <font-awesome-icon icon="fa-solid fa-bell" class="mb-2 text-2xl text-af-atone" />
          <p class="text-[14px] text-af-atone">{{ filtre === 'tout' ? t('coquille.cloche.aucune') : t('coquille.cloche.aucune_filtre') }}</p>
        </div>

        <template v-for="g in groupes" :key="g.cle">
          <h3 class="bg-af-fond px-4 py-1.5 font-sans text-[12px] font-semibold uppercase tracking-wide text-af-atone">
            {{ t(`coquille.cloche.groupe.${g.cle}`) }}
          </h3>
          <ul>
            <li
              v-for="n in g.items"
              :key="n.source + n.id"
              class="border-b border-af-bordure last:border-b-0"
              :class="!n.lu && 'bg-af-chocolat/5'"
            >
              <button type="button" class="flex w-full items-start gap-3 px-4 pt-3 text-start" :class="gestes(n).length || faits[n.id] ? 'pb-1' : 'pb-3'" @click="ouvrir(n)">
                <span class="relative shrink-0">
                  <AfricansAvatar v-if="n.acteur" :nom="nomActeur(n)" :src="urlMedia(n.acteur.photo_url)" :taille="40" />
                  <span v-else class="grid size-10 place-items-center rounded-full bg-af-fond text-af-chocolat">
                    <font-awesome-icon :icon="['fas', iconeNotification(n.type)]" />
                  </span>
                  <span
                    v-if="n.acteur"
                    class="absolute -bottom-0.5 -end-0.5 grid size-5 place-items-center rounded-full border border-af-surface bg-af-fond text-[10px] text-af-chocolat"
                    aria-hidden="true"
                  >
                    <font-awesome-icon :icon="['fas', iconeNotification(n.type)]" />
                  </span>
                </span>
                <span class="min-w-0 flex-1">
                  <span class="block text-[14px]/[1.4]" :class="n.lu ? 'text-af-corps' : 'font-semibold text-af-encre'">{{ texte(n) }}</span>
                  <span class="text-[12px] text-af-atone">{{ quand(n.quand) }}</span>
                </span>
                <span v-if="!n.lu" class="mt-1.5 size-2 shrink-0 rounded-full bg-af-chocolat">
                  <span class="sr-only">{{ t('social.notifications.non_lue') }}</span>
                </span>
              </button>
              <div v-if="gestes(n).length || faits[n.id]" class="flex flex-wrap items-center gap-2 pb-3 ps-[68px] pe-4" aria-live="polite">
                <p v-if="faits[n.id]" class="text-[13px] text-af-vert">
                  <font-awesome-icon icon="fa-solid fa-check" class="me-1" />{{ faits[n.id] }}
                </p>
                <button
                  v-for="(g2, i) in gestes(n)"
                  :key="g2"
                  type="button"
                  :disabled="enCours === n.id"
                  class="rounded px-3 py-1.5 text-[13px] font-semibold transition-colors duration-150 disabled:opacity-50"
                  :class="i === 0 ? 'bg-af-chocolat text-af-surface hover:bg-af-encre' : 'border border-af-encre text-af-encre hover:border-af-chocolat hover:text-af-chocolat'"
                  @click="agir(n, g2)"
                >
                  {{ t(`coquille.cloche.${g2}`) }}
                </button>
              </div>
            </li>
          </ul>
        </template>

        <div v-if="suite" class="p-3 text-center">
          <button type="button" class="text-[13px] text-af-chocolat hover:underline" :disabled="chargement" @click="plus">
            {{ t('coquille.cloche.plus_anciennes') }}
          </button>
        </div>
      </div>

      <div v-if="props.compact" class="border-t border-af-bordure px-4 py-2 text-center">
        <NuxtLink to="/notifications" class="text-[13px] text-af-chocolat hover:underline" @click="emit('fermer')">
          {{ t('coquille.cloche.voir_toutes') }}
        </NuxtLink>
      </div>
    </template>
  </section>
</template>
