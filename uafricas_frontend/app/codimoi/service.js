// Codimoi ne parle au serveur que par ce fichier (`/api/codimoi`, migration 103).
import { reactive } from 'vue'
import { CODE_PAYS, MEMBRES, PAYS_DU_CODE, REGLAGES } from './outils.js'

const PREFIXES = /^(Validation|Upload|Non trouve|Non autorise|Acces interdit|Conflit|Limite atteinte|Erreur base de donnees): /
const reglages = { jeton: () => '', rafraichir: async () => '', moi: () => '' }
export const configurer = (r) => Object.assign(reglages, r)

const demander = async (adresse, methode, corps, jetonNeuf) => {
  const jeton = jetonNeuf || reglages.jeton()
  const formulaire = corps instanceof FormData
  const reponse = await fetch(REGLAGES.api + adresse, {
    method: methode,
    headers: { ...(jeton ? { Authorization: 'Bearer ' + jeton } : {}), ...(formulaire || methode === 'GET' ? {} : { 'Content-Type': 'application/json' }) },
    // Nginx refuse un envoi sans corps.
    body: methode === 'GET' ? undefined : formulaire ? corps : JSON.stringify(corps ?? {}),
  }).catch(() => { throw new Error('Pas de connexion. Réessayez dans un instant.') })
  if (reponse.status === 401 && jeton && !jetonNeuf) {
    const neuf = await reglages.rafraichir()
    if (neuf) return demander(adresse, methode, corps, neuf)
  }
  const r = await reponse.json().catch(() => null)
  if (!reponse.ok || !r?.success) {
    const texte = typeof r?.error === 'string' ? r.error.replace(PREFIXES, '') : ''
    throw Object.assign(new Error(reponse.status < 500 && texte ? texte : 'Codimoi ne répond pas. Réessayez dans un instant.'), { statut: reponse.status })
  }
  return r.data ?? {}
}
const appeler = (chemin, methode = 'GET', corps) => demander('/api/codimoi' + chemin, methode, corps)
const requete = (o) => new URLSearchParams(Object.entries(o).filter(([, v]) => v !== '' && v != null)).toString()

