/**
 * Ancienneté décomposée, SANS texte : la source unique des seuils de
 * l'horodatage relatif. `useFormatLocale().formaterRelatif` la met en mots
 * dans la langue courante, si bien qu'un seuil ajusté ici l'est partout.
 */
export function ancienneteDepuis(iso: string): { unite: 'instant' | 'heures' | 'jours' | 'date', valeur: number } {
  const ms = Date.now() - new Date(iso).getTime()
  const heures = Math.floor(ms / 3_600_000)
  if (heures < 1) return { unite: 'instant', valeur: 0 }
  if (heures < 24) return { unite: 'heures', valeur: heures }
  const jours = Math.floor(heures / 24)
  if (jours < 31) return { unite: 'jours', valeur: jours }
  return { unite: 'date', valeur: 0 }
}

