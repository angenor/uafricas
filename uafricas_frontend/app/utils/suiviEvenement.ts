/**
 * « Comment le suivre à distance ? » (fil v2, étape 5 ; note, partie 10).
 * Les trois réponses sont celles du serveur (`services/evenement_rappels.rs::SUIVIS`).
 */
export const SUIVIS_EVENEMENT = ['africalive', 'page', 'sur_place'] as const
export type SuiviEvenement = typeof SUIVIS_EVENEMENT[number]

/** Réseau ou outil reconnu dans le lien, pour un bouton parlant :
 *  « Suivre sur Facebook », « Rejoindre sur Zoom »… Sinon « Voir la page ». */
export interface ReseauReconnu { nom: string, verbe: 'suivre' | 'rejoindre' }

const RESEAUX: { hotes: string[], nom: string, verbe: ReseauReconnu['verbe'] }[] = [
  { hotes: ['facebook.com', 'fb.me', 'fb.watch'], nom: 'Facebook', verbe: 'suivre' },
  { hotes: ['youtube.com', 'youtu.be'], nom: 'YouTube', verbe: 'suivre' },
  { hotes: ['instagram.com'], nom: 'Instagram', verbe: 'suivre' },
  { hotes: ['tiktok.com'], nom: 'TikTok', verbe: 'suivre' },
  { hotes: ['x.com', 'twitter.com'], nom: 'X', verbe: 'suivre' },
  { hotes: ['linkedin.com'], nom: 'LinkedIn', verbe: 'suivre' },
  { hotes: ['twitch.tv'], nom: 'Twitch', verbe: 'suivre' },
  { hotes: ['zoom.us', 'zoom.com'], nom: 'Zoom', verbe: 'rejoindre' },
  { hotes: ['meet.google.com'], nom: 'Google Meet', verbe: 'rejoindre' },
  { hotes: ['teams.microsoft.com', 'teams.live.com'], nom: 'Teams', verbe: 'rejoindre' },
  { hotes: ['meet.jit.si'], nom: 'Jitsi', verbe: 'rejoindre' },
  { hotes: ['whatsapp.com', 'wa.me'], nom: 'WhatsApp', verbe: 'rejoindre' },
]

export function reseauDuLien(lien: string | null | undefined): ReseauReconnu | null {
  if (!lien) return null
  let hote = ''
  try { hote = new URL(lien).hostname.toLowerCase() }
  catch { return null }
  const r = RESEAUX.find(x => x.hotes.some(h => hote === h || hote.endsWith(`.${h}`)))
  return r ? { nom: r.nom, verbe: r.verbe } : null
}

/** Même règle que le serveur (`lien_https_valide`) : https, un hôte à point, sans espace. */
export function lienHttpsValide(lien: string): boolean {
  const l = lien.trim()
  if (!l.startsWith('https://') || l.length > 500 || /\s/.test(l)) return false
  const hote = l.slice(8).split(/[/?#]/)[0] ?? ''
  return hote.includes('.') && !hote.startsWith('.') && !hote.endsWith('.') && !hote.includes('@')
}
