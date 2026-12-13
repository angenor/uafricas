/**
 * Outils de texte de la recherche globale : comparaison sans accents ni
 * majuscules, rang de pertinence d'un titre, découpage pour le surlignage.
 * Auto-importé par Nuxt (app/utils/).
 */

/** Un caractère ramené à sa forme de comparaison (« É » → « e »). */
const normaliserCaractere = (c: string): string => {
  const n = c.normalize('NFD').replace(/\p{Diacritic}/gu, '').toLowerCase()
  // Garder une correspondance 1 pour 1 avec le texte d'origine : un caractère
  // qui s'étendrait (ligature) est réduit à son premier signe.
  return n.length === 1 ? n : (n.charAt(0) || c.toLowerCase().charAt(0) || c)
}

/** Texte sans accents, en minuscules, de même longueur que l'original. */
export const normaliserRecherche = (texte: string): string =>
  Array.from(texte).map(normaliserCaractere).join('')

const estDebutDeMot = (texte: string, index: number): boolean =>
  index === 0 || /[\s'’\-(«"/.,:;]/.test(texte.charAt(index - 1))

/**
 * Rang d'un titre pour un terme, du plus pertinent au moins pertinent :
 * 0 le titre commence par le terme, 1 un mot du titre commence par le terme,
 * 2 le terme est au milieu d'un mot (« mali » dans « Somalie »),
 * 3 le terme n'est pas dans le titre (trouvé dans la description).
 */
export const rangPertinence = (titre: string, terme: string): number => {
  const t = normaliserRecherche(titre)
  const q = normaliserRecherche(terme.trim())
  if (!q) return 3
  if (t.startsWith(q)) return 0
  let i = t.indexOf(q)
  const trouve = i >= 0
  while (i >= 0) {
    if (estDebutDeMot(t, i)) return 1
    i = t.indexOf(q, i + 1)
  }
  return trouve ? 2 : 3
}

export interface MorceauTexte {
  texte: string
  surligne: boolean
}

/** Découpe un texte en morceaux, ceux qui correspondent au terme surlignés. */
export const decouperSurlignage = (texte: string, terme: string): MorceauTexte[] => {
  const q = normaliserRecherche(terme.trim())
  if (!q || !texte) return [{ texte, surligne: false }]
  const caracteres = Array.from(texte)
  const t = caracteres.map(normaliserCaractere).join('')
  const morceaux: MorceauTexte[] = []
  let curseur = 0
  let i = t.indexOf(q)
  while (i >= 0) {
    if (i > curseur) morceaux.push({ texte: caracteres.slice(curseur, i).join(''), surligne: false })
    morceaux.push({ texte: caracteres.slice(i, i + q.length).join(''), surligne: true })
    curseur = i + q.length
    i = t.indexOf(q, curseur)
  }
  if (curseur < caracteres.length) morceaux.push({ texte: caracteres.slice(curseur).join(''), surligne: false })
  return morceaux
}

/** Lien de la fenêtre de recherche qui n'est pas un contenu (écran, raccourci). */
export interface LienRecherche {
  libelle: string
  lien: string
  icone: string
  sousTexte?: string
  /** Texte supplémentaire où chercher le terme (synonymes, espace). */
  motsCles?: string
}
