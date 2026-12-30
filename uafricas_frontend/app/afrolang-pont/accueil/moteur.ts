// La carte d'accueil d'AfroLang : dessin, déplacement, zoom, toucher.
//
// Tout le reste (texte, liste, fiche) vit dans des composants ; ils partagent
// `EtatCarte`, que ce moteur lit et écrit. La carte est un SVG dont on ne change
// que le cadre : les contours et les 2 300 points sont posés une fois.
import { lettresRares, surTerre, type Boite, type DonneesCarte, type LangueCarte } from './donnees'

export type Filtre = 'bonjour' | 'salles' | 'pays'

export interface EtatCarte {
  /** `null` : les deux rives entières ; `ameriques` ; un code de pays ; `libre` après un zoom à la main. */
  lieu: string | null
  filtre: Filtre
  choisie: string | null
  /** Langue survolée dans la liste, montrée sur la carte. */
  visee: string | null
  /** Ce que la carte montre, une fois arrêtée. */
  cadre: Boite
}

interface Options {
  donnees: DonneesCarte
  etat: EtatCarte
  /** Le bloc entier, son texte, la zone que l'on déplace et son dessin. */
  carte: HTMLElement
  titre: HTMLElement
  /** Le titre et sa promesse ; les trois chiffres. En vue d'ensemble, ils se posent sur l'océan. */
  mots: HTMLElement
  chiffres: HTMLElement
  zone: HTMLElement
  svg: SVGSVGElement
  survol: HTMLElement
  nomPays: (iso: string) => string
  /** « 262 langues » */
  nbLangues: (n: number) => string
  surLangue: (code: string) => void
  surPays: (iso: string) => void
  surOutre: () => void
}

/** Cadres du continent et des Amériques, en unités de carte. */
const AFRIQUE = { x0: 398, x1: 652, y0: 336, y1: 579 }
const OUTRE: Boite = [192, 352, 372, 540]
/** Les deux rives, du golfe du Mexique à Maurice. Le Canada n'est pas dessiné : on s'arrête avant. */
const RIVES = { x0: 189, x1: 656, nord: 306 }
/** À gauche de ce méridien, on regarde les Amériques. */
const ATLANTIQUE = 385
/** Où le texte se pose sur l'océan : x, y, largeur libre. Plus bas que `fond`, le titre toucherait les Guyanes. */
const LARGE = { mots: [314, 328, 118], chiffres: [383, 494, 118], fond: 443 } as const

/** Place de chaque bonjour : x, y, corps, posé sur la mer. */
const SALUTS: Record<string, [x: number, y: number, corps: number, mer?: boolean, ancre?: string]> = {
  kab: [478, 376, 11], wol: [454, 402, 5.8], bam: [464, 418, 6.6], hau: [505, 416, 9],
  amh: [586, 432, 8.6], mos: [472, 433, 5.2], yor: [474, 463, 7, true], lin: [533, 482, 11],
  kin: [561, 461, 6], som: [608, 460, 5.8, true, 'start'], swh: [589, 483, 5.9, true, 'start'],
  plt: [593, 558, 6, true], sna: [556, 514, 6.4], zul: [543.5, 552, 6.8],
  hat: [267, 392, 5.6, true, 'start'], jam: [263, 418, 5.6, true], cab: [229, 437, 5, true, 'end'],
  pap: [278, 442, 7], srn: [317, 476, 9.5],
}
/** Ceux qui tiennent sur un téléphone. */
const COURTS = new Set(['kab', 'hau', 'amh', 'lin', 'zul', 'bam', 'yor', 'sna'])
/** Ceux qui n'ont de place que sur une carte assez grande, en pixels par unité. */
const SERRES: Record<string, number> = { mos: 2.5, bam: 2, jam: 1.95 }

