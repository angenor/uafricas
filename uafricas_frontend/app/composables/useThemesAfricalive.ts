import { THEMES_AFRICALIVE, THEME_AUTRE } from '~/utils/themesAfricalive'

/** Sujets de vidéos par thème. Rédigés en français et en anglais. */
export type SujetsParTheme = Record<string, string[]>

/** Thèmes communs à Africalive et à Africans International. */
export const useThemesAfricalive = () => {
  const { t, locale } = useI18n()
  const { localeIntl } = useFormatLocale()

  const estTheme = (id: string | null | undefined): id is string =>
    !!id && (id === THEME_AUTRE || THEMES_AFRICALIVE.includes(id))

  /** Nom traduit ; chaîne vide si l'identifiant n'est pas un thème. */
  const nomTheme = (id: string | null | undefined): string => {
    if (!estTheme(id)) return ''
    return id === THEME_AUTRE ? t('themes.choix.autre') : t(`themes.noms.${id}`)
  }

  /** Thèmes rangés par ordre alphabétique de la langue affichée. */
  const themes = computed(() =>
    THEMES_AFRICALIVE
      .map(id => ({ id, nom: t(`themes.noms.${id}`) }))
      .sort((a, b) => a.nom.localeCompare(b.nom, localeIntl.value)),
  )

  // Hors des messages d'interface : 538 phrases n'ont pas à voyager avec chaque page.
  const chargerSujets = async (): Promise<SujetsParTheme> =>
    locale.value === 'en'
      ? (await import('~/contenus/sujets-africalive/en.json')).default
      : (await import('~/contenus/sujets-africalive/fr.json')).default

  /**
   * Thème d'une initiative : « Autre » s'efface devant sa précision, et les
   * fiches d'avant les thèmes n'ont qu'un domaine.
   */
  const libelleInitiative = (theme: string | null | undefined, domaine: string | null | undefined): string =>
    (theme === THEME_AUTRE && domaine) || nomTheme(theme) || domaine || ''

  return { themes, nomTheme, estTheme, libelleInitiative, chargerSujets }
}
