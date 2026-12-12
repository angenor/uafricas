/**
 * Lien du membre avec l'Afrique (migration 55, `iam.utilisateur.lien_afrique`).
 * Demandé par Diapertise et modifiable dans le profil : l'afro-descendant
 * indique aussi son pays de naissance.
 */
export type LienAfrique = 'resident_afrique' | 'diaspora' | 'afrodescendant' | 'ami_afrique'

export interface OptionLienAfrique {
  valeur: LienAfrique
  libelle: string
  description: string
}

export const LIENS_AFRIQUE: OptionLienAfrique[] = [
  {
    valeur: 'resident_afrique',
    libelle: 'Résident sur le continent',
    description: 'Vous vivez dans un pays d\'Afrique.',
  },
  {
    valeur: 'diaspora',
    libelle: 'Diaspora',
    description: 'Vous êtes né ou originaire d\'Afrique et vivez hors du continent.',
  },
  {
    valeur: 'afrodescendant',
    libelle: 'Afro-descendant',
    description: 'Vos ancêtres sont africains, vous êtes né hors d\'Afrique (Brésil, États-Unis, Caraïbes, Europe…).',
  },
  {
    valeur: 'ami_afrique',
    libelle: 'Ami de l\'Afrique',
    description: 'Sans lien de naissance ni d\'ascendance, vous voulez contribuer.',
  },
]

export function libelleLienAfrique(valeur?: string | null): string | null {
  return LIENS_AFRIQUE.find(l => l.valeur === valeur)?.libelle ?? null
}
