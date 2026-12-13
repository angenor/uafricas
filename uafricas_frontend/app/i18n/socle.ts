/**
 * Constantes et types partagés du socle i18n (feature 015-i18n), importés par
 * `plugins/i18n.ts`, `composables/useLangue.ts` et `useFormatLocale.ts`.
 * Hors de `utils/` volontairement : rien ici ne doit être auto-importé.
 */

/** Cookie de préférence de langue (1 an, `sameSite: lax`). */
export const COOKIE_LANGUE = 'uafricas_langue'

/** Langue source, de repli, et seule langue du back-office. */
export const LANGUE_DEFAUT = 'fr'

/** Une langue active telle que la sert `GET /api/i18n/langues`. */
export interface LanguePublique {
  code: string
  libelle_natif: string
  direction: 'ltr' | 'rtl'
  est_defaut: boolean
}
