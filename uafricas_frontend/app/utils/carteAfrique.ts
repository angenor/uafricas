/**
 * Données partagées pour le rendu d'une carte SVG du continent africain
 * (basée sur `@svg-maps/world`). Utilisé par les vues « carte » d'Afripulse
 * et de Retrouv'Amis.
 */

/** Noms français des pays africains, indexés par code ISO2 (minuscule). */
export const NOMS_PAYS_FR: Record<string, string> = {
  dz: 'Algérie', ao: 'Angola', bj: 'Bénin', bw: 'Botswana', bf: 'Burkina Faso',
  bi: 'Burundi', cv: 'Cap-Vert', cm: 'Cameroun', cf: 'Centrafrique',
  td: 'Tchad', km: 'Comores', cg: 'Congo', cd: 'RD Congo', ci: "Côte d'Ivoire",
  dj: 'Djibouti', eg: 'Égypte', gq: 'Guinée équatoriale', er: 'Érythrée',
  sz: 'Eswatini', et: 'Éthiopie', ga: 'Gabon', gm: 'Gambie', gh: 'Ghana',
  gn: 'Guinée', gw: 'Guinée-Bissau', ke: 'Kenya', ls: 'Lesotho', lr: 'Libéria',
  ly: 'Libye', mg: 'Madagascar', mw: 'Malawi', ml: 'Mali', mr: 'Mauritanie',
  mu: 'Maurice', ma: 'Maroc', mz: 'Mozambique', na: 'Namibie', ne: 'Niger',
  ng: 'Nigéria', rw: 'Rwanda', st: 'Sao Tomé-et-Principe', sn: 'Sénégal',
  sc: 'Seychelles', sl: 'Sierra Leone', so: 'Somalie', za: 'Afrique du Sud',
  ss: 'Soudan du Sud', sd: 'Soudan', tz: 'Tanzanie', tg: 'Togo', tn: 'Tunisie',
  ug: 'Ouganda', zm: 'Zambie', zw: 'Zimbabwe', eh: 'Sahara occidental',
}

/** Cache des `Intl.DisplayNames` par locale (leur construction n'est pas gratuite). */
const displayNamesParLocale = new Map<string, Intl.DisplayNames | null>()

/**
 * Nom d'un territoire dans la langue courante, à partir de son code ISO2.
 * En français (ou si `Intl.DisplayNames` est indisponible), renvoie le nom
 * français (`nomFr`, sinon `NOMS_PAYS_FR`). Affichage UNIQUEMENT : ne jamais
 * s'en servir comme valeur envoyée à l'API ni comme clé de jointure.
 * `locale` : `useFormatLocale().localeIntl.value` (ex. `en-GB`).
 */
export const nomTerritoireLocalise = (code: string, locale: string, nomFr?: string): string => {
  const connu = nomFr ?? NOMS_PAYS_FR[code.toLowerCase()]
  const repli = connu ?? code.toUpperCase()
  // Hors d'Afrique, la table n'a pas le nom français : Intl le donne.
  if (!locale || (connu && locale.toLowerCase().startsWith('fr'))) return repli
  if (!displayNamesParLocale.has(locale)) {
    try {
      displayNamesParLocale.set(locale, new Intl.DisplayNames([locale], { type: 'region' }))
    }
    catch {
      displayNamesParLocale.set(locale, null)
    }
  }
  const dn = displayNamesParLocale.get(locale)
  try {
    return dn?.of(code.toUpperCase()) ?? repli
  }
  catch {
    return repli
  }
}

/**
 * Alias français usuels (forme normalisée par `normaliserNomPays`) → ISO2,
 * pour les libellés que ni `NOMS_PAYS_FR` ni `Intl.DisplayNames('fr')` ne
 * donnent sous cette forme.
 */
