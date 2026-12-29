// Ce que tous les morceaux de l'accueil écrivent de la même façon.
import type { LangueCarte } from './donnees'

export function useTextesCarte() {
  const { localeIntl } = useFormatLocale()
  const nomTerritoire = useNomTerritoire()
  const { t } = useI18n()

  const nomPays = (iso: string) => (iso ? nomTerritoire(iso) : t('afrolang.carte.pays_inconnu'))
  return {
    nomPays,
    /** « Nigeria +2 » */
    lieuDe: (l: LangueCarte) => nomPays(l.principal) + (l.pays.length > 1 ? ` +${l.pays.length - 1}` : ''),
    nombre: (n: number) => n.toLocaleString(localeIntl.value),
    comparer: (a: string, b: string) => a.localeCompare(b, localeIntl.value),
  }
}
