/**
 * Investir : dix pistes, classées par les vrais échanges de chaque pays. Aucun
 * rendement, aucune promesse : seulement où le besoin se voit dans les chiffres.
 */
import { CODES, estFragile, FICHE, type Atlas, type Iso } from '~/marche/calculs'

export interface Piste { cle: string, icone: string, rang: Array<[Iso, number]>, source?: string }
export const GROUPES_PISTES: Array<{ cle: string, icone: string, pistes: string[] }> = [
  { cle: 'batir', icone: 'road', pistes: ['infra', 'entrepot', 'froid'] },
  { cle: 'circuler', icone: 'truck', pistes: ['route', 'transit', 'paie', 'num'] },
  { cle: 'garantir', icone: 'shield-check', pistes: ['transfo', 'labo', 'emball'] },
]
export const APPORTS = [['argent', 'coins'], ['savoir', 'bulb'], ['reseau', 'users-group'], ['retour', 'building-store']] as const
/** Filière proposée d'office dans l'annonce « J'investis » d'une piste. */
export const FILIERE_PISTE: Record<string, string> = { froid: 'fruits-legumes', transfo: 'agroalimentaire', emball: 'agroalimentaire', num: 'transport-logistique' }

export const pistes = (at: Atlas): Piste[] => {
  const famille = (...k: string[]) => (f: string) => k.includes(at.filiere[f]?.famille ?? '')
  const rang = (v: (c: Iso) => number) => CODES.map(c => [c, v(c)] as [Iso, number]).filter(x => x[1] > 0).sort((p, q) => q[1] - p[1])
  const flux = rang(c => at.venteAfrique(c, f => f !== 'petrole') + at.achatAfrique(c, f => f !== 'petrole'))
  /** Pays sans mer que dessert le port d'un pays (texte « voisin » de leur fiche). */
  const dessert = (c: Iso) => { const p = FICHE[c]!.port?.[0]; return p ? CODES.filter(v => FICHE[v]!.voisin?.[0].includes(p)).length : 0 }
  return [
    { cle: 'infra', icone: 'road', rang: flux, source: 'https://www.uneca.org/stories/perspectives-the-long-winding-road-defining-africa%E2%80%99s-infrastructure-development' },
    { cle: 'entrepot', icone: 'box', rang: flux },
    { cle: 'froid', icone: 'snowflake', rang: rang(c => at.venteAfrique(c, estFragile)), source: 'https://africamonitoring.com/news/economy/232' },
    { cle: 'route', icone: 'truck', rang: rang(c => (FICHE[c]!.e ? at.achatAfrique(c) : 0)), source: 'https://www.uneca.org/stories/infrastructure-demand-boosts-investment-opportunities' },
    { cle: 'transit', icone: 'file-text', rang: rang(dessert) },
    { cle: 'paie', icone: 'coins', rang: rang(c => (FICHE[c]!.papss ? 0 : at.achatAfrique(c, f => f !== 'petrole'))), source: 'https://media.afreximbank.com/afrexim/African-Trade-Report_2025.pdf' },
    { cle: 'num', icone: 'device-mobile', rang: [] },
    { cle: 'transfo', icone: 'building-store', rang: rang(c => at.achatAfrique(c, f => f === 'agroalimentaire')) },
    { cle: 'labo', icone: 'shield-check', rang: rang(c => at.venteAfrique(c, famille('agriculture', 'peche_elevage'))) },
    { cle: 'emball', icone: 'package', rang: rang(c => at.venteAfrique(c, f => ['agroalimentaire', 'hygiene-cosmetiques', 'textile-habillement'].includes(f))) },
  ]
}
/** Les pistes d'un pays : celles où il est le mieux placé d'abord, le numérique partout. */
export const pistesDe = (at: Atlas, c: Iso) => pistes(at)
  .map((p) => { const i = p.rang.findIndex(x => x[0] === c); return { ...p, valeur: i < 0 ? null : p.rang[i]![1], place: i < 0 ? 98 : i / p.rang.length * 50 } })
  .filter(p => p.valeur !== null || p.cle === 'num').sort((a, b) => a.place - b.place)
