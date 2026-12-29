/**
 * Dates et nombres dans la langue COURANTE (feature 015-i18n) — remplace
 * `toLocaleDateString('fr-FR')`, `format(…, { locale: fr })`, etc.
 *
 * Toutes les fonctions acceptent une `Date`, une chaîne ISO ou un horodatage
 * en millisecondes, et rendent `''` pour une valeur absente ou invalide (un
 * champ vide vaut mieux que « Invalid Date » à l'écran).
 *
 * À appeler dans `setup` (elles lisent la locale via `useI18n`), puis à
 * utiliser librement dans le template : elles sont réactives à la langue.
 */
import { useI18n } from 'vue-i18n'
import { enGB, es, fr, pt } from 'date-fns/locale'
import type { Locale } from 'date-fns'
import { ancienneteDepuis } from '~/utils/dates'

export type DateEntree = Date | string | number | null | undefined

/**
 * Étiquette `Intl` d'une langue de l'interface. `fr` → `fr-FR` (rendu
 * identique à l'existant), `en` → `en-GB` (jour/mois/année, usage dominant
 * sur le continent), `pt` → `pt-PT` (norme européenne/africaine, comme les
 * textes ; `pt` seul vaut `pt-BR` pour `Intl`), `ar` → chiffres latins (les
 * nombres de l'interface restent lisibles d'un bout à l'autre du continent),
 * toute autre langue passe telle quelle à `Intl`.
 *
 * Haoussa, zoulou, yoruba, malgache, igbo, wolof, lingala et fulfulde → français,
 * langue de repli du site : Node connaît leurs dates, Chrome non (il prendrait la
 * langue du navigateur). Le serveur écrivait donc un texte et le navigateur un
 * autre, et l'hydratation échouait. Ne les rendre à `Intl` que le jour où
 * `Intl.DateTimeFormat.supportedLocalesOf` les accepte dans Chrome.
 */
const ETIQUETTES_INTL: Record<string, string> = { fr: 'fr-FR', en: 'en-GB', pt: 'pt-PT', ar: 'ar-u-nu-latn', ha: 'fr-FR', zu: 'fr-FR', yo: 'fr-FR', mg: 'fr-FR', ig: 'fr-FR', wo: 'fr-FR', ln: 'fr-FR', ff: 'fr-FR' }
/** Locales date-fns embarquées ; les autres langues n'en ont pas (`undefined`). */
const LOCALES_DATE_FNS: Record<string, Locale> = { fr, en: enGB, es, pt }

function enDate(valeur: DateEntree): Date | null {
  if (valeur === null || valeur === undefined || valeur === '') return null
  // « 2026-09-04 » est un jour du calendrier, pas minuit à Londres : lu tel quel, il
  // devenait la veille pour qui vit en Amérique.
  const jour = typeof valeur === 'string' ? /^(\d{4})-(\d{2})-(\d{2})$/.exec(valeur) : null
  const d = jour ? new Date(+jour[1]!, +jour[2]! - 1, +jour[3]!, 12) : valeur instanceof Date ? valeur : new Date(valeur)
  return Number.isNaN(d.getTime()) ? null : d
}

