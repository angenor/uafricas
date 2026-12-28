// Ce que partagent les écrans de Codimoi : langue, pays, membres, petits calculs.
// Module chargé dans le navigateur seulement (la page est sous <ClientOnly>) :
// l'état ci-dessous n'est donc jamais commun à deux visiteurs.
import { reactive } from 'vue'
import { REGIONS } from './donnees/regions.js'
import { REACTIONS, RUBRIQUES } from './donnees/rubriques.js'
import { TEXTES } from './donnees/textes.js'
import { APPLIS } from './donnees/interface.js'

/** `langue` suit celle du site ; `traduire` et `api` sont posés par Codimoi.vue. */
export const REGLAGES = reactive({ langue: 'fr', traduire: true, api: '' })

/** Les membres cités par les souvenirs reçus : { id: { nom, photo, ville } }. */
export const MEMBRES = reactive({
  moi: { nom: 'Vous', photo: '', ville: '' },
  equipe: { nom: 'AfricanS', logo: true, ville: '' },
})
export const membre = (id) => MEMBRES[id] || { nom: 'Un membre', photo: '', ville: '' }
export const initiales = (nom) => (nom || '').split(/\s+/).filter(Boolean).slice(0, 2).map((m) => m[0].toUpperCase()).join('') || '?'

/** Le texte français sert de clé ; sans traduction, on affiche le français. */
export const tr = (texte, valeurs) => {
  const t = TEXTES[texte]?.[REGLAGES.langue] || texte
  return valeurs ? t.replace(/\{(\w+)\}/g, (_, k) => valeurs[k] ?? '') : t
}

export const accorder = (n, mot, pl = mot + 's') => `${n} ${n > 1 ? pl : mot}`
export const simplifier = (t) => (t || '').toLowerCase().normalize('NFD').replace(/[\u0300-\u036f]/g, '')
export const reaction = (id) => REACTIONS.find((r) => r.id === id)
export const rubriqueDe = (id) => RUBRIQUES.find((r) => r.id === id)

/** Les réactions visibles : « J'aime pas » reste privé. */
export const publiques = (r) => REACTIONS.filter((x) => x.id !== 'pasaime' && r?.[x.id] > 0).map((x) => ({ ...x, n: r[x.id] })).sort((a, b) => b.n - a.n)
export const totalReactions = (p) => publiques(p.r).reduce((s, x) => s + x.n, 0)

/** Une image du serveur ({ url }), un objet local ou un nom de `public/codimoi`. */
export const imageDe = (n) => {
  const u = typeof n === 'string' ? n : n?.url || ''
  if (u.startsWith('/uploads/') || u.startsWith('/api/')) return REGLAGES.api + u
  return /^(blob:|https?:|\/)/.test(u) ? u : `/codimoi/${u}.webp`
}

// ── Pays ────────────────────────────────────────────────────────────────────
export const CODE_PAYS = Object.fromEntries(REGIONS.flatMap((r) => r.pays.map((p) => [p.nom, p.code])))
export const PAYS_DU_CODE = Object.fromEntries(Object.entries(CODE_PAYS).map(([n, c]) => [c, n]))
export const drapeau = (nom) => (CODE_PAYS[nom] ? `/codimoi/drapeaux/${CODE_PAYS[nom].toLowerCase()}.webp` : '')
export const paysDuNavigateur = () => PAYS_DU_CODE[((navigator.language || '').split('-')[1] || '').toUpperCase()] || ''
export const nomPays = (nom) => {
  if (REGLAGES.langue === 'fr' || !CODE_PAYS[nom]) return nom
  try { return new Intl.DisplayNames([REGLAGES.langue], { type: 'region', fallback: 'none' }).of(CODE_PAYS[nom]) || nom }
  catch { return nom }
}
/** Les pays d'un souvenir, l'autre rive comprise. */
export const paysDe = (p) => [...new Set([...(p.pays || []), p.rive].map((c) => PAYS_DU_CODE[c]).filter(Boolean))]
export const lieuDit = (lieu) => (lieu || '').split(', ').map((m) => nomPays(m)).join(', ')

// ── Langue d'un souvenir ────────────────────────────────────────────────────
export const traduitIci = (p) => !!(REGLAGES.traduire && REGLAGES.langue !== 'fr' && !p.original && p.trad?.[REGLAGES.langue])
export const contenu = (p, champ) => (traduitIci(p) && p.trad[REGLAGES.langue][champ]) || p[champ]

