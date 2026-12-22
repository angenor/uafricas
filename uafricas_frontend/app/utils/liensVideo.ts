/**
 * Liens vidéo reconnus par le fil (étape 3). Les MÊMES règles que
 * `services/publication.rs::reconnaitre_lien` côté serveur : le navigateur s'en
 * sert pour l'aperçu, le serveur pour décider. Rien n'est chargé chez le réseau
 * avant « Lecture » (note, partie 5) : aucune vignette tirée de chez lui.
 */

export type ReseauVideo = 'youtube' | 'vimeo' | 'dailymotion' | 'tiktok' | 'instagram' | 'facebook' | 'x'

export interface LienVideo {
  reseau: ReseauVideo
  url: string
  /** Identifiant chez le réseau ; absent pour un lien court (vm.tiktok, fb.watch). */
  id: string | null
  vertical: boolean
}

export const NOMS_RESEAUX: Record<ReseauVideo, string> = {
  youtube: 'YouTube',
  vimeo: 'Vimeo',
  dailymotion: 'Dailymotion',
  tiktok: 'TikTok',
  instagram: 'Instagram',
  facebook: 'Facebook',
  x: 'X',
}

const LIEN_MAX = 500

/** Reconnaît un lien vidéo (https seulement). `null` si ce n'en est pas un. */
export function reconnaitreLien(brut: string): LienVideo | null {
  const url = brut.trim()
  if (!url.startsWith('https://') || url.length > LIEN_MAX || /\s/.test(url)) return null
  let u: URL
  try { u = new URL(url) }
  catch { return null }
  const hote = u.hostname.toLowerCase().replace(/^(www|m)\./, '')
  const morceaux = u.pathname.split('/').filter(Boolean)
  const lien = (reseau: ReseauVideo, id: string | null, vertical = false): LienVideo => ({ reseau, url, id, vertical })

  if (hote === 'youtube.com' || hote === 'youtube-nocookie.com') {
    const id = morceaux[0] === 'watch' ? u.searchParams.get('v') : ['shorts', 'live', 'embed'].includes(morceaux[0] ?? '') ? morceaux[1] : null
    return id && /^[\w-]{11}$/.test(id) ? lien('youtube', id, morceaux[0] === 'shorts') : null
  }
  if (hote === 'youtu.be') {
    const id = morceaux[0]
    return id && /^[\w-]{11}$/.test(id) ? lien('youtube', id) : null
  }
  if (hote === 'vimeo.com' || hote === 'player.vimeo.com') {
    const id = morceaux.find((m) => /^\d+$/.test(m))
    return id ? lien('vimeo', id) : null
  }
  if (hote === 'dailymotion.com') {
    const id = morceaux[0] === 'video' ? morceaux[1]?.split('_')[0] : null
    return id && /^x[a-z0-9]+$/i.test(id) ? lien('dailymotion', id) : null
  }
  if (hote === 'dai.ly') {
    const id = morceaux[0]
    return id && /^x[a-z0-9]+$/i.test(id) ? lien('dailymotion', id) : null
  }
  if (hote === 'tiktok.com') {
    const id = morceaux[0]?.startsWith('@') && morceaux[1] === 'video' ? morceaux[2] : null
    return id && /^\d+$/.test(id) ? lien('tiktok', id, true) : null
  }
  if (hote === 'vm.tiktok.com' || hote === 'vt.tiktok.com') return morceaux[0] ? lien('tiktok', null, true) : null
  if (hote === 'instagram.com') {
    const sorte = morceaux[0] ?? ''
    const id = ['p', 'reel', 'reels', 'tv'].includes(sorte) ? morceaux[1] : null
    return id && /^[\w-]+$/.test(id) ? lien('instagram', id, sorte.startsWith('reel')) : null
  }
  if (hote === 'facebook.com') {
    if (morceaux[0] === 'watch') {
      const id = u.searchParams.get('v')
      return id && /^\d+$/.test(id) ? lien('facebook', id) : null
    }
    if (morceaux[0] === 'reel' && /^\d+$/.test(morceaux[1] ?? '')) return lien('facebook', morceaux[1]!, true)
    const i = morceaux.indexOf('videos')
    const id = i >= 0 ? morceaux.slice(i + 1).find((m) => /^\d+$/.test(m)) : undefined
    return id ? lien('facebook', id) : null
  }
  if (hote === 'fb.watch') return morceaux[0] ? lien('facebook', null) : null
  if (hote === 'x.com' || hote === 'twitter.com') {
    const id = morceaux[1] === 'status' ? morceaux[2] : null
    return id && /^\d+$/.test(id) ? lien('x', id) : null
  }
  return null
}

/** Premier lien vidéo reconnu dans un texte (pour l'aperçu pendant la frappe). */
export function lienDansTexte(texte: string): LienVideo | null {
  for (const m of texte.matchAll(/https:\/\/[^\s<>"]+/gi)) {
    const l = reconnaitreLien(m[0].replace(/[).,;!?»]+$/, ''))
    if (l) return l
  }
  return null
}

/**
 * Adresse du lecteur intégré, chargé seulement après « Lecture ». `null` : la
 * vidéo se regarde chez le réseau (X, liens courts).
 */
export function adresseLecteur(l: LienVideo): string | null {
  if (!l.id) return null
  switch (l.reseau) {
    case 'youtube': return `https://www.youtube-nocookie.com/embed/${l.id}?autoplay=1&rel=0`
    case 'vimeo': return `https://player.vimeo.com/video/${l.id}?autoplay=1&dnt=1`
    case 'dailymotion': return `https://www.dailymotion.com/embed/video/${l.id}?autoplay=1`
    case 'tiktok': return `https://www.tiktok.com/embed/v2/${l.id}`
    case 'instagram': return `https://www.instagram.com/p/${l.id}/embed`
    case 'facebook': return `https://www.facebook.com/plugins/video.php?show_text=false&href=${encodeURIComponent(l.url)}`
    default: return null
  }
}
