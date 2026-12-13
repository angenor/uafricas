import type { LocationQuery } from 'vue-router'

/**
 * Recopie dans `filtres` les valeurs de l'adresse (`?etat=publie`).
 *
 * `AdminFilters` le fait déjà pour toute liste. Une page dont le GABARIT
 * dépend d'un filtre (colonnes, sélection, message de liste vide) doit
 * l'appeler elle-même dans son setup : sur le navigateur, le gabarit de la
 * page est évalué avant la mise en place de la barre de filtres, et le rendu
 * différerait de celui du serveur.
 */
export function lireFiltresAdresse(query: LocationQuery, filtres: Record<string, string>, cles: string[]) {
  for (const cle of cles) {
    const v = query[cle]
    if (typeof v === 'string' && v !== '') filtres[cle] = v
  }
}