// ── Temps ───────────────────────────────────────────────────────────────────
export const quand = (date) => {
  const min = Math.floor((Date.now() - new Date(date)) / 60000)
  if (min < 1) return 'à l’instant'
  if (min < 60) return `il y a ${min} min`
  if (min < 1440) return `il y a ${Math.floor(min / 60)} h`
  if (min < 2880) return 'hier'
  if (min < 10080) return `il y a ${Math.floor(min / 1440)} jours`
  return 'le ' + new Date(date).toLocaleDateString('fr-FR', { day: 'numeric', month: 'short', year: 'numeric' })
}

// ── Liens reçus des réseaux ─────────────────────────────────────────────────
// Le serveur refait ce contrôle (services/codimoi.rs) ; ici, on l'explique tout de suite.
const RESEAUX = [
  { id: 'whatsapp', nom: 'WhatsApp', hotes: ['whatsapp.com', 'wa.me'] },
  { id: 'tiktok', nom: 'TikTok', hotes: ['tiktok.com'] },
  { id: 'instagram', nom: 'Instagram', hotes: ['instagram.com', 'instagr.am'] },
]
export const lienSur = (texte) => {
  let u
  try { u = new URL(String(texte).trim()) }
  catch { return { erreur: 'Ce n’est pas un lien.' } }
  if (u.protocol !== 'https:') return { erreur: 'Seuls les liens sécurisés (https) sont acceptés.' }
  if (u.username || u.password) return { erreur: 'Ce lien cache des identifiants : refusé.' }
  const hote = u.hostname.toLowerCase()
  const reseau = RESEAUX.find((x) => x.hotes.some((h) => hote === h || hote.endsWith('.' + h)))
  if (!reseau) return { erreur: 'Seuls les liens WhatsApp, TikTok et Instagram sont acceptés.' }
  return { reseau, retires: [...u.searchParams.keys()].filter((k) => reseau.id !== 'whatsapp' || k !== 'text').length }
}

// ── Le pont : l'application sœur qui prolonge un souvenir ───────────────────
export const pontDe = (p) => {
  const vers = (id, texte) => ({ ...APPLIS.find((a) => a.id === id), texte })
  if (p.rubrique === 'langues' || (p.peuple && ['proverbes', 'contes', 'citations'].includes(p.rubrique))) {
    return vers('afrolang', p.peuple ? `Apprendre cette langue sur AfroLang (${p.peuple})` : 'Faire vivre cette langue sur AfroLang')
  }
  if (p.type === 'son' || ['arts', 'mode'].includes(p.rubrique)) return vers('africamood', 'Plus de musique et de vidéos sur Africamood')
  if (['fetes', 'sports'].includes(p.rubrique) || p.type === 'rendezvous') return vers('africalive', 'Les prochains évènements sur Africalive')
  if (['diasporas', 'aujourdhui', 'commerce', 'savoirfaire', 'sciences', 'ecole', 'femmes'].includes(p.rubrique)) {
    return vers('afripulse', p.rubrique === 'diasporas' ? 'Revenir, travailler, investir : les opportunités sur Afripulse' : 'Les opportunités en Afrique sur Afripulse')
  }
  return null
}

// ── Le balafon : sons fabriqués par le navigateur, aucun fichier ────────────
let sortieSon = null
export const jouerNote = (n) => {
  try {
    sortieSon = sortieSon || new AudioContext()
    sortieSon.resume()
    const t = sortieSon.currentTime
    const f = 196 * 2 ** ([0, 2, 5, 7, 9, 12, 14, 17, 19][n] / 12)
    for (const [k, v, d] of [[1, 0.34, 0.7], [3.93, 0.1, 0.16], [1.006, 0.12, 0.5]]) {
      const o = sortieSon.createOscillator()
      const g = sortieSon.createGain()
      o.frequency.value = f * k
      o.type = k > 1.5 ? 'triangle' : 'sine'
      g.gain.setValueAtTime(0, t)
      g.gain.linearRampToValueAtTime(v, t + 0.004)
      g.gain.exponentialRampToValueAtTime(0.0001, t + d)
      o.connect(g).connect(sortieSon.destination)
      o.start(t)
      o.stop(t + d + 0.05)
    }
  }
  catch { /* pas de son sur cet appareil */ }
}

/** Les fonctions lues par tous les gabarits. */
export const commun = {
  methods: { tr, contenu, lieuDit, nomPays, accorder, rubriqueDe, reaction, publiques, imageDe, drapeau, membre, quand },
}
