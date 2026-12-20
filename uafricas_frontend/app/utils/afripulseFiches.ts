// Afripulse : les fiches de la maquette (pays.js, relevé du 16/12/2026) remises à jour depuis la base.
// GET /api/afripulse/fiches sert, par pays, les lieux, plats et personnalités publiés. On les fond dans
// l'objet PAYS de la maquette AVANT le premier rendu : la maquette le lit sans réactivité.
// Règles :
//  - un élément se reconnaît à son nom passé en slug, comme dans la maquette ;
//  - les éléments connus gardent leur ordre (le premier lieu sert de couverture au pays), les nouveaux suivent ;
//  - un élément absent de la base disparaît, sauf si la base n'a plus RIEN pour cette rubrique : la maquette
//    suppose au moins un lieu et un plat par pays, on garde alors le relevé ;
//  - la photo optimisée de la maquette reste tant que la base cite la même source ; sinon, la photo de la base.

import { placer, centrePays } from '~/afripulse/carte-afrique.js'

interface ElementBase {
  nom: string
  texte?: string | null
  photo?: string | null
  credit?: string | null
  source?: string | null
  lien?: string | null
}
interface SiteBase extends ElementBase { ville?: string | null, lat?: number | null, lon?: number | null, sousType?: string | null }
interface PlatBase extends ElementBase { ou?: string | null, ingredients?: string[] | null, etapes?: string[] | null }
interface PersonneBase extends ElementBase { domaine?: string | null, naissance?: number | null, deces?: number | null }
export interface FicheBase { sites: SiteBase[], plats: PlatBase[], gens: PersonneBase[] }

type Element = Record<string, unknown> & { id: string }
type Pays = Record<string, unknown> & { sites: Element[], plats: Element[], gens: Element[] }

// Libellés de la maquette (reference.js, GENRES_SITE ; genres des personnalités relevés dans pays.js).
const GENRE_SITE: Record<string, string> = {
  relief_naturel: 'Relief naturel', site_naturel: 'Site naturel', parc_naturel: 'Parc naturel', plage: 'Plage',
  mer_riviere: 'Mer et rivière', monument: 'Monument', immeuble_edifice: 'Édifice', mosquee: 'Mosquée', eglise: 'Église', pont: 'Pont',
}
const GENRE_PERSONNE: Record<string, string> = {
  artiste_musicien: 'Musique', artiste_autre: 'Arts et lettres', sportif: 'Sport', politique: 'Politique',
  militaire_historique: 'Histoire', scientifique: 'Sciences', entrepreneur: 'Entreprise', autre: 'Société',
}

export const slugAfripulse = (s: string) => s.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '')
// La maquette écrit l'apostrophe typographique et ôte « Photo : » des crédits.
const texte = (s?: string | null) => (s ? s.replace(/'/g, '’').trim() : undefined)
const credit = (s?: string | null) => (s ? s.replace(/^\s*Photo\s*:\s*/i, '').trim() : undefined)
const liste = (l?: string[] | null) => (l?.length ? l.map((x) => texte(x)!).filter(Boolean) : undefined)

// La photo : celle de la maquette si la source n'a pas changé, sinon celle de la base.
function photo(x: ElementBase, avant?: Element) {
  if (!x.photo) return {}
  if (avant?.photo && avant.source && avant.source === x.source) return { photo: avant.photo, credit: avant.credit, source: avant.source }
  return { photo: x.photo, credit: credit(x.credit), source: x.source || undefined }
}

// Sans valeur (null, '' ou absente), le champ de la maquette reste.
const garder = (o: Record<string, unknown>) => Object.fromEntries(Object.entries(o).filter(([, v]) => v !== undefined && v !== null && v !== ''))

function site(c: string, x: SiteBase, avant?: Element): Element {
  const position = x.lat != null && x.lon != null ? { lat: Number(x.lat), lon: Number(x.lon), ...placer(Number(x.lat), Number(x.lon)) } : avant ? {} : centrePays(c)
  const genre = (x.sousType && GENRE_SITE[x.sousType]) || (avant ? undefined : 'Site naturel')
  const neuf = { id: slugAfripulse(x.nom), envies: [], ...avant }
  delete neuf.photo
  return { ...neuf, ...garder({ nom: texte(x.nom), texte: texte(x.texte), ville: texte(x.ville), lien: x.lien, genre }), ...position, ...photo(x, avant) }
}

function plat(x: PlatBase, avant?: Element): Element {
  const neuf = { id: slugAfripulse(x.nom), ...avant }
  delete neuf.photo
  return { ...neuf, ...garder({ nom: texte(x.nom), texte: texte(x.texte), ou: texte(x.ou), ingredients: liste(x.ingredients), etapes: liste(x.etapes) }), ...photo(x, avant) }
}

function personne(x: PersonneBase, avant?: Element): Element {
  const annees = [x.naissance, x.deces].filter((a) => a != null).join(' – ')
  const neuf = { id: slugAfripulse(x.nom), ...avant }
  delete neuf.photo
  delete neuf.vivant
  return {
    ...neuf,
    ...garder({ nom: texte(x.nom), texte: texte(x.texte), lien: x.lien, genre: x.domaine ? GENRE_PERSONNE[x.domaine] : undefined, annees: annees || undefined }),
    ...(x.deces == null ? { vivant: true } : {}), // règle du relevé de la maquette
    ...photo(x, avant),
  }
}

function fondre<T extends ElementBase>(avant: Element[], base: T[], faire: (x: T, a?: Element) => Element): Element[] {
  if (!base.length) return avant
  const parId = new Map(base.map((x) => [slugAfripulse(x.nom), x]))
  const connus = avant.filter((a) => parId.has(a.id)).map((a) => faire(parId.get(a.id)!, a))
  const nouveaux = base.filter((x) => !avant.some((a) => a.id === slugAfripulse(x.nom))).map((x) => faire(x))
  // Deux noms qui donnent le même slug : on n'en garde qu'un, l'adresse de la page ne saurait les distinguer.
  return [...connus, ...nouveaux].filter((e, i, l) => l.findIndex((f) => f.id === e.id) === i)
}

// Fond les fiches de la base dans PAYS (modifié sur place). Un pays absent de la maquette est ignoré.
export function fondreFichesAfripulse(PAYS: Record<string, Pays>, fiches: Record<string, FicheBase>) {
  for (const [c, b] of Object.entries(fiches || {})) {
    const p = PAYS[c]
    if (!p || !b) continue
    p.sites = fondre(p.sites, b.sites || [], (x, a) => site(c, x, a))
    p.plats = fondre(p.plats, b.plats || [], plat)
    p.gens = fondre(p.gens, b.gens || [], personne)
  }
}

// Une seule lecture par visite : la page Afripulse peut être quittée puis rouverte.
let chargement: Promise<void> | null = null

/** Lit les fiches de la base et les fond dans PAYS. En cas d'échec ou de lenteur (4 s), le relevé reste. */
export function chargerFichesAfripulse(api: string, PAYS: Record<string, Pays>): Promise<void> {
  chargement ??= $fetch<{ data?: Record<string, FicheBase> }>(`${api}/afripulse/fiches`, { timeout: 4000, retry: 0 })
    .then((r) => { if (r?.data) fondreFichesAfripulse(PAYS, r.data) })
    .catch((e) => { console.warn('Afripulse : fiches de la base indisponibles, relevé de la maquette gardé.', e) })
  return chargement
}