const ALIAS_NOMS_FR: Record<string, string> = {
  rdc: 'cd', rdcongo: 'cd', republiquedemocratiqueducongo: 'cd', congokinshasa: 'cd',
  congobrazzaville: 'cg', republiqueducongo: 'cg',
  capvert: 'cv', caboverde: 'cv',
  swaziland: 'sz', eswatini: 'sz',
  saotomeetprincipe: 'st', saotome: 'st',
  centrafrique: 'cf', republiquecentrafricaine: 'cf',
  cotedivoire: 'ci',
  guineeequatoriale: 'gq',
  ilemaurice: 'mu',
  birmanie: 'mm', myanmar: 'mm',
  republiquetcheque: 'cz', tchequie: 'cz',
  vatican: 'va', saintsiege: 'va',
  palestine: 'ps',
  micronesie: 'fm',
  saintkittsetnevis: 'kn',
  macedoinedunord: 'mk', macedoine: 'mk',
  kosovo: 'xk',
  vietnam: 'vn',
  timororiental: 'tl',
  etatsunis: 'us', usa: 'us',
  royaumeuni: 'gb',
  emiratsarabesunis: 'ae',
  elsalvador: 'sv', salvador: 'sv',
  kirghizistan: 'kg', kirghizstan: 'kg',
}

/** Index inverse « nom français normalisé → ISO2 », construit au premier appel. */
let indexNomsFr: Map<string, string> | null = null

function construireIndexNomsFr(): Map<string, string> {
  const index = new Map<string, string>()
  // 1. Tous les territoires connus d'`Intl` en français (couvre le hors-Afrique).
  try {
    const dn = new Intl.DisplayNames(['fr'], { type: 'region' })
    const A = 'A'.charCodeAt(0)
    for (let i = 0; i < 26; i++) {
      for (let j = 0; j < 26; j++) {
        const code = String.fromCharCode(A + i, A + j)
        let nom: string | undefined
        try { nom = dn.of(code) } catch { nom = undefined }
        if (nom && nom !== code) index.set(normaliserNomPays(nom), code.toLowerCase())
      }
    }
  }
  catch { /* Intl.DisplayNames indisponible : référentiel local seul */ }
  // 2. Référentiel local et alias : prioritaires sur `Intl`.
  for (const [code, nom] of Object.entries(NOMS_PAYS_FR)) index.set(normaliserNomPays(nom), code)
  for (const [alias, code] of Object.entries(ALIAS_NOMS_FR)) index.set(alias, code)
  return index
}

/**
 * Code ISO2 (minuscule) d'un territoire à partir de son nom français, sans
 * tenir compte de la casse, des accents ni de la ponctuation (« Côte d'Ivoire »,
 * « cote divoire », « RD Congo », « RDC »…). `undefined` si non reconnu.
 */
export const isoDepuisNomFr = (nom: string): string | undefined => {
  if (!nom) return undefined
  if (!indexNomsFr) indexNomsFr = construireIndexNomsFr()
  return indexNomsFr.get(normaliserNomPays(nom))
}

/** ViewBox calé au plus près du continent (bbox réelle ~404,350 233×261 + marge mini). */
export const AFRICA_VIEWBOX = '401 347 239 267'

/**
 * Petites îles trop petites pour être visibles : facteur d'agrandissement
 * appliqué autour de leur centroïde, indexé par code ISO2.
 */
export const PETITES_ILES: Record<string, number> = {
  cv: 5, // Cap-Vert
  st: 6, // Sao Tome-et-Principe
  km: 5, // Comores
  mu: 6, // Maurice
  sc: 7, // Seychelles
}

/**
 * Normalise un nom de pays pour comparaison tolérante (sans accents,
 * minuscule, sans ponctuation ni espaces superflus).
 */
export const normaliserNomPays = (nom: string): string =>
  nom
    .normalize('NFD')
    .replace(/[̀-ͯ]/g, '')
    .toLowerCase()
    .replace(/[^a-z0-9]/g, '')

/**
 * Échelle de chaleur des avis de recherche (Retrouv'Amis / Africonnect).
 *
 * Partagée entre la carte et la légende du rail : deux tables séparées
 * divergent, et une légende qui ne décrit plus les couleurs affichées est
 * pire que pas de légende. Ordonnée du plus dense au plus vide : c'est ce
 * qui permet à `couleurChaleurAvis` de prendre le PREMIER palier atteint.
 */
// `libelle` : français (compatibilité) ; `cle` : clé i18n, à afficher par `t(palier.cle)`.
export const PALIERS_CHALEUR = [
  { min: 10, couleur: '#b45309', libelle: '10 avis et plus', cle: 'opportunite.carte_afrique.chaleur.dix_plus' },
  { min: 6, couleur: '#d97706', libelle: '6 à 9 avis', cle: 'opportunite.carte_afrique.chaleur.six_neuf' },
  { min: 3, couleur: '#f59e0b', libelle: '3 à 5 avis', cle: 'opportunite.carte_afrique.chaleur.trois_cinq' },
  { min: 1, couleur: '#fbbf24', libelle: '1 à 2 avis', cle: 'opportunite.carte_afrique.chaleur.un_deux' },
  { min: 0, couleur: '#e5e7eb', libelle: 'Aucun avis', cle: 'opportunite.carte_afrique.chaleur.aucun' }]

