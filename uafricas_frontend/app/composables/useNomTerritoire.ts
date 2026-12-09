/**
 * Nom d'un territoire dans la langue courante (feature 015-i18n).
 *
 * Accepte un code ISO2 (`sn`, `SN`) ou un nom français (« Sénégal »,
 * « RD Congo »…) et renvoie le nom localisé ; une valeur non reconnue
 * (ville, région, « Autre »…) est rendue telle quelle. AFFICHAGE UNIQUEMENT :
 * la valeur d'une `<option>`, celle envoyée à l'API et les comparaisons
 * restent la valeur d'origine.
 *
 * À appeler dans `setup` ; la fonction rendue est réactive à la langue
 * lorsqu'elle est utilisée dans le template ou un `computed`.
 */
import { isoDepuisNomFr, nomTerritoireLocalise } from '~/utils/carteAfrique'

export function useNomTerritoire() {
  const { localeIntl } = useFormatLocale()
  /**
   * `nomOuCode` : nom français ou code ISO2. `iso` (facultatif) : code ISO2
   * connu par ailleurs (référentiel pays de l'API) — prioritaire, le nom
   * français servant alors de repli et de libellé en français.
   */
  return (nomOuCode: string | null | undefined, iso?: string | null): string => {
    if (!nomOuCode) return iso ? nomTerritoireLocalise(iso.toLowerCase(), localeIntl.value) : (nomOuCode ?? '')
    const locale = localeIntl.value
    const valeur = nomOuCode.trim()
    const enFrancais = locale.toLowerCase().startsWith('fr')
    if (iso) return enFrancais ? nomOuCode : nomTerritoireLocalise(iso.toLowerCase(), locale, nomOuCode)
    if (/^[a-z]{2}$/i.test(valeur)) return nomTerritoireLocalise(valeur.toLowerCase(), locale)
    if (enFrancais) return nomOuCode
    const code = isoDepuisNomFr(valeur)
    return code ? nomTerritoireLocalise(code, locale, nomOuCode) : nomOuCode
  }
}
