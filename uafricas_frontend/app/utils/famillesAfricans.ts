/**
 * Teintes et dessins des six familles d'applications, repris de la maquette
 * du fil v2 (FAMILLES_AGIR). Partagés par la page « Agir » et la carte
 * « Bienvenue chez vous », pour qu'une famille ait partout la même allure.
 * Clés : identifiants des catégories de `navigation-modules.ts`.
 */
export interface AllureFamille { clair: string, fonce: string, icone: string }

export const ALLURE_FAMILLES: Record<string, AllureFamille> = {
  africarise: { clair: '#F3E1D3', fonce: '#A74916', icone: 'nid' },
  opafrica: { clair: '#F8EBCB', fonce: '#8A6200', icone: 'decouvrir' },
  novagouv: { clair: '#DDEBDA', fonce: '#187A18', icone: 'loupe' },
  mindshiftlab: { clair: '#DFE0EE', fonce: '#2B2D6E', icone: 'academie' },
  africanphonie: { clair: '#FBE3D5', fonce: '#B5481F', icone: 'atelier' },
  africamood: { clair: '#EAD3BF', fonce: '#6B4226', icone: 'micro' },
}

export const allureFamille = (id: string): AllureFamille => ALLURE_FAMILLES[id] ?? ALLURE_FAMILLES.africarise!
