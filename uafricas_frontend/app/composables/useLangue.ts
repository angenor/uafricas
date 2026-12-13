/**
 * Langue de l'interface (feature 015-i18n).
 *
 * L'état vit dans le plugin `plugins/i18n.ts` (instance vue-i18n + `useState`
 * transmis du serveur au client) ; ce composable n'en est que la façade.
 *
 * - `langues`          : langues actives (`code`, `libelle_natif`, `direction`, `est_defaut`), triées.
 * - `langueCourante`   : code de la langue EFFECTIVE (toujours `fr` sur `/admin/**`).
 * - `languePreferee`   : code choisi par l'utilisateur (cookie `uafricas_langue`), même sur l'admin.
 * - `direction`        : `'ltr'` ou `'rtl'` pour la langue effective.
 * - `changerLangue(c)` : charge les messages si besoin, pose le cookie 1 an, bascule l'interface
 *                        (sauf sur l'admin, qui reste en `fr`) ; `<html lang dir>` suit seul.
 */
import { useI18n } from 'vue-i18n'
import { LANGUE_DEFAUT, type LanguePublique } from '~/i18n/socle'

export function useLangue() {
  const { locale } = useI18n({ useScope: 'global' })
  const { $i18nSocle } = useNuxtApp()

  const langues = useState<LanguePublique[]>('i18n-langues', () => [])
  const languePreferee = useState<string>('i18n-langue', () => LANGUE_DEFAUT)

  const langueCourante = computed(() => locale.value)
  const direction = computed<'ltr' | 'rtl'>(
    () => langues.value.find(l => l.code === locale.value)?.direction ?? 'ltr',
  )

  async function changerLangue(code: string): Promise<void> {
    await $i18nSocle.changer(code)
  }

  return { langues, langueCourante, languePreferee, direction, changerLangue }
}
