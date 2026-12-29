import type { EchangeSuivi } from '~/composables/useMarche'

/** Ce qu'un membre a apporté au marché, en une seule liste, la plus récente d'abord. */
export interface Mien {
  annonces: Array<{ id: string, titre: string, etat: string, date: string, genre: string, filiere: string | null, de: string | null, vers: string | null }>
  suivis: Array<[string, string]>
  prix: Array<{ id: string, filiere: string, ville: string, montant: number, devise: string, date: string, voix: number }>
  donnees: Array<{ id: string, texte: string, etat: string, motif: string | null, date: string }>
  organisations: Array<{ id: string, nom: string, type: string, etat: string, motif: string | null, date: string }>
  camions: Array<{ id: string, produit: string | null, de: string, vers: string, tonnes: number }>
  favoris: number
  echanges: EchangeSuivi[]
}
export interface ContributionMarche { k: 'annonce' | 'prix' | 'donnee' | 'organisation', t: string, e: 'ok' | 'non' | 'attente', date: string, motif: string | null, vers: string }

const R = '/marche-africain'
/** Un seul mot d'état pour toutes les contributions. */
const etat = (e: string) => (['publiee', 'publie', 'sure', 'acceptee', 'approuvee'].includes(e) ? 'ok' : ['refusee', 'refuse', 'suspendue', 'suspendu', 'retiree'].includes(e) ? 'non' : 'attente')

export const contributionsDe = (d: Mien, nomFiliere: (f: string) => string, nombre: (n: number) => string): ContributionMarche[] => [
  ...d.annonces.map(a => ({ k: 'annonce' as const, t: a.titre, e: etat(a.etat), date: a.date, motif: null, vers: `${R}/${a.id}` })),
  ...d.prix.map(p => ({ k: 'prix' as const, t: `${nomFiliere(p.filiere)}, ${p.ville} : ${nombre(Number(p.montant))} ${p.devise}`, e: p.voix >= 3 ? 'ok' : 'attente', date: p.date, motif: null, vers: `${R}/activites/prix?filiere=${p.filiere}` })),
  ...d.donnees.map(y => ({ k: 'donnee' as const, t: y.texte, e: etat(y.etat), date: y.date, motif: y.motif, vers: '' })),
  ...d.organisations.map(o => ({ k: 'organisation' as const, t: o.nom, e: etat(o.etat), date: o.date, motif: o.motif, vers: `${R}/zlecaf/mes-fiches` })),
].map(y => ({ ...y, e: y.e as ContributionMarche['e'] })).sort((a, b) => b.date.localeCompare(a.date))