/** Couleur d'un territoire selon son nombre d'avis. */
export const couleurChaleurAvis = (compte: number): string =>
  PALIERS_CHALEUR.find(p => compte >= p.min)?.couleur ?? '#e5e7eb'

/**
 * Échelle des pays au Championship, par RANG et non par score : un score brut
 * dépend du nombre de joueurs de la saison, un rang dit tout de suite qui mène.
 * Même logique que `PALIERS_CHALEUR` : partagée par la carte et sa légende, et
 * ordonnée pour que le PREMIER palier atteint l'emporte.
 */
// `libelle` : français (compatibilité) ; `cle` : clé i18n, à afficher par `t(palier.cle)`.
/**
 * Paliers de la carte du Championship, posée sur fond de nuit : le podium en
 * or, argent et bronze (comme les médailles du classement), puis des orangés
 * qui s'assombrissent avec le rang.
 */
export const PALIERS_RANG = [
  { max: 1, couleur: '#FFC24B', libelle: '1er', cle: 'opportunite.carte_afrique.rang.premier' },
  { max: 2, couleur: '#c9ced6', libelle: '2e', cle: 'opportunite.carte_afrique.rang.deuxieme' },
  { max: 3, couleur: '#d08a54', libelle: '3e', cle: 'opportunite.carte_afrique.rang.troisieme' },
  { max: 10, couleur: '#f3a56e', libelle: 'Rangs 4 à 10', cle: 'opportunite.carte_afrique.rang.quatre_dix' },
  { max: 25, couleur: '#c26a3a', libelle: 'Rangs 11 à 25', cle: 'opportunite.carte_afrique.rang.onze_vingt_cinq' },
  { max: Infinity, couleur: '#7a5440', libelle: 'Au-delà', cle: 'opportunite.carte_afrique.rang.au_dela' }]

/** Pays sans joueur : la teinte de la nuit, il se fond dans le fond. */
export const COULEUR_SANS_JOUEUR = '#2f3d35'

/** Couleur d'un pays selon son rang ; `null` (aucun score) en gris. */
export const couleurRangPays = (rang: number | null | undefined): string =>
  rang == null ? COULEUR_SANS_JOUEUR : (PALIERS_RANG.find(p => rang <= p.max)?.couleur ?? COULEUR_SANS_JOUEUR)

/**
 * Boîtes englobantes des sous-tracés d'un `d` SVG.
 *
 * Calcul APPROCHÉ : les points de contrôle des courbes sont pris pour des
 * points du tracé, ce qui élargit très légèrement la boîte. Sur des côtes
 * découpées en segments courts l'écart est de l'ordre du pour cent, et le
 * cadrage l'absorbe dans sa marge. En échange, la fonction est pure, pas de
 * DOM, donc un cadrage juste dès le rendu serveur.
 */