// ── De la réponse du serveur à l'écran ──────────────────────────────────────
const absolue = (u) => (u && /^\/(uploads|api)\//.test(u) ? REGLAGES.api + u : u || '')
const noterMembres = (l) => {
  for (const [id, m] of Object.entries(l || {})) {
    const x = { nom: m.nom || 'Un membre', photo: absolue(m.photo), ville: m.ville || '' }
    if (id === reglages.moi()) Object.assign(MEMBRES.moi, { photo: x.photo, ville: x.ville, prenom: x.nom.split(' ')[0] })
    else MEMBRES[id] = x
  }
}
const qui = (id) => (id === reglages.moi() ? 'moi' : id)

const ranger = (mots) => {
  const l = (mots || []).map((m) => ({ ...m, qui: qui(m.qui), moi: m.aime, masque: false, reponses: [] }))
  const tetes = l.filter((m) => !m.parent)
  for (const m of l) if (m.parent) tetes.find((t) => t.id === m.parent)?.reponses.push(m)
  return tetes
}

// Le même souvenir peut être à la une, dans le fil et dans « Les plus aimés » :
// un seul objet, pour qu'une réaction se voie partout.
const connus = new Map()
export const oublier = () => connus.clear()
export const adapter = (x) => {
  const photos = (x.photos || []).map((f) => ({ ...f, url: absolue(f.url) }))
  const d = x.donnees || {}
  const p = {
    ...x,
    qui: x.fonds ? 'equipe' : qui(x.qui),
    photos,
    voix: absolue(x.voix),
    mots: ranger(x.mots),
    points: (x.points || []).map((i) => ({ ...i, qui: qui(i.qui) })),
    regards: (x.regards || []).map((i) => ({ ...i, qui: qui(i.qui) })),
    lienConte: d.lien || '',
    vote: x.vote ?? null,
  }
  if (x.type === 'temps' && photos.length > 1) {
    p.avant = [photos[0], photos[0].legende || 'Avant']
    p.apres = [photos[1], photos[1].legende || 'Aujourd’hui']
  }
  if (d.le) {
    const j = new Date(d.le + 'T12:00:00')
    p.jour = [j.toLocaleDateString('fr-FR', { weekday: 'short' }), String(j.getDate()), j.toLocaleDateString('fr-FR', { month: 'short' })]
  }
  const deja = connus.get(x.id)
  if (!deja) {
    const neuf = reactive({ apport: '', original: false, ...p })
    connus.set(x.id, neuf)
    return neuf
  }
  // Une carte de liste ne porte que la première parole : on garde celles déjà lues.
  if (deja.complet && !p.complet) { delete p.mots; delete p.complet }
  return Object.assign(deja, p)
}
const plusieurs = (r, cle = 'souvenirs') => { noterMembres(r.membres); return (r[cle] || []).filter(Boolean).map(adapter) }
const un = (r) => { noterMembres(r.membres); return adapter(r.souvenir) }

// ── Lire ────────────────────────────────────────────────────────────────────
export async function lireAccueil() {
  const r = await appeler('/accueil')
  noterMembres(r.membres)
  const [une] = plusieurs({ souvenirs: [r.une] })
  const [rendezvous] = plusieurs({ souvenirs: [r.rendezvous] })
  // Une veillée réunit ce qu'un membre a allumé dans les 24 heures.
  const veillees = []
  for (const p of plusieurs(r, 'veillees')) {
    const v = veillees.find((x) => x.id === p.qui)
    if (v) v.souvenirs.unshift(p)
    else veillees.push({ id: p.qui, qui: p.qui, souvenirs: [p] })
  }
  return { une: une || null, rendezvous: rendezvous || null, veillees, populaires: plusieurs(r, 'populaires'), proverbes: plusieurs(r, 'proverbes') }
}
export async function lireSouvenirs({ pays, suitPays, suitRubriques, ...f }) {
  const codes = (l) => (l || []).map((n) => CODE_PAYS[n]).filter(Boolean).join(',')
  const r = await appeler('/souvenirs?' + requete({ ...f, pays: CODE_PAYS[pays], suit_pays: codes(suitPays), suit_rubriques: (suitRubriques || []).join(',') }))
  return { souvenirs: plusieurs(r), total: r.total, avant: r.avant, suite: r.suite ?? null }
}
export const lireSouvenir = async (id) => un(await appeler('/souvenirs/' + id))
export async function lireStats(f = {}) {
  const r = await appeler('/stats?' + requete(f))
  return { ...r, pays: Object.fromEntries(Object.entries(r.pays || {}).filter(([c]) => PAYS_DU_CODE[c]).map(([c, n]) => [PAYS_DU_CODE[c], n])) }
}
export async function lireMoi() {
  const r = await appeler('/moi')
  noterMembres(r.membres)
  const p = r.preferences
  return { ...r, preferences: p && { ...p, pays: p.pays.map((c) => PAYS_DU_CODE[c]).filter(Boolean), gouts: { r: p.gouts?.r || {}, p: Object.fromEntries(Object.entries(p.gouts?.p || {}).filter(([c]) => PAYS_DU_CODE[c]).map(([c, n]) => [PAYS_DU_CODE[c], n])) } } }
}
export const garderPreferences = (p) => appeler('/preferences', 'PUT', {
  ...p,
  pays: p.pays.map((n) => CODE_PAYS[n]).filter(Boolean),
  gouts: { r: p.gouts.r, p: Object.fromEntries(Object.entries(p.gouts.p).filter(([n]) => CODE_PAYS[n]).map(([n, v]) => [CODE_PAYS[n], v])) },
})

// ── Publier ─────────────────────────────────────────────────────────────────
/** La photo part réduite et sans ses données cachées ; le serveur la réencode aussi. */
async function alleger(fichier) {
  try {
    const image = await createImageBitmap(fichier, { imageOrientation: 'from-image' })
    const k = Math.min(1, 2400 / Math.max(image.width, image.height))
    const toile = document.createElement('canvas')
    toile.width = Math.round(image.width * k)
    toile.height = Math.round(image.height * k)
    toile.getContext('2d').drawImage(image, 0, 0, toile.width, toile.height)
    image.close()
    return await new Promise((ok) => toile.toBlob((b) => ok(b || fichier), 'image/jpeg', 0.88))
  }
  catch { return fichier }
}
export async function publier(b) {
  // Un jeton périmé ferait couper l'envoi en route : on le renouvelle avant.
  await appeler('/moi')
  const f = new FormData()
  const champs = {
    cle: b.cle, texte: b.texte.trim(), acces: b.acces, rubrique: b.rubrique, sujet: b.sujet, lieu: b.lieu.trim(), rive: CODE_PAYS[b.rive], epoque: b.epoque, langue: b.langue,
    motif: b.motif, mystere: b.mystere, provenance: b.provenance, detenteur: b.detenteur.trim(), rendre: b.rendre, veillee: b.veillee, lien: b.lien.trim(), lien_mien: b.lienMien, droit: b.droit,
  }
  for (const [k, v] of Object.entries(champs)) if (v) f.append(k, String(v))
  for (const [i, x] of b.photos.entries()) f.append('photo', await alleger(x.fichier), `photo${i}.jpg`)
  if (b.voix) f.append('voix', b.voix.fichier, 'voix')
  return un(await appeler('/souvenirs', 'POST', f))
}
export const modifier = async (id, corps) => un(await appeler('/souvenirs/' + id, 'PATCH', corps))
export const supprimer = async (id) => { await appeler('/souvenirs/' + id, 'DELETE'); connus.delete(id) }

// ── Réagir, dire, garder ────────────────────────────────────────────────────
export const reagir = (id, cle, poser, canal) => appeler(`/souvenirs/${id}/reactions/${cle}`, poser ? 'PUT' : 'DELETE', canal ? { canal } : {})
export const marquer = (id, quoi, poser) => appeler(`/souvenirs/${id}/${quoi}`, poser ? 'PUT' : 'DELETE')
const paroles = (r) => { noterMembres(r.membres); return { mots: ranger(r.mots), nbMots: r.nbMots, nouvelle: r.nouvelle } }
export const lireParoles = async (id) => paroles(await appeler(`/souvenirs/${id}/paroles`))
export const dire = async (id, texte, { parent, apport } = {}) => paroles(await appeler(`/souvenirs/${id}/paroles`, 'POST', { texte, parent, apport: apport || undefined }))
export const aimerParole = (id, poser) => appeler(`/paroles/${id}/aime`, poser ? 'PUT' : 'DELETE')
export const retirer = (quoi, id) => appeler(`/${quoi}/${id}`, 'DELETE')
export const ajouterRegard = (id, texte) => appeler(`/souvenirs/${id}/regards`, 'POST', { texte })
export const ajouterRepere = (id, repere) => appeler(`/souvenirs/${id}/reperes`, 'POST', repere)
export const corriger = (id, corps) => appeler(`/souvenirs/${id}/corrections`, 'POST', corps)
export const voter = (id, choix) => appeler(`/souvenirs/${id}/vote`, 'POST', { choix })
export const envoyer = (id, vers, membres, mot) => appeler(`/souvenirs/${id}/envoyer`, 'POST', { vers, membres, mot })
export const signaler = (cible, id, motif) => appeler('/signalements', 'POST', { cible, id, motif })
/** Mes amis, tels que les tient la messagerie du site. */
export async function lireAmis(recherche = '') {
  const r = await demander('/api/amities?' + requete({ par_page: 100, recherche }), 'GET')
  return r.map(({ utilisateur: u }) => ({ id: u.id, nom: `${u.prenom} ${u.nom}`.trim(), photo: absolue(u.photoUrl), ville: u.pays || '' }))
}
/** Le partage sur le fil d'AfricanS : une publication ordinaire, à mon nom. */
export const surLeFil = (texte) => {
  const f = new FormData()
  f.append('texte', texte)
  f.append('audience', 'public')
  return demander('/api/fil/publications', 'POST', f)
}

// ── Temps et lieux, jeu ─────────────────────────────────────────────────────
export async function lireRoyaumes() {
  const r = await appeler('/royaumes')
  noterMembres(r.membres)
  return { avis: r.avis || {}, mots: (r.mots || []).map((m) => ({ ...m, qui: qui(m.qui) })) }
}
export const noterRoyaume = (id, avis) => appeler(`/royaumes/${id}/avis`, 'PUT', { avis })
export const direRoyaume = async (id, texte) => ({ ...(await appeler(`/royaumes/${id}/mots`, 'POST', { texte })), qui: 'moi' })
export const lireDefi = () => appeler('/defi')
export const jouerDefi = (manches) => appeler('/defi', 'POST', { manches })
