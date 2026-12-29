/**
 * Où en est la ZLECAf, pays par pays. Le relevé vient du serveur
 * (`GET /api/zlecaf/ratifications`), relu chaque lundi ; le reste (plan national,
 * visas, paiements) des fiches sourcées. Ratifié ne veut pas dire « tarifs publiés ».
 */
import { FICHE, type Iso } from '~/marche/calculs'

export interface Ratifications {
  releve_le: string
  dernier?: { pays: Iso, quoi: string, le: string }
  pas_signe: Iso[]
  pas_ratifie: Iso[]
  depots: Record<Iso, string>
  tarifs_publies: Iso[]
  comites: Record<'d' | 's' | 'c', Iso[]>
  libre_circulation: Iso[]
  protocoles: Record<string, { en_vigueur: boolean, pays: Record<Iso, string> }>
}
export type Feu = 'g' | 'o' | 'n'
export type Statut = 'oui' | 'att' | 'non'

export const SOURCES = {
  depots: 'https://www.tralac.org/documents/resources/cfta/5170-agreement-establishing-the-afcfta-status-list-as-at-19-09-2023/file.html',
  strategies: 'https://oneafricanmarket.org/wp-content/uploads/2024/11/UNECA-2024-AfCFTA-Implementation-Strategies-synthesis-report.pdf',
  visas: 'https://www.visaopenness.org/',
  papss: 'https://papss.com/',
  obstacles: 'https://www.tradebarriers.africa',
  contacts: 'https://www.tradebarriers.africa/fr/contacts',
  etariff: 'https://etariff.au-afcfta.org/',
  origine: 'https://www.wcoomd.org/-/media/wco/public/fr/pdf/topics/origin/instruments-and-tools/afcfta/wco_practical-guide-for-the-implementation-of-afcfta-roo_fr.pdf?la=fr',
  tarifs: 'https://www.tralac.org/resources/our-resources/6730-continental-free-trade-area-cfta.html',
  accord: 'https://www.tralac.org/documents/resources/cfta/6628-afcfta-agreement-legally-scrubbed-signed-16-may-2018-1.html',
  protocoles: 'https://thehighstreetjournal.com/lead-by-example-what-ghana-can-do-at-home-before-it-chairs-the-african-union/',
  comites: 'https://knowledgehub-sro-na.uneca.org/wp-content/uploads/2024/11/01-Zakaria-Laghzaoui-AfCFTA.pdf',
  personnes: 'https://au.int/treaties/protocol-treaty-establishing-african-economic-community-relating-free-movement-persons',
} as const
export const SITES_UNIONS: Record<string, string> = { UEMOA: 'https://www.uemoa.int', CEDEAO: 'https://www.ecowas.int', CEMAC: 'https://www.cemac.int', EAC: 'https://www.eac.int', SADC: 'https://www.sadc.int', COMESA: 'https://www.comesa.int', SACU: 'https://www.sacu.int' }

const T = 'https://www.tralac.org/documents/resources/cfta/'
/** Les protocoles de l'accord : clé de texte, icône, lien, année d'adoption. */
export const PROTOCOLES: Array<{ cle: string, icone: string, lien: string, annee?: string }> = [
  { cle: 'mar', icone: 'package', lien: SOURCES.accord },
  { cle: 'ser', icone: 'briefcase', lien: SOURCES.accord },
  { cle: 'dif', icone: 'scale', lien: SOURCES.accord },
  { cle: 'inv', icone: 'trending-up', lien: `${T}5547-afcfta-protocol-on-investment.html`, annee: '2023' },
  { cle: 'con', icone: 'building-store', lien: `${T}5543-afcfta-protocol-on-competition-policy.html`, annee: '2023' },
  { cle: 'pi', icone: 'bulb', lien: `${T}5545-afcfta-protocol-on-intellectual-property-rights.html`, annee: '2023' },
  { cle: 'num', icone: 'device-mobile', lien: `${T}5542-afcfta-protocol-on-digital-trade.html`, annee: '2024' },
  { cle: 'fj', icone: 'users', lien: `${T}5546-afcfta-protocol-on-woman-and-youth-in-trade.html`, annee: '2024' },
]

export const statut = (r: Ratifications, c: Iso): Statut => r.pas_signe.includes(c) ? 'non' : r.pas_ratifie.includes(c) ? 'att' : 'oui'
export const depot = (r: Ratifications, c: Iso) => r.depots[c] ?? FICHE[c]?.dep

/** Les droits réduits y sont-ils publiés ? */
export const tarifs = (r: Ratifications, c: Iso): { feu: Feu, cas: 'publies' | 'vote' | 'inconnu', source: string } =>
  r.tarifs_publies.includes(c)
    ? { feu: 'g', cas: 'publies', source: SOURCES.tarifs }
    : c === 'ci' ? { feu: 'o', cas: 'vote', source: FICHE.ci!.lois!.at(-1)![2] } : { feu: 'n', cas: 'inconnu', source: SOURCES.tarifs }

export const comite = (r: Ratifications, c: Iso): { feu: Feu, cas: 'cree' | 'existant' | 'creation' | 'inconnu' } =>
  r.comites.d.includes(c) || FICHE[c]?.struct?.length ? { feu: 'g', cas: 'cree' }
    : r.comites.s.includes(c) ? { feu: 'o', cas: 'existant' } : r.comites.c.includes(c) ? { feu: 'o', cas: 'creation' } : { feu: 'n', cas: 'inconnu' }

/** La réponse courte : peut-on payer moins de droits de douane dans ce pays ? */
export const reponseDroits = (r: Ratifications, c: Iso): Feu => statut(r, c) !== 'oui' ? 'n' : tarifs(r, c).feu === 'g' ? 'g' : 'o'

/** Note de NOTRE fiche sur 8 : quatre contacts, signature, ratification, texte national, union. */
export const noteFiche = (r: Ratifications, c: Iso, typesActeurs: Set<string>) => {
  const p = FICHE[c]!
  return [p.foc, typesActeurs.has('autorite_commerce'), typesActeurs.has('chambre_commerce'), typesActeurs.has('normes_controle'),
    statut(r, c) !== 'non', statut(r, c) === 'oui', p.doc?.length || p.lois?.length || p.str === 'v', p.u.length].filter(Boolean).length
}
