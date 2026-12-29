/** Les quatre familles de l'annuaire et leurs seize métiers (`ck_acteur_type`, migration 120). */
export const FAMILLES_ACTEUR: Array<{ cle: string, icone: string, types: string[] }> = [
  { cle: 'officiels', icone: 'building-bank', types: ['autorite_commerce', 'douane', 'normes_controle', 'sante_vegetale', 'promotion_export'] },
  { cle: 'appuis', icone: 'lifebuoy', types: ['chambre_commerce', 'organisme_filiere', 'paiement_assurance', 'juriste_interprete', 'autre_metier'] },
  { cle: 'marchands', icone: 'building-store', types: ['vendeur', 'acheteur', 'entrepot'] },
  { cle: 'transit', icone: 'truck', types: ['transporteur', 'transitaire', 'port_chargeur'] },
]
export const ICONE_ACTEUR: Record<string, string> = {
  autorite_commerce: 'gavel', douane: 'badge', normes_controle: 'certificate', sante_vegetale: 'leaf', promotion_export: 'speakerphone',
  chambre_commerce: 'building-bank', organisme_filiere: 'plant', paiement_assurance: 'coins', juriste_interprete: 'language', autre_metier: 'plus',
  vendeur: 'building-store', acheteur: 'package', entrepot: 'snowflake', transporteur: 'truck', transitaire: 'file-text', port_chargeur: 'ship',
}
export const familleDe = (type: string) => FAMILLES_ACTEUR.find(f => f.types.includes(type))?.cle ?? 'appuis'
