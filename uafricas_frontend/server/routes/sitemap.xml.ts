// Plan du site pour les moteurs de recherche : les rubriques publiques stables.
// Les fiches de contenu (chaînes, événements, pays…) sont découvertes par l'exploration
// des liens depuis ces rubriques ; les y ajouter demandera de lire l'API.
const RUBRIQUES: Array<{ chemin: string, priorite: number, frequence: string }> = [
  { chemin: '/', priorite: 1.0, frequence: 'daily' },
  { chemin: '/publications', priorite: 0.8, frequence: 'daily' },
  { chemin: '/decouvrir', priorite: 0.8, frequence: 'weekly' },
  { chemin: '/agir', priorite: 0.8, frequence: 'weekly' },
  { chemin: '/activites', priorite: 0.8, frequence: 'daily' },
  { chemin: '/activites/tour-afrique', priorite: 0.6, frequence: 'weekly' },
  { chemin: '/activites/contes', priorite: 0.6, frequence: 'weekly' },
  { chemin: '/activites/pose-le-pays', priorite: 0.6, frequence: 'weekly' },
  { chemin: '/activites/concours', priorite: 0.6, frequence: 'daily' },
  { chemin: '/activites/championship', priorite: 0.5, frequence: 'daily' },
  { chemin: '/medias', priorite: 0.8, frequence: 'daily' },
  { chemin: '/medias/tele', priorite: 0.8, frequence: 'daily' },
  { chemin: '/medias/radios', priorite: 0.7, frequence: 'daily' },
  { chemin: '/vidafrica', priorite: 0.7, frequence: 'weekly' },
  { chemin: '/afripulse', priorite: 0.8, frequence: 'weekly' },
  { chemin: '/evenements', priorite: 0.7, frequence: 'daily' },
  { chemin: '/evenements/videos', priorite: 0.7, frequence: 'daily' },
  { chemin: '/evenements/themes', priorite: 0.6, frequence: 'monthly' },
  { chemin: '/universite', priorite: 0.7, frequence: 'weekly' },
  { chemin: '/afrolang', priorite: 0.7, frequence: 'weekly' },
  { chemin: '/afrolang/lexique', priorite: 0.6, frequence: 'weekly' },
  { chemin: '/codi-moi', priorite: 0.6, frequence: 'weekly' },
  { chemin: '/centres', priorite: 0.6, frequence: 'monthly' },
  { chemin: '/bibliotheques', priorite: 0.6, frequence: 'monthly' },
  { chemin: '/bibliotheque/humaine', priorite: 0.6, frequence: 'weekly' },
  { chemin: '/bibliotheque/numerique', priorite: 0.6, frequence: 'weekly' },
  { chemin: '/experts', priorite: 0.6, frequence: 'weekly' },
  { chemin: '/marche-africain', priorite: 0.6, frequence: 'weekly' },
  { chemin: '/marche-africain/annonces', priorite: 0.6, frequence: 'daily' },
  { chemin: '/marche-africain/filieres', priorite: 0.6, frequence: 'monthly' },
  { chemin: '/marche-africain/guichet', priorite: 0.5, frequence: 'monthly' },
  { chemin: '/marche-africain/zlecaf', priorite: 0.6, frequence: 'monthly' },
  { chemin: '/marche-africain/guide', priorite: 0.5, frequence: 'monthly' },
  { chemin: '/marche-africain/chances', priorite: 0.5, frequence: 'monthly' },
  { chemin: '/marche-africain/investir', priorite: 0.5, frequence: 'monthly' },
  { chemin: '/marche-africain/annuaire', priorite: 0.5, frequence: 'monthly' },
  { chemin: '/marche-africain/activites', priorite: 0.4, frequence: 'monthly' },
  { chemin: '/marche-africain/prudence', priorite: 0.4, frequence: 'monthly' },
  { chemin: '/marche-africain/bourses', priorite: 0.3, frequence: 'monthly' },
  { chemin: '/marche-africain/payer', priorite: 0.3, frequence: 'monthly' },
  { chemin: '/africantives', priorite: 0.6, frequence: 'weekly' },
  { chemin: '/echanges-sabbatiques', priorite: 0.5, frequence: 'monthly' },
  { chemin: '/arbre-genealogique', priorite: 0.5, frequence: 'monthly' },
  { chemin: '/retrouve-amis', priorite: 0.5, frequence: 'weekly' },
  { chemin: '/africa-culture', priorite: 0.5, frequence: 'monthly' },
  { chemin: '/mindshiftlab', priorite: 0.5, frequence: 'monthly' },
  { chemin: '/actions', priorite: 0.5, frequence: 'monthly' },
  { chemin: '/universite/gouvernance', priorite: 0.5, frequence: 'weekly' },
  { chemin: '/initiatives', priorite: 0.5, frequence: 'monthly' },
  { chemin: '/africanphonie', priorite: 0.5, frequence: 'monthly' },
  { chemin: '/soumettre-projet', priorite: 0.4, frequence: 'monthly' },
  { chemin: '/financer-projet', priorite: 0.4, frequence: 'monthly' },
  { chemin: '/devenir-partenaire', priorite: 0.4, frequence: 'monthly' },
  { chemin: '/devenir-expert', priorite: 0.4, frequence: 'monthly' },
  { chemin: '/a-propos', priorite: 0.5, frequence: 'monthly' },
  { chemin: '/a-propos/mission', priorite: 0.4, frequence: 'yearly' },
  { chemin: '/a-propos/partenaires', priorite: 0.4, frequence: 'monthly' },
  { chemin: '/a-propos/faq', priorite: 0.4, frequence: 'monthly' },
  { chemin: '/a-propos/contact', priorite: 0.4, frequence: 'yearly' },
]

export default defineEventHandler((event) => {
  const site = String(useRuntimeConfig(event).public.siteUrl).replace(/\/$/, '')
  const urls = RUBRIQUES.map(r =>
    `  <url><loc>${site}${r.chemin}</loc><changefreq>${r.frequence}</changefreq><priority>${r.priorite.toFixed(1)}</priority></url>`,
  ).join('\n')
  setHeader(event, 'Content-Type', 'application/xml; charset=utf-8')
  setHeader(event, 'Cache-Control', 'public, max-age=3600')
  return `<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n${urls}\n</urlset>\n`
})