function boitesSousTraces(d: string): Boite[] {
  const jetons = d.match(/[a-zA-Z]|-?[\d.]+(?:e-?\d+)?/g) ?? []
  const boites: Boite[] = []
  let x = 0, y = 0, departX = 0, departY = 0, commande = '', i = 0
  let courante: Boite | null = null

  const nombre = () => Number.parseFloat(jetons[i++] as string)
  const marquer = () => {
    if (!courante) return
    courante.minX = Math.min(courante.minX, x)
    courante.maxX = Math.max(courante.maxX, x)
    courante.minY = Math.min(courante.minY, y)
    courante.maxY = Math.max(courante.maxY, y)
  }

  while (i < jetons.length) {
    // `^…$` : le motif est ANCRÉ, et ce n'est pas cosmétique. `test` sans
    // ancre répond vrai dès qu'une lettre apparaît QUELQUE PART : or un
    // coordonnée en notation scientifique en contient une : `-10e-4`, présent
    // dans le tracé du Sénégal, était donc pris pour une commande. Le parseur
    // basculait sur une commande inconnue, tombait dans `else i++` et cessait
    // d'accumuler : le Sénégal mesurait 1,1 × 3,9 au lieu de 17,3 × 12,5, et
    // sa carte débordait de dix fois son cadre.
    if (/^[a-zA-Z]$/.test(jetons[i] as string)) commande = jetons[i++] as string
    const relatif = commande === commande.toLowerCase()
    const c = commande.toLowerCase()

    if (c === 'm') {
      const a = nombre(); const b = nombre()
      x = relatif ? x + a : a
      y = relatif ? y + b : b
      departX = x; departY = y
      courante = { minX: x, maxX: x, minY: y, maxY: y }
      boites.push(courante)
      // Après un `moveto`, les paires suivantes sont des `lineto` implicites.
      commande = relatif ? 'l' : 'L'
    }
    else if (c === 'l' || c === 't') {
      const a = nombre(); const b = nombre()
      x = relatif ? x + a : a
      y = relatif ? y + b : b
      marquer()
    }
    else if (c === 'h') { const a = nombre(); x = relatif ? x + a : a; marquer() }
    else if (c === 'v') { const a = nombre(); y = relatif ? y + a : a; marquer() }
    else if (c === 'c' || c === 's' || c === 'q' || c === 'a') {
      // On saute les points de contrôle (4 pour C, 2 pour S/Q, 5 pour A) et on
      // ne retient que le point d'arrivée.
      const aSauter = c === 'c' ? 4 : c === 'a' ? 5 : 2
      for (let k = 0; k < aSauter; k++) nombre()
      const a = nombre(); const b = nombre()
      x = relatif ? x + a : a
      y = relatif ? y + b : b
      marquer()
    }
    else if (c === 'z') { x = departX; y = departY }
    else i++
  }

  return boites
}

/** Boîte englobante d'un ensemble de boîtes. */
const reunir = (boites: Boite[]): Boite => boites.reduce((a, b) => ({
  minX: Math.min(a.minX, b.minX),
  maxX: Math.max(a.maxX, b.maxX),
  minY: Math.min(a.minY, b.minY),
  maxY: Math.max(a.maxY, b.maxY),
}))

const aire = (b: Boite) => (b.maxX - b.minX) * (b.maxY - b.minY)

export interface Boite { minX: number, maxX: number, minY: number, maxY: number }

/**
 * `viewBox` cadré sur un territoire, îlots lointains exclus.
 *
 * Trois pays traînent dans leur tracé une possession minuscule à des
 * centaines de kilomètres des côtes : les îles du Prince-Édouard pour
 * l'Afrique du Sud, et des cas analogues au Nigeria et en Tanzanie. Cadrer sur
 * la boîte TOTALE écrase alors le pays dans un coin : l'Afrique du Sud
 * n'occupait que 36 % du cadre, le Nigeria 23 %.
 *
 * Un sous-tracé n'est écarté que s'il réunit DEUX conditions : peser moins de
 * 1 % du sous-tracé principal, ET tomber hors de sa boîte élargie de 20 %.
 * Les deux ensemble, sinon les archipels disparaîtraient, au Cap-Vert aucune
 * des huit îles ne domine, elles se gardent toutes.
 *
 * @param d      chemin SVG du territoire
 * @param marge  marge autour du cadre, en proportion du plus grand côté
 */
export function cadrageTerritoire(d: string, marge = 0.06): string | null {
  const boites = boitesSousTraces(d)
  if (!boites.length) return null

  let retenues = boites
  if (boites.length > 1) {
    const principal = boites.reduce((a, b) => (aire(b) > aire(a) ? b : a))
    const dx = (principal.maxX - principal.minX) * 0.2
    const dy = (principal.maxY - principal.minY) * 0.2
    retenues = boites.filter(b => b === principal
      || aire(b) >= aire(principal) * 0.01
      || (b.maxX >= principal.minX - dx && b.minX <= principal.maxX + dx
        && b.maxY >= principal.minY - dy && b.minY <= principal.maxY + dy))
  }

  const boite = reunir(retenues)
  const largeur = boite.maxX - boite.minX
  const hauteur = boite.maxY - boite.minY
  if (!largeur || !hauteur) return null

  const m = Math.max(largeur, hauteur) * marge
  return [boite.minX - m, boite.minY - m, largeur + m * 2, hauteur + m * 2].join(' ')
}
