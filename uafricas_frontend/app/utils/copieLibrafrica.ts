/**
 * La copie protégée de Librafrica (migration 107, `services/librafrica_acces.rs`).
 *
 * La clé privée est créée ici, non extractible, et gardée par ce navigateur : ni
 * la page ni le serveur ne peuvent la lire. Le fichier gardé est chiffré pour
 * elle seule. Envoyé à quelqu'un, il ne contient que du texte chiffré.
 */
const MAGIE = 'LBRCOP1\n'
const CONTEXTE = new TextEncoder().encode('librafrica-copie-1')
const COURBE = { name: 'ECDH', namedCurve: 'P-256' } as const
/** L'horloge d'un appareil recule un peu ; pas de plusieurs jours. */
const JOUR = 864e5

export interface EnteteCopie {
  copie: string, cle: string, iv: string, livre: string
  titre: string, auteurs: string | null, annee: number | null, forme: string, mime: string | null
}
export interface CopieGardee extends EnteteCopie {
  membre: string
  octets: ArrayBuffer
  /** Au-delà, l'appareil se reconnecte. */
  jusqu_au: string
  verifie_le: number
}
export type VerdictCopie = { etat: 'ouverte', jusqu_au: string } | { etat: 'fermee' | 'suspendue' }
export type RefusCopie = 'illisible' | 'ailleurs' | 'fermee' | 'suspendue' | 'reconnecter' | 'connexion' | 'navigateur'
export class ErreurCopie extends Error {
  constructor(public motif: RefusCopie) { super(motif) }
}

// ── Le coffre du navigateur ─────────────────────────────────────────────────
let base: Promise<IDBDatabase> | null = null
function ouvrirBase() {
  base ??= new Promise<IDBDatabase>((ok, non) => {
    const r = indexedDB.open('librafrica', 1)
    r.onupgradeneeded = () => { r.result.createObjectStore('cles'); r.result.createObjectStore('copies', { keyPath: 'copie' }) }
    r.onsuccess = () => ok(r.result)
    r.onerror = () => non(r.error)
  }).catch(() => { base = null; throw new ErreurCopie('navigateur') })
  return base
}
async function agir<T>(magasin: 'cles' | 'copies', mode: IDBTransactionMode, action: (s: IDBObjectStore) => IDBRequest<T>): Promise<T> {
  const tx = (await ouvrirBase()).transaction(magasin, mode)
  return new Promise((ok, non) => {
    const r = action(tx.objectStore(magasin))
    tx.oncomplete = () => ok(r.result)
    tx.onerror = tx.onabort = () => non(new ErreurCopie('navigateur'))
  })
}

const hex = (o: ArrayBuffer) => [...new Uint8Array(o)].map(b => b.toString(16).padStart(2, '0')).join('')
const octetsDe = (h: string) => Uint8Array.from(h.match(/../g) ?? [], x => parseInt(x, 16))
const paireNeuve = () => crypto.subtle.generateKey(COURBE, false, ['deriveBits']) as Promise<CryptoKeyPair>

/** Une paire par personne et par navigateur : c'est elle, « cet appareil ». */
async function paire(membre: string): Promise<CryptoKeyPair> {
  const la = await agir<CryptoKeyPair | undefined>('cles', 'readonly', s => s.get(membre))
  if (la) return la
  const neuve = await paireNeuve()
  await agir('cles', 'readwrite', s => s.put(neuve, membre))
  return neuve
}

export function lireEntete(octets: ArrayBuffer): { entete: EnteteCopie, brut: Uint8Array<ArrayBuffer>, corps: Uint8Array<ArrayBuffer> } {
  try {
    if (octets.byteLength < 12 || new TextDecoder().decode(octets.slice(0, 8)) !== MAGIE) throw new Error()
    const n = new DataView(octets).getUint32(8)
    const brut = new Uint8Array(octets.slice(12, 12 + n))
    return { entete: JSON.parse(new TextDecoder().decode(brut)), brut, corps: new Uint8Array(octets, 12 + n) }
  }
  catch { throw new ErreurCopie('illisible') }
}

async function dechiffrer(octets: ArrayBuffer, cles: CryptoKeyPair): Promise<ArrayBuffer> {
  const { entete, brut, corps } = lireEntete(octets)
  try {
    const autre = await crypto.subtle.importKey('raw', octetsDe(entete.cle), COURBE, false, [])
    const secret = await crypto.subtle.deriveBits({ name: 'ECDH', public: autre }, cles.privateKey, 256)
    const cle = await crypto.subtle.deriveKey(
      { name: 'HKDF', hash: 'SHA-256', salt: octetsDe(entete.copie.replace(/-/g, '')), info: CONTEXTE },
      await crypto.subtle.importKey('raw', secret, 'HKDF', false, ['deriveKey']),
      { name: 'AES-GCM', length: 256 }, false, ['decrypt'],
    )
    return await crypto.subtle.decrypt({ name: 'AES-GCM', iv: octetsDe(entete.iv), additionalData: brut }, cle, corps)
  }
  catch { throw new ErreurCopie('ailleurs') }
}