export function useFormatLocale() {
  const { locale, t } = useI18n({ useScope: 'global' })

  /** Étiquette BCP-47 passée à `Intl` (`fr-FR`, `en-GB`, `pt`…). */
  const localeIntl = computed(() => ETIQUETTES_INTL[locale.value] ?? locale.value)
  /** Locale date-fns de la langue courante, `undefined` si non embarquée (date-fns retombe alors sur l'anglais US). */
  const localeDateFns = computed<Locale | undefined>(() => LOCALES_DATE_FNS[locale.value])

  /** Date longue : « 8 décembre 2026 » / « 8 December 2026 ». `options` remplace le format par défaut. */
  function formaterDate(valeur: DateEntree, options: Intl.DateTimeFormatOptions = { day: 'numeric', month: 'long', year: 'numeric' }): string {
    const d = enDate(valeur)
    return d ? new Intl.DateTimeFormat(localeIntl.value, options).format(d) : ''
  }

  /** Date courte numérique : « 08/12/2026 ». */
  function formaterDateCourte(valeur: DateEntree): string {
    return formaterDate(valeur, { day: '2-digit', month: '2-digit', year: 'numeric' })
  }

  /** Date et heure : « 8 décembre 2026 à 14:30 » / « 8 December 2026 at 14:30 ». */
  function formaterDateHeure(valeur: DateEntree, options: Intl.DateTimeFormatOptions = { day: 'numeric', month: 'long', year: 'numeric', hour: '2-digit', minute: '2-digit' }): string {
    return formaterDate(valeur, options)
  }

  /** Heure seule : « 14:30 ». Une chaîne `HH:MM[:SS]` (colonne SQL `TIME`) est acceptée telle quelle. */
  function formaterHeure(valeur: DateEntree): string {
    if (typeof valeur === 'string' && /^\d{1,2}:\d{2}(:\d{2})?$/.test(valeur)) {
      const [h, m] = valeur.split(':')
      valeur = new Date(2000, 0, 1, Number(h), Number(m))
    }
    return formaterDate(valeur, { hour: '2-digit', minute: '2-digit' })
  }

  /** Jour de la semaine + date : « lundi 8 décembre » / « Monday 8 December ». */
  function formaterJour(valeur: DateEntree): string {
    return formaterDate(valeur, { weekday: 'long', day: 'numeric', month: 'long' })
  }

  /** Nombre : « 12 345,6 » / « 12,345.6 ». `options` = `Intl.NumberFormatOptions` (devise, pourcentage…). */
  function formaterNombre(valeur: number | null | undefined, options?: Intl.NumberFormatOptions): string {
    if (valeur === null || valeur === undefined || Number.isNaN(valeur)) return ''
    return new Intl.NumberFormat(localeIntl.value, options).format(valeur)
  }

  /** Nombre abrégé : « 12,3 k » / « 12.3K ». Pour les compteurs (vues, abonnés). */
  function formaterNombreCompact(valeur: number | null | undefined): string {
    return formaterNombre(valeur, { notation: 'compact', maximumFractionDigits: 1 })
  }

  /**
   * Ancienneté courte du fil : « à l'instant », « il y a 3 h », « il y a 2 j »,
   * puis date courte au-delà de 31 jours. Mêmes seuils que `utils/dates.ts`.
   */
  function formaterRelatif(valeur: DateEntree): string {
    const d = enDate(valeur)
    if (!d) return ''
    const { unite, valeur: n } = ancienneteDepuis(d.toISOString())
    if (unite === 'instant') return t('commun.temps.a_l_instant')
    if (unite === 'heures') return t('commun.temps.il_y_a_heures', { n })
    if (unite === 'jours') return t('commun.temps.il_y_a_jours', { n })
    return formaterDateCourte(d)
  }

  /** Ancienneté en toutes lettres via `Intl.RelativeTimeFormat` : « il y a 3 jours » / « 3 days ago », « dans 2 heures ». */
  function formaterRelatifLong(valeur: DateEntree): string {
    const d = enDate(valeur)
    if (!d) return ''
    const secondes = Math.round((d.getTime() - Date.now()) / 1000)
    const paliers: [Intl.RelativeTimeFormatUnit, number][] = [
      ['year', 31_536_000], ['month', 2_592_000], ['week', 604_800],
      ['day', 86_400], ['hour', 3_600], ['minute', 60],
    ]
    const rtf = new Intl.RelativeTimeFormat(localeIntl.value, { numeric: 'auto' })
    for (const [unite, s] of paliers) {
      if (Math.abs(secondes) >= s) return rtf.format(Math.round(secondes / s), unite)
    }
    return rtf.format(0, 'second')
  }

  /** Durée en secondes → « 1:05:09 » ou « 4:07 » (lecteurs audio/vidéo). Indépendante de la langue. */
  function formaterDuree(secondes: number | null | undefined): string {
    if (secondes === null || secondes === undefined || !Number.isFinite(secondes) || secondes < 0) return ''
    const total = Math.floor(secondes)
    const h = Math.floor(total / 3600)
    const m = Math.floor((total % 3600) / 60)
    const s = String(total % 60).padStart(2, '0')
    return h > 0 ? `${h}:${String(m).padStart(2, '0')}:${s}` : `${m}:${s}`
  }

  return {
    localeIntl,
    localeDateFns,
    formaterDate,
    formaterDateCourte,
    formaterDateHeure,
    formaterHeure,
    formaterJour,
    formaterNombre,
    formaterNombreCompact,
    formaterRelatif,
    formaterRelatifLong,
    formaterDuree,
  }
}