const echapper = (s: string) => s.replace(/[&<>"']/g, c => `&#${c.charCodeAt(0)};`)
const borne = (v: number, min: number, max: number) => Math.max(min, Math.min(max, v))

export const estEtroit = () => window.innerWidth <= 860

export function creerMoteur(o: Options) {
  const { donnees, etat, carte, titre, mots, chiffres, zone, svg, survol } = o
  const { terres, pays, parIso, parCode } = donnees
  const reduit = window.matchMedia('(prefers-reduced-motion: reduce)').matches
  const couche = (nom: string) => svg.querySelector<SVGGElement>(`[data-couche=${nom}]`)!
  const [cOutre, cPays, cSahara, cPoints, cNoms, cSaluts] = ['outre', 'pays', 'sahara', 'points', 'noms', 'saluts'].map(couche) as [SVGGElement, SVGGElement, SVGGElement, SVGGElement, SVGGElement, SVGGElement]
  const cible = svg.querySelector<SVGCircleElement>('[data-cible]')!

  // Taille de la zone en pixels, centre en unités de carte, pixels par unité.
  const V = { W: 1000, H: 700, cx: 520, cy: 455, ppu: null as number | null }
  let parPriorite: LangueCarte[] = []
  /** Chaque point, sa langue et la taille de la terre qui le porte (0 en mer). */
  let points: [SVGCircleElement, LangueCarte, number][] = []
  let clePoints = ''
  let cleSaluts = ''
  let image = 0
  let vol = 0
  /** En route vers la vue d'ensemble : le texte repart sur l'océan en même temps que la carte. */
  let retour = false
  let minuterie: ReturnType<typeof setTimeout> | undefined
  const languesOutre = new Map<string, number>()
  for (const l of donnees.langues) if (l.diaspora) for (const iso of l.pays) languesOutre.set(iso, (languesOutre.get(iso) ?? 0) + 1)
  const paysParAire = [...pays].sort((a, b) => b.aire - a.aire)

  // ── Cadres ────────────────────────────────────────────────────────────────

  /** Sur un téléphone, hauteur du titre et des chiffres en vue d'ensemble. */
  let hautTexte = 200
  /** Les deux rives, l'océan au milieu. Sur un téléphone, l'Afrique seule, sous le texte. */
  function ensemble() {
    const a = AFRIQUE
    if (estEtroit()) {
      // Le continent commence juste sous le texte, quelle que soit la langue.
      if (!etat.lieu) hautTexte = margeTitre + titre.offsetHeight
      const haut = Math.min(hautTexte, V.H * 0.5)
      const ppu = Math.min((V.W - 12) / 214, (V.H - haut - 12) / (a.y1 - a.y0))
      return { ppu, cx: 514, cy: (a.y0 + a.y1) / 2 - haut / 2 / ppu }
    }
    const ppu = Math.min((V.H - 28) / (a.y1 - a.y0), V.W / (RIVES.x1 - RIVES.x0))
    const demi = V.H / 2 / ppu
    return { ppu, cx: (RIVES.x0 + RIVES.x1) / 2, cy: Math.max((a.y0 + a.y1) / 2, RIVES.nord + demi) }
  }
  const echelleBase = () => ensemble().ppu
  const echelle = () => V.ppu ?? echelleBase()
  const bornerEchelle = (p: number) => borne(p, echelleBase() * 0.8, echelleBase() * 36)

  /** Ce que le texte et la fiche recouvrent : la carte se cadre dans ce qui reste. */
  function couvert(fiche: boolean) {
    const droiteTitre = titre.offsetLeft + titre.offsetWidth
    if (estEtroit()) {
      const bas = fiche ? Math.max(0, zone.getBoundingClientRect().top + V.H - window.innerHeight * 0.44) : 0
      return { g: 0, d: 0, h: 150, b: Math.min(bas, V.H - 220) }
    }
    if (fiche && window.innerWidth <= 1240) return { g: droiteTitre - 30, d: 400, h: 0, b: 0 }
    return { g: droiteTitre + 60, d: 0, h: 0, b: 0 }
  }
  const cadrer = (x: number, y: number, ppu: number, m: ReturnType<typeof couvert>) =>
    ({ cx: x - (m.g - m.d) / 2 / ppu, cy: y - (m.h - m.b) / 2 / ppu, ppu })
  function cadrerBoite(b: Boite, marge: number) {
    const m = couvert(false)
    const ppu = bornerEchelle(Math.min((V.W - m.g) / ((b[2] - b[0]) * marge), (V.H - m.h) / ((b[3] - b[1]) * marge)))
    return cadrer((b[0] + b[2]) / 2, (b[1] + b[3]) / 2, ppu, m)
  }

  // ── Dessin ────────────────────────────────────────────────────────────────

  // À égalité, un ordre dispersé mais toujours le même : les noms se répartissent sur la carte.
  const melange = new Map(donnees.langues.map(l => [l, [...l.code].reduce((k, c) => (k * 31 + c.charCodeAt(0)) % 9973, 7)]))
  function trier() {
    parPriorite = donnees.langues.filter(l => l.placee)
      .sort((a, b) => Number(b.salle) - Number(a.salle) || (b.vie ?? 0) - (a.vie ?? 0) || melange.get(a)! - melange.get(b)!)
  }

  const tailleTerre = (l: LangueCarte) => {
    const t = terres.find(t => surTerre([t], l.x, l.y))
    return t ? Math.max(t.b[2] - t.b[0], t.b[3] - t.b[1]) : 0
  }

  function construire() {
    const trace = (d: string, classe: string, plus = '') =>
      `<path class="${classe}" ${plus} d="${d}" vector-effect="non-scaling-stroke"/>`
    cOutre.innerHTML = terres.slice(pays.length).map(t => trace(t.d, 'ac-pays', `data-outre="${t.iso}"`)).join('')
    cPays.innerHTML = pays.map(p => trace(p.d, 'ac-pays', `data-pays="${p.iso}"`)).join('')
    // Limite entre le Maroc et le Sahara occidental en pointillé, comme sur la carte des Nations unies.
    cSahara.innerHTML = '<path class="ac-efface" d="M438.1 382.61H450.4" vector-effect="non-scaling-stroke"/>'
      + '<path class="ac-pointille" d="M437.9 382.61H450.5" vector-effect="non-scaling-stroke"/>'
    trier()
    const poses = [...parPriorite].reverse()
    cPoints.innerHTML = poses.map(l => `<circle data-langue="${l.code}" cx="${l.x.toFixed(1)}" cy="${l.y.toFixed(1)}"/>`).join('')
    points = [...cPoints.children].map((el, k) => [el as SVGCircleElement, poses[k]!, tailleTerre(poses[k]!)])
    cSaluts.innerHTML = Object.entries(SALUTS)
      .flatMap(([code, s]) => { const l = parCode.get(code); return l?.bonjour ? [{ l, s }] : [] })
      .sort((a, b) => a.l.y - b.l.y)
      .map(({ l, s: [x, y, corps, mer, ancre] }, n) =>
        `<text class="ac-salut${mer ? ' ac-mer' : ''}${lettresRares(l.bonjour) ? ' ac-rare' : ''}" data-langue="${l.code}" style="--n:${n}" x="${x}" y="${y}" font-size="${corps}" text-anchor="${ancre ?? 'middle'}">${echapper(l.bonjour)}`
        + `<tspan x="${x}" dy="5.1" font-size="4.1">${l.voix ? '▸ ' : ''}${echapper(l.nom.replace(/ \(.*/, '').toLowerCase())}</tspan></text>`)
      .join('')
    if (!reduit) {
      cSaluts.classList.add('ac-entree')
      setTimeout(() => cSaluts.classList.remove('ac-entree'), 1900)
    }
  }

  function dessinerSaluts(visibles: boolean, ppu: number) {
    cSaluts.style.display = visibles ? '' : 'none'
    const etroit = estEtroit()
    const cle = `${etroit}${ppu.toFixed(2)}`
    if (!visibles || cle === cleSaluts) return
    cleSaluts = cle
    // Sous chaque bonjour, le nom de la langue reste lisible quelle que soit la largeur.
    const petit = etroit ? 12.5 / ppu : Math.max(4.1, 12.5 / ppu)
    for (const t of cSaluts.children as HTMLCollectionOf<SVGTextElement>) {
      const code = t.dataset.langue!
      const sous = t.lastElementChild!
      const [, , corps, mer] = SALUTS[code]!
      t.style.display = (etroit ? COURTS.has(code) && (code !== 'bam' || ppu > 1.65) : ppu > (SERRES[code] ?? 0)) ? '' : 'none'
      t.setAttribute('font-size', String(etroit ? Math.max(corps * 1.2, 12 / ppu) : Math.max(corps, (mer ? 12 : 13) / ppu)))
      sous.setAttribute('font-size', String(petit))
      sous.setAttribute('dy', String(petit * 1.22))
    }
  }

  function dessinerPoints(ppu: number, loupe: number) {
    const entier = !etat.lieu
    const cle = [ppu.toFixed(3), etat.filtre, entier, etat.lieu].join()
    if (cle === clePoints) return
    clePoints = cle
    const ici = etat.lieu && parIso.has(etat.lieu) ? etat.lieu : null
    for (const [el, l, terre] of points) {
      const dehors = !!ici && !l.pays.includes(ici)
      const vif = l.salle && !dehors && (etat.filtre === 'salles' || !entier)
      // Une île trop petite pour se voir : son point la dessine.
      const ile = !vif && terre * ppu < 9
      const opacite = vif || (ile && !dehors) ? 1 : dehors ? 0.22 : !entier ? 0.65 : etat.filtre === 'pays' ? 0.12 : etat.filtre === 'salles' ? 0.2 : 0.4
      el.setAttribute('r', String((vif ? 2.7 : ile || loupe > 2 ? 2 : 1.25) / ppu))
      el.setAttribute('class', vif ? 'ac-vif' : ile ? 'ac-ile' : '')
      el.setAttribute('opacity', String(opacite))
    }
  }

  /** Noms posés par ordre de priorité, sans jamais se toucher à l'écran. */
  function dessinerNoms(x0: number, y0: number, ppu: number, loupe: number) {
    const { W, H } = V
    const entier = !etat.lieu
    const etroit = estEtroit()
    const T = 80
    const cases = new Map<string, Boite[]>()
    const parcourir = (b: Boite, fn: (cle: string) => boolean) => {
      for (let i = Math.floor(b[0] / T); i <= Math.floor(b[2] / T); i++) {
        for (let j = Math.floor(b[1] / T); j <= Math.floor(b[3] / T); j++) if (!fn(`${i},${j}`)) return false
      }
      return true
    }
    const libre = (b: Boite) => parcourir(b, k => !(cases.get(k) ?? []).some(c => b[0] < c[2] && b[2] > c[0] && b[1] < c[3] && b[3] > c[1]))
    const poser = (b: Boite) => parcourir(b, (k) => {
      const c = cases.get(k)
      if (c) c.push(b)
      else cases.set(k, [b])
      return true
    })
    const basTitre = titre.offsetTop + titre.offsetHeight
    const droiteTitre = titre.offsetLeft + titre.offsetWidth
    poser([W - 76, H - (etroit ? 200 : 122), W, H])
    if (entier && !etroit) surOcean().forEach(b => poser(b))
    else poser(entier ? [0, 0, droiteTitre - 20, basTitre] : etroit ? [0, 0, W, basTitre + 24] : [0, 0, droiteTitre + 130, basTitre + 110])

    let html = ''
    let n = 0
    const ecran = (x: number, y: number): [number, number] => [(x - x0) * ppu, (y - y0) * ppu]
    const nommer = (l: LangueCarte, force = false) => {
      const [sx, sy] = ecran(l.x, l.y)
      if (sx < 0 || sy < 0 || sx > W || sy > H) return
      const corps = force ? 20 : l.salle ? 15 : 14
      const air = entier ? 7 : 3
      const ecart = force ? 11 : 6
      const large = l.nom.length * corps * (force ? 0.6 : 0.53)
      const bord = force ? 22 : 0
      const essai = (gauche: boolean) => {
        const g0 = gauche ? sx - ecart - large : sx + ecart
        const b: Boite = [g0 - 4 - (gauche ? air : bord), sy - corps * 0.6 - air, g0 + large + 4 + (gauche ? bord : air), sy + corps * 0.6 + air]
        const aTerre = [0.05, 0.5, 0.95].filter(k => surTerre(terres, x0 + (g0 + large * k) / ppu, l.y)).length
        return { gauche, b, aTerre, net: aTerre % 3 === 0, ok: force || (g0 > 4 && g0 + large < W - 4 && libre(b)) }
      }
      // Tout entier sur la terre ou tout entier sur la mer, sinon de l'autre côté du point.
      const droite = essai(false)
      let e = droite
      if (!droite.ok || !droite.net) {
        const autre = essai(true)
        if (autre.ok && (!droite.ok || autre.net)) e = autre
      }
      if (!e.ok) return
      poser(e.b)
      n++
      html += `<text class="ac-nom${l.salle ? ' ac-vive' : ''}${force ? ' ac-choisi' : ''}${e.aTerre === 0 ? ' ac-mer' : ''}" data-langue="${l.code}" x="${l.x + (e.gauche ? -ecart : ecart) / ppu}" y="${l.y}" font-size="${corps / ppu}" stroke-width="${3.2 / ppu}" text-anchor="${e.gauche ? 'end' : 'start'}" dominant-baseline="central">${echapper(l.nom)}</text>`
    }
    const ici = !!etat.lieu && parIso.has(etat.lieu)
    const nommerPays = (corps: number) => {
      for (const p of paysParAire) {
        const nom = o.nomPays(p.iso)
        const [sx, sy] = ecran(p.x, p.y)
        if (sx < 0 || sy < 0 || sx > W || sy > H || p.iso === etat.lieu) continue
        const place = (p.b[2] - p.b[0]) * ppu * 0.8
        const c = p.aire < 60 ? corps : Math.max(Math.min(11, corps), Math.min(corps, place / (nom.length * 0.52)))
        const large = nom.length * c * 0.52
        const b: Boite = [sx - large / 2 - 3, sy - c * 0.6, sx + large / 2 + 3, sy + c * 0.6]
        if (!libre(b)) continue
        poser(b)
        const mer = p.aire < 60 && !surTerre(terres, p.x - large * 0.4 / ppu, p.y) && !surTerre(terres, p.x + large * 0.4 / ppu, p.y)
        html += `<text class="ac-nom ac-territoire${mer ? ' ac-mer' : ''}" x="${p.x}" y="${p.y}" font-size="${c / ppu}" stroke-width="${3 / ppu}" text-anchor="middle" dominant-baseline="central" pointer-events="none">${echapper(nom)}</text>`
      }
    }

    const enVue = new Set([etat.choisie, etat.visee])
    for (const code of enVue) { const l = code && parCode.get(code); if (l && l.placee) nommer(l, true) }
    if (entier) {
      if (etat.filtre === 'pays') nommerPays(etroit ? 11 : 14)
      if (etat.filtre === 'salles') {
        for (const l of parPriorite) {
          if (!l.salle || n > 60) break
          nommer(l)
        }
      }
    }
    else {
      if (loupe < 1.9 || ici) nommerPays(14)
      for (const l of parPriorite) {
        if (n > 220) break
        if (enVue.has(l.code) || (ici && (l.diaspora || !l.pays.includes(etat.lieu!)))) continue
        if (l.salle || loupe > 1.6 || l.diaspora || ici) nommer(l)
      }
      if (loupe >= 1.9 && loupe < 9 && !ici) nommerPays(13)
    }
    cNoms.innerHTML = html
  }

  function dessiner() {
    if (!etat.lieu) Object.assign(V, ensemble())
    const ppu = echelle()
    const loupe = ppu / echelleBase()
    const x0 = V.cx - V.W / 2 / ppu
    const y0 = V.cy - V.H / 2 / ppu
    svg.setAttribute('viewBox', `${x0} ${y0} ${V.W / ppu} ${V.H / ppu}`)
    svg.classList.toggle('ac-pays-seuls', !etat.lieu && etat.filtre === 'pays')
    placerTexte()
    foncer()
    dessinerSaluts(!etat.lieu && etat.filtre === 'bonjour', ppu)
    dessinerPoints(ppu, loupe)
    dessinerNoms(x0, y0, ppu, loupe)

    const l = parCode.get(etat.visee ?? etat.choisie ?? '')
    if (l?.placee) {
      cible.setAttribute('cx', String(l.x))
      cible.setAttribute('cy', String(l.y))
    }
    cible.setAttribute('r', String(l?.placee ? 6.5 / ppu : 0))
    for (const el of cPays.children as HTMLCollectionOf<SVGPathElement>) el.classList.toggle('ac-actif', el.dataset.pays === etat.lieu)
    clearTimeout(minuterie)
    minuterie = setTimeout(() => { etat.cadre = [x0, y0, x0 + V.W / ppu, y0 + V.H / ppu] }, 120)
  }
  const planifier = () => {
    image ||= requestAnimationFrame(() => {
      image = 0
      dessiner()
    })
  }

  let cleMots = ''
  /** Les deux blocs de texte sur l'océan, en pixels de la zone. */
  function surOcean(): Boite[] {
    const { cx, cy, ppu } = ensemble()
    // En arabe, c'est le bord droit du texte qui est net : on l'écarte de la côte africaine.
    const recul = getComputedStyle(titre).direction === 'rtl' ? 12 : 0
    const poser = (el: HTMLElement, [x, y, l]: readonly [number, number, number]): Boite => {
      const g = (x - recul - cx) * ppu + V.W / 2
      const h = Math.max(24, (y - cy) * ppu + V.H / 2)
      return [g, h, g + l * ppu, h + el.offsetHeight]
    }
    // Un texte trop long pour l'océan (petit écran, langue bavarde) laisse son conseil de côté.
    const cle = [ppu, V.H, mots.textContent].join()
    if (cle !== cleMots) {
      cleMots = cle
      carte.classList.remove('ac-bref')
      carte.classList.toggle('ac-bref', poser(mots, LARGE.mots)[3] > (LARGE.fond - cy) * ppu + V.H / 2)
    }
    return [poser(mots, LARGE.mots), poser(chiffres, LARGE.chiffres)]
  }

  /**
   * Vue d'ensemble : le texte est sur l'océan, entre les deux rives, et ne couvre
   * aucune terre. Dès qu'on s'approche, il glisse à gauche et y reste.
   */
  let auLarge: boolean | null = null
  let arret: ReturnType<typeof setTimeout> | undefined
  function placerTexte() {
    const avant = auLarge
    auLarge = (!etat.lieu || retour) && !estEtroit()
    carte.style.setProperty('--u', `${echelleBase()}px`)
    if (avant !== null && avant !== auLarge) {
      carte.classList.add('ac-glisse')
      clearTimeout(arret)
      arret = setTimeout(() => carte.classList.remove('ac-glisse'), 700)
    }
    carte.classList.toggle('ac-au-large', auLarge)
    const places = auLarge ? surOcean() : []
    for (const [k, el] of [mots, chiffres].entries()) {
      const b = places[k]
      el.style.translate = b ? `${b[0] - titre.offsetLeft - el.offsetLeft}px ${b[1] - margeTitre - el.offsetTop}px` : ''
    }
  }

  /** Un voile noir se lève derrière le texte quand la carte passe dessous (zoom, ou page qui défile sur un téléphone). */
  let margeTitre = 0
  const foncer = () => {
    const colle = titre.getBoundingClientRect().top - carte.getBoundingClientRect().top - margeTitre > 8
    carte.classList.toggle('ac-fonce', (!!etat.lieu && !retour) || (estEtroit() && colle))
  }

  // ── Se déplacer ───────────────────────────────────────────────────────────

  function voler(c: { cx: number, cy: number, ppu: number }, fin?: () => void) {
    retour = !!fin
    const de = { cx: V.cx, cy: V.cy, ppu: echelle() }
    const a = { cx: c.cx, cy: c.cy, ppu: bornerEchelle(c.ppu) }
    cancelAnimationFrame(vol)
    const arriver = () => {
      Object.assign(V, a)
      fin?.()
      retour = false
      planifier()
    }
    if (reduit) return arriver()
    const loin = Math.hypot(a.cx - de.cx, a.cy - de.cy) * Math.min(a.ppu, de.ppu) > V.W * 0.8
    const duree = loin ? 1100 : 480
    const debut = performance.now()
    const pas = (t: number) => {
      const k = borne((t - debut) / duree, 0, 1)
      const e = loin ? (k < 0.5 ? 4 * k ** 3 : 1 - (2 - 2 * k) ** 3 / 2) : 1 - (1 - k) ** 3
      V.cx = de.cx + (a.cx - de.cx) * e
      V.cy = de.cy + (a.cy - de.cy) * e
      V.ppu = Math.exp(Math.log(de.ppu) + (Math.log(a.ppu) - Math.log(de.ppu)) * e)
      if (k >= 1) return arriver()
      dessiner()
      vol = requestAnimationFrame(pas)
    }
    vol = requestAnimationFrame(pas)
  }

  const allerPays = (iso: string) => {
    const p = parIso.get(iso)
    if (!p) return
    const m = 2.2
    etat.lieu = iso
    etat.choisie = null
    voler(cadrerBoite([p.b[0] - m, p.b[1] - m, p.b[2] + m, p.b[3] + m], 1.25))
  }
  const allerAmeriques = () => {
    etat.lieu = 'ameriques'
    etat.choisie = null
    voler(cadrerBoite(OUTRE, 1.02))
  }
  const rentrer = (filtre: Filtre = 'bonjour') => {
    etat.choisie = null
    etat.filtre = filtre
    etat.lieu ??= 'libre'
    voler(ensemble(), () => { etat.lieu = null })
  }
  const choisir = (code: string) => {
    const l = parCode.get(code)
    if (!l) return
    etat.choisie = code
    etat.visee = null
    survol.hidden = true
    if (!l.placee) return planifier()
    if (l.diaspora) etat.lieu = 'ameriques'
    else if (!etat.lieu || etat.lieu === 'ameriques' || (parIso.has(etat.lieu) && !l.pays.includes(etat.lieu))) etat.lieu = 'libre'
    const ppu = Math.max(echelle(), echelleBase() * (l.diaspora ? 2.4 : 4))
    voler(cadrer(l.x, l.y, ppu, couvert(true)))
  }
  const aLaMain = () => {
    if (!etat.lieu) V.ppu = echelle()
    if (etat.lieu !== 'ameriques' || V.cx > ATLANTIQUE) etat.lieu = 'libre'
  }
  const zoomer = (facteur: number) => {
    const p = echelle() * facteur
    if (facteur < 1 && etat.lieu && p <= echelleBase() * 1.05) return rentrer()
    // Au centre de la vue d'ensemble il n'y a que l'océan : le premier « + » va vers l'Afrique.
    const { cx, cy } = etat.lieu ? V : { cx: 514, cy: 450 }
    aLaMain()
    voler({ cx, cy, ppu: p })
  }

  // ── Souris et doigts ──────────────────────────────────────────────────────

  const doigts = new Map<number, { x: number, y: number }>()
  let glisse: { x: number, y: number, cx: number, cy: number, ppu: number } | null = null
  let pince: { d: number, ppu: number, ax: number, ay: number } | null = null
  let aBouge = false

  /** Écart d'un point de l'écran au centre de la carte, en pixels. */
  const depuisCentre = (x: number, y: number): [number, number] => {
    const r = zone.getBoundingClientRect()
    return [x - r.left - V.W / 2, y - r.top - V.H / 2]
  }
  const saisir = () => {
    const [a, b] = [...doigts.values()]
    const ppu = echelle()
    glisse = pince = null
    if (a && b) {
      const [mx, my] = depuisCentre((a.x + b.x) / 2, (a.y + b.y) / 2)
      pince = { d: Math.hypot(a.x - b.x, a.y - b.y) || 1, ppu, ax: V.cx + mx / ppu, ay: V.cy + my / ppu }
    }
    else if (a) glisse = { x: a.x, y: a.y, cx: V.cx, cy: V.cy, ppu }
  }
  const auSol = (e: PointerEvent) => {
    if (e.pointerType === 'mouse' && e.button !== 0) return
    cancelAnimationFrame(vol)
    retour = false
    doigts.set(e.pointerId, { x: e.clientX, y: e.clientY })
    zone.classList.add('ac-prise-main')
    aBouge = false
    saisir()
  }
  const bouger = (e: PointerEvent) => {
    if (!doigts.has(e.pointerId)) return montrerNom(e)
    doigts.set(e.pointerId, { x: e.clientX, y: e.clientY })
    const [a, b] = [...doigts.values()]
    if (pince && a && b) {
      const [mx, my] = depuisCentre((a.x + b.x) / 2, (a.y + b.y) / 2)
      const ppu = bornerEchelle(pince.ppu * Math.hypot(a.x - b.x, a.y - b.y) / pince.d)
      aLaMain()
      Object.assign(V, { ppu, cx: pince.ax - mx / ppu, cy: pince.ay - my / ppu })
      aBouge = true
      planifier()
    }
    else if (glisse) {
      const dx = e.clientX - glisse.x
      const dy = e.clientY - glisse.y
      if (Math.abs(dx) + Math.abs(dy) > 6) aBouge = true
      if (!aBouge) return
      aLaMain()
      Object.assign(V, { ppu: glisse.ppu, cx: borne(glisse.cx - dx / glisse.ppu, 200, 640), cy: borne(glisse.cy - dy / glisse.ppu, 330, 590) })
      survol.hidden = true
      planifier()
    }
  }
  const lever = (e: PointerEvent) => {
    if (!doigts.delete(e.pointerId)) return
    if (doigts.size) saisir()
    else {
      glisse = pince = null
      zone.classList.remove('ac-prise-main')
    }
  }
  const montrerNom = (e: PointerEvent) => {
    if (e.pointerType !== 'mouse') return
    const t = (e.target as Element).closest?.<SVGElement>('circle[data-langue],.ac-salut,.ac-pays')
    if (!t || !svg.contains(t) || (t.dataset.pays && (etat.lieu === t.dataset.pays || echelle() > echelleBase() * 4))) {
      survol.hidden = true
      return
    }
    const l = parCode.get(t.dataset.langue ?? '')
    const p = parIso.get(t.dataset.pays ?? '')
    const outre = t.dataset.outre
    const nOutre = languesOutre.get(outre ?? '') ?? 0
    const [nom, detail] = l
      ? [l.nom, l.pays.slice(0, 3).map(o.nomPays).join(', ')]
      : p ? [o.nomPays(p.iso), o.nbLangues(p.langues)] : outre ? [o.nomPays(outre), nOutre ? o.nbLangues(nOutre) : ''] : ['', '']
    survol.innerHTML = `<b>${echapper(nom)}</b> <span>${echapper(detail)}</span>`
    survol.hidden = false
    const r = zone.getBoundingClientRect()
    survol.style.left = `${Math.min(e.clientX - r.left + 14, V.W - survol.offsetWidth - 8)}px`
    survol.style.top = `${Math.max(8, e.clientY - r.top - 40)}px`
  }
  const cacherNom = () => { survol.hidden = true }
  const toucher = (e: MouseEvent) => {
    // Fin d'un déplacement, pas un toucher.
    if (aBouge) {
      aBouge = false
      return
    }
    const b = (e.target as Element).closest<SVGElement>('[data-langue],[data-pays],[data-outre]')
    if (b?.dataset.langue) o.surLangue(b.dataset.langue)
    else if (b?.dataset.pays) o.surPays(b.dataset.pays)
    else if (b?.dataset.outre && !etat.lieu) o.surOutre()
  }
  const molette = (e: WheelEvent) => {
    e.preventDefault()
    const p = echelle()
    const n = bornerEchelle(p * Math.exp(-e.deltaY * 0.0018))
    const [mx, my] = depuisCentre(e.clientX, e.clientY)
    cancelAnimationFrame(vol)
    retour = false
    aLaMain()
    Object.assign(V, { ppu: n, cx: V.cx + mx / p - mx / n, cy: V.cy + my / p - my / n })
    survol.hidden = true
    planifier()
  }

  const mesurer = () => {
    const r = zone.getBoundingClientRect()
    if (!r.width || !r.height) return
    V.W = r.width
    V.H = r.height
    margeTitre = parseFloat(getComputedStyle(titre).marginTop) || 0
    planifier()
  }
  const taille = new ResizeObserver(mesurer)

  construire()
  taille.observe(zone)
  taille.observe(titre)
  mesurer()
  zone.addEventListener('pointerdown', auSol)
  zone.addEventListener('pointerleave', cacherNom)
  zone.addEventListener('click', toucher)
  carte.addEventListener('wheel', molette, { passive: false })
  window.addEventListener('pointermove', bouger)
  window.addEventListener('pointerup', lever)
  window.addEventListener('pointercancel', lever)
  window.addEventListener('scroll', foncer, { passive: true })

  return {
    choisir, allerPays, allerAmeriques, rentrer, zoomer, planifier,
    /** Après une nouvelle liste de salles, ou un changement de langue du site. */
    rafraichir() {
      trier()
      clePoints = ''
      planifier()
    },
    detruire() {
      cancelAnimationFrame(vol)
      cancelAnimationFrame(image)
      clearTimeout(minuterie)
      clearTimeout(arret)
      taille.disconnect()
      window.removeEventListener('pointermove', bouger)
      window.removeEventListener('pointerup', lever)
      window.removeEventListener('pointercancel', lever)
      window.removeEventListener('scroll', foncer)
    },
  }
}
export type Moteur = ReturnType<typeof creerMoteur>