// ── Garder, ouvrir, effacer ─────────────────────────────────────────────────
export const copiesGardees = async () => (await agir<CopieGardee[]>('copies', 'readonly', s => s.getAll())).sort((a, b) => a.titre.localeCompare(b.titre))
export const copieGardee = async (livre: string, membre: string) => (await copiesGardees()).find(c => c.livre === livre && c.membre === membre) ?? null
export const effacerCopie = (copie: string) => agir('copies', 'readwrite', s => s.delete(copie))

/** `livrer` demande la copie au serveur, pour la clé publique de cet appareil. */
export async function garderCopie(livre: string, membre: string, livrer: (cle: string) => Promise<ArrayBuffer>): Promise<CopieGardee> {
  if (!globalThis.crypto?.subtle || !globalThis.indexedDB) throw new ErreurCopie('navigateur')
  const cles = await paire(membre)
  const octets = await livrer(hex(await crypto.subtle.exportKey('raw', cles.publicKey)))
  const { entete } = lireEntete(octets)
  const avant = await copieGardee(livre, membre)
  const gardee: CopieGardee = { ...entete, membre, octets, jusqu_au: new Date(Date.now() + 30 * JOUR).toISOString(), verifie_le: Date.now() }
  await agir('copies', 'readwrite', s => s.put(gardee))
  if (avant) await effacerCopie(avant.copie)
  // Le navigateur efface sinon ce qu'il juge peu utile, quand la place manque.
  await navigator.storage?.persist?.().catch(() => false)
  return gardee
}

/**
 * Ouvre une copie, gardée ici ou reçue. En ligne, le serveur dit si l'auteur
 * l'a refermée ; hors connexion, la dernière réponse vaut jusqu'à `jusqu_au`.
 */
export async function ouvrirCopie(octets: ArrayBuffer, membre: string | null, verifier: (copie: string) => Promise<VerdictCopie>): Promise<{ copie: CopieGardee, clair: ArrayBuffer }> {
  const { entete } = lireEntete(octets)
  const locale = await agir<CopieGardee | undefined>('copies', 'readonly', s => s.get(entete.copie))
  if (!locale || (membre && locale.membre !== membre)) throw new ErreurCopie('ailleurs')
  let verdict: VerdictCopie | null = null
  if (navigator.onLine) {
    try { verdict = await verifier(locale.copie) }
    catch (e) {
      const statut = (e as { status?: number }).status
      if (statut === 401) throw new ErreurCopie('connexion')
      if (statut === 403) throw new ErreurCopie('ailleurs')
      // Pas de réponse : comme hors connexion.
    }
  }
  if (verdict?.etat === 'fermee') { await effacerCopie(locale.copie); throw new ErreurCopie('fermee') }
  if (verdict) {
    locale.jusqu_au = verdict.etat === 'ouverte' ? verdict.jusqu_au : new Date(0).toISOString()
    locale.verifie_le = Date.now()
    await agir('copies', 'readwrite', s => s.put(locale))
    if (verdict.etat === 'suspendue') throw new ErreurCopie('suspendue')
  }
  else if (Date.now() > Date.parse(locale.jusqu_au) || Date.now() < locale.verifie_le - JOUR) throw new ErreurCopie('reconnecter')
  return { copie: locale, clair: await dechiffrer(octets, await paire(locale.membre)) }
}

/** L'essai de la page : la même copie, avec la clé d'un autre appareil. */
export const ouvrirAilleurs = async (octets: ArrayBuffer) => dechiffrer(octets, await paireNeuve())

// ── Sans connexion ──────────────────────────────────────────────────────────
const PORTEE = '/bibliotheque/numerique'
/** La page de mes copies s'ouvre sans réseau : un relais borné à Librafrica garde ses fichiers. */
export async function preparerHorsConnexion(fichiers: string[]) {
  if (!('serviceWorker' in navigator)) return
  try {
    const relais = await navigator.serviceWorker.register('/librafrica-sw.js', { scope: PORTEE })
    const actif = relais.active ?? relais.waiting ?? relais.installing
    const vus = performance.getEntriesByType('resource').map(r => r.name)
    actif?.postMessage({ quoi: 'garder', langue: document.documentElement.lang, adresses: [...fichiers, ...vus].map(x => new URL(x, location.origin)).filter(u => u.origin === location.origin && /^\/(_nuxt|_fonts|librafrica)\//.test(u.pathname)).map(u => u.pathname) })
  }
  catch { /* la copie s'ouvre quand même, page déjà chargée */ }
}
