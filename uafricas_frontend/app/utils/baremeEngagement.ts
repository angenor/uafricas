/**
 * Phrases en clair du barème d'engagement (back-office).
 *
 * Le barème se lit comme une règle du jeu : « J'aime reçu sur un contenu,
 * au plus 50 points par jour et 600 par mois ». Les clés techniques
 * (`jaime_recu`) ne passent qu'en petit, dans le panneau de modification.
 */
import type { AdminBadge, AdminCategorie, AdminNiveau, AdminRegle } from '~/composables/useAdminEngagement'

const nombre = (n: number) => n.toLocaleString('fr-FR')

/** « +5 », « 0 », « -2 » */
export const signe = (n: number) => (n > 0 ? `+${nombre(n)}` : nombre(n))

/** Les plafonds en une proposition : « au plus 50 points par jour et 600 par mois ». */
export function phrasePlafonds(r: Pick<AdminRegle, 'plafond_journalier' | 'plafond_mensuel'>): string | null {
  const j = r.plafond_journalier
  const m = r.plafond_mensuel
  if (j != null && m != null) return `au plus ${nombre(j)} points par jour et ${nombre(m)} par mois`
  if (j != null) return `au plus ${nombre(j)} points par jour`
  if (m != null) return `au plus ${nombre(m)} points par mois`
  return null
}

/** Les compléments d'une règle, dans l'ordre où on les lit. */
export function detailsRegle(r: AdminRegle): string[] {
  const d: string[] = []
  if (r.seuil_declencheur != null && r.seuil_declencheur > 1) {
    d.push(`toutes les ${nombre(r.seuil_declencheur)} fois`)
  }
  const plafonds = phrasePlafonds(r)
  if (plafonds) d.push(plafonds)
  if (r.reputation_delta !== 0) d.push(`${signe(r.reputation_delta)} de réputation`)
  if (r.points === 0 && r.reputation_delta === 0) d.push('ne rapporte rien, sert de compteur')
  return d
}

/**
 * Ce que la règle peut rapporter au plus à un membre très actif.
 * Les plafonds se comptent en POINTS, pas en occurrences : c'est le piège
 * de paramétrage que cet aperçu rend visible.
 */
export function apercuRegle(r: Pick<AdminRegle, 'points' | 'plafond_journalier' | 'plafond_mensuel' | 'seuil_declencheur'>): string {
  if (r.points === 0) return 'Cette règle ne crédite aucun point : elle compte les actions (badges, réputation).'
  if (r.points < 0) return `Chaque occurrence retire ${nombre(-r.points)} point${r.points === -1 ? '' : 's'} au membre.`
  const parFois = r.seuil_declencheur && r.seuil_declencheur > 1
    ? `${nombre(r.points)} points toutes les ${nombre(r.seuil_declencheur)} fois`
    : `${nombre(r.points)} point${r.points === 1 ? '' : 's'} à chaque fois`
  const j = r.plafond_journalier
  const m = r.plafond_mensuel
  if (j == null && m == null) return `${parFois}, sans limite : rien n'arrête un membre très actif.`
  const parties: string[] = []
  if (j != null) {
    const fois = Math.floor(j / r.points)
    parties.push(`${nombre(j)} points par jour (${nombre(fois)} occurrence${fois === 1 ? '' : 's'})`)
  }
  if (m != null) parties.push(`${nombre(m)} par mois`)
  return `${parFois}. Un membre très actif gagnera au plus ${parties.join(' et ')}.`
}

/** Les badges qui comptent cette règle, directement ou par sa catégorie. */
export function badgesDeRegle(r: AdminRegle, badges: AdminBadge[]): AdminBadge[] {
  return badges.filter(b => !b.manuel && (
    (b.type_condition === 'actions_comptees' && b.parametre_action === r.type_action)
    || (b.type_condition === 'points_categorie' && r.categorie_id != null && b.parametre_categorie_id === r.categorie_id)
  ))
}

/** La condition d'un badge en clair : « 10 × Contribution validée par modération ». */
export function phraseCondition(
  b: Pick<AdminBadge, 'manuel' | 'type_condition' | 'parametre_action' | 'parametre_categorie_id' | 'parametre_niveau_code' | 'seuil'>,
  contexte: { regles: AdminRegle[], categories: AdminCategorie[], niveaux: AdminNiveau[] },
): string {
  if (b.manuel) return 'Attribué à la main par l\'équipe'
  const seuil = b.seuil ?? 0
  switch (b.type_condition) {
    case 'actions_comptees': {
      const regle = contexte.regles.find(r => r.type_action === b.parametre_action)
      const quoi = regle?.libelle ?? b.parametre_action ?? 'action à choisir'
      return seuil <= 1 ? `Une première fois : ${quoi}` : `${nombre(seuil)} fois : ${quoi}`
    }
    case 'points_categorie': {
      const cat = contexte.categories.find(c => c.id === b.parametre_categorie_id)
      return `${nombre(seuil)} points gagnés en ${cat?.libelle ?? 'catégorie à choisir'}`
    }
    case 'solde_total':
      return `${nombre(seuil)} points au total`
    case 'niveau_atteint': {
      const n = contexte.niveaux.find(x => x.code === b.parametre_niveau_code)
      return `Atteindre le statut ${n?.libelle ?? 'à choisir'}`
    }
    default:
      return 'Condition à choisir'
  }
}

/** Les conditions automatiques et les paramètres que chacune consomme (miroir du CHECK SQL). */
export const CONDITIONS_BADGE = [
  { valeur: 'actions_comptees', libelle: 'Répéter une action', aide: 'Le membre a fait N fois une action du barème.', champs: ['action', 'seuil'] },
  { valeur: 'points_categorie', libelle: 'Points dans une catégorie', aide: 'Le membre a gagné N points dans une catégorie.', champs: ['categorie', 'seuil'] },
  { valeur: 'solde_total', libelle: 'Solde total', aide: 'Le membre a gagné N points en tout.', champs: ['seuil'] },
  { valeur: 'niveau_atteint', libelle: 'Statut atteint', aide: 'Le membre a atteint un statut (Premium, Gold…).', champs: ['niveau'] },
] as const

/** Couleurs proposées pour un badge, rendues par `engagement/BadgeSucces`. */
export const COULEURS_BADGE = [
  { valeur: 'green', libelle: 'Vert' },
  { valeur: 'chocolat', libelle: 'Chocolat' },
  { valeur: 'amber', libelle: 'Or' },
  { valeur: 'sky', libelle: 'Indigo' },
  { valeur: 'rose', libelle: 'Rouge' },
  { valeur: 'slate', libelle: 'Gris' },
] as const

/** Code technique tiré d'un libellé : « Mentor confirmé » → `mentor_confirme`. */
export function codeDepuisLibelle(libelle: string): string {
  return libelle
    .normalize('NFD').replace(/[̀-ͯ]/g, '')
    .toLowerCase().replace(/[^a-z0-9]+/g, '_').replace(/^_+|_+$/g, '')
    .slice(0, 50)
}
