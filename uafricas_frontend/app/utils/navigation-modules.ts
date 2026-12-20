import type { NomIconeMenu } from '~/utils/iconesMenu'

/**
 * Arborescence publique de la plateforme, la SOURCE UNIQUE : six catégories,
 * vingt et une applications (cahier des charges « nouveau menu », 12/12/2026).
 *
 * La lisent : le menu latéral et ses panneaux, le bloc Explorer, les onglets
 * d'application, la page `/agir`, les pages de catégorie, la recherche et
 * l'ancienne barre (`LayoutNavBar`). Une application ajoutée ici paraît partout.
 *
 * Une catégorie porte deux noms : ce qu'elle fait (« Héritage vivant », traduit)
 * et sa marque (« Africarise », jamais traduite), montrée en gris.
 */

/** Une application rattachée à une catégorie. */
export interface SousModuleAfricans {
  id: string
  /** Nom de marque, en français : repli et back-office. */
  label: string
  /** Préfixe de traduction : `${cle}.label` et `${cle}.description`. */
  cle: string
  to: string
  /** Icône du menu (Tabler, contour). */
  icone: NomIconeMenu
  /** Icône FontAwesome, pour l'ancienne barre et la recherche. */
  icon: string
  /** Noms d'avant le 12/12/2026 : les taper mène encore à l'application. */
  anciensNoms?: string[]
  /** Synonymes : la recherche les trouve aussi. */
  motsCles?: string
}

/** Une catégorie du menu. */
export interface ModuleAfricans {
  id: string
  /** Marque du module, affichée en gris à droite du nom de la catégorie. */
  module: string
  /** Préfixe de traduction : `${cle}.label`, `${cle}.titre`, `${cle}.description`. */
  cle: string
  to: string
  icone: NomIconeMenu
  /** Icône FontAwesome, pour la recherche. */
  icon: string
  /** Bandeau de la page de catégorie. */
  image?: string
  items: SousModuleAfricans[]
}

export const MODULES_AFRICANS: ModuleAfricans[] = [
  {
    id: 'africarise',
    module: 'Africarise',
    cle: 'menu.categories.heritage',
    to: '/africa-culture',
    icone: 'tree',
    icon: 'fa-solid fa-tree',
    image: '/images/africans/heros/hero-afroculture.jpg',
    items: [
      { id: 'afrolang', label: 'Afrolang', cle: 'menu.apps.afrolang', to: '/afrolang', icone: 'language', icon: 'fa-solid fa-language', motsCles: 'langues salles lexique' },
      { id: 'codimoi', label: 'Codimoi', cle: 'menu.apps.codimoi', to: '/codi-moi', icone: 'notebook', icon: 'fa-solid fa-book-open', motsCles: 'codi-moi proverbes citations coffre' },
      { id: 'rootstree', label: 'Rootstree', cle: 'menu.apps.rootstree', to: '/arbre-genealogique', icone: 'binary-tree', icon: 'fa-solid fa-tree', motsCles: 'arbre généalogique famille' },
      { id: 'africonnect', label: 'Africonnect', cle: 'menu.apps.africonnect', to: '/retrouve-amis', icone: 'user-search', icon: 'fa-solid fa-users', motsCles: 'retrouver amis avis de recherche' },
      { id: 'afroculture', label: 'Afroculture', cle: 'menu.apps.afroculture', to: '/centres', icone: 'masks-theater', icon: 'fa-solid fa-masks-theater', anciensNoms: ['Africa-culture'], motsCles: 'centres culturels' },
    ],
  },
  {
    id: 'opafrica',
    module: 'Opafrica',
    cle: 'menu.categories.opportunites',
    to: '/actions',
    icone: 'rocket',
    icon: 'fa-solid fa-rocket',
    image: '/images/fiche-opportunite.jpg',
    items: [
      { id: 'afripulse', label: 'Afripulse', cle: 'menu.apps.afripulse', to: '/afripulse', icone: 'map-pin', icon: 'fa-solid fa-location-dot', motsCles: 'tourisme voyage visa pays territoires sites recettes agenda' },
      { id: 'afrozmarket', label: 'AfroZmarket', cle: 'menu.apps.afrozmarket', to: '/marche-africain', icone: 'building-store', icon: 'fa-solid fa-store', anciensNoms: ['Afromarket'], motsCles: 'marché ZLECAf annonces filières' },
      { id: 'sabbafrica', label: 'Sabbafrica', cle: 'menu.apps.sabbafrica', to: '/echanges-sabbatiques', icone: 'plane', icon: 'fa-solid fa-plane', motsCles: 'échanges sabbatiques volontariat' },
      { id: 'diapertise', label: 'Diapertise', cle: 'menu.apps.diapertise', to: '/experts', icone: 'briefcase', icon: 'fa-solid fa-user-tie', motsCles: 'experts diaspora expertise' },
    ],
  },
  {
    id: 'novagouv',
    module: 'Novagouv',
    cle: 'menu.categories.gouvernance',
    to: '/universite/gouvernance',
    icone: 'building-community',
    icon: 'fa-solid fa-landmark',
    image: '/images/bonne_gouvernance.png',
    items: [
      { id: 'factcheck', label: 'Factcheck', cle: 'menu.apps.factcheck', to: '/universite/gouvernance/factcheck', icone: 'shield-check', icon: 'fa-solid fa-scale-balanced', motsCles: 'fact check désinformation vérification' },
      { id: 'ideaforces', label: 'Ideaforces', cle: 'menu.apps.ideaforces', to: '/universite/gouvernance/ideaforces', icone: 'message-bolt', icon: 'fa-solid fa-lightbulb', motsCles: 'idées citoyennes' },
      { id: 'goodways', label: 'Goodways', cle: 'menu.apps.goodways', to: '/universite/gouvernance/goodways', icone: 'thumb-up', icon: 'fa-solid fa-thumbs-up', anciensNoms: ['Goodhabits', 'BadGoodhabits'], motsCles: 'bonnes pratiques' },
    ],
  },
  {
    id: 'mindshiftlab',
    module: 'Mindshiftlab',
    cle: 'menu.categories.savoirs',
    to: '/mindshiftlab',
    icone: 'school',
    icon: 'fa-solid fa-graduation-cap',
    image: '/images/education.png',
    items: [
      { id: 'africalive', label: 'Africalive', cle: 'menu.apps.africalive', to: '/evenements/liste', icone: 'live-photo', icon: 'fa-solid fa-calendar-days', motsCles: 'événements direct forums' },
      { id: 'humantech', label: 'Humantech', cle: 'menu.apps.humantech', to: '/bibliotheque/humaine', icone: 'users-group', icon: 'fa-solid fa-chalkboard-user', motsCles: 'bibliothèque humaine' },
      { id: 'librafrica', label: 'Librafrica', cle: 'menu.apps.librafrica', to: '/bibliotheque/numerique', icone: 'books', icon: 'fa-solid fa-book', motsCles: 'bibliothèque numérique livres' },
      { id: 'muniversa', label: 'Muniversa', cle: 'menu.apps.muniversa', to: '/universite', icone: 'school', icon: 'fa-solid fa-graduation-cap', motsCles: 'université formations facultés MOOC' },
    ],
  },
  {
    id: 'africanphonie',
    module: 'Africanphonie',
    cle: 'menu.categories.initiatives',
    to: '/initiatives',
    icone: 'bulb',
    icon: 'fa-solid fa-lightbulb',
    items: [
      { id: 'africans_international', label: 'Africans International', cle: 'menu.apps.africans_international', to: '/africantives', icone: 'world', icon: 'fa-solid fa-globe', anciensNoms: ['Africantives'], motsCles: 'innovations entrepreneuriat' },
      { id: 'dix_projets', label: '10 projets Africans World', cle: 'menu.apps.dix_projets', to: '/africanphonie', icone: 'trophy', icon: 'fa-solid fa-trophy', motsCles: 'dix projets phares Africanphonie' },
    ],
  },
  {
    id: 'africamood',
    module: 'Africamood',
    cle: 'menu.categories.medias',
    to: '/medias',
    icone: 'broadcast',
    icon: 'fa-solid fa-tower-broadcast',
    image: '/images/banners/radio-home.jpg',
    items: [
      { id: 'vidafrica', label: 'Vidafrica', cle: 'menu.apps.vidafrica', to: '/vidafrica', icone: 'movie', icon: 'fa-solid fa-video', motsCles: 'vidéos musique sous-titres' },
      { id: 'tele', label: 'Africans Télé', cle: 'menu.apps.tele', to: '/medias/tele', icone: 'device-tv', icon: 'fa-solid fa-tv', anciensNoms: ['Télé'], motsCles: 'télévision chaînes' },
      { id: 'radio', label: 'Africans Radio', cle: 'menu.apps.radio', to: '/medias/radios', icone: 'radio', icon: 'fa-solid fa-radio', anciensNoms: ['Radio'], motsCles: 'stations radios' },
    ],
  },
]

/** Pages d'une application qui ne vivent pas sous son adresse d'entrée. */
const RATTACHEMENTS: Array<{ prefixe: string, app: string }> = [
  { prefixe: '/evenements', app: 'africalive' },
  { prefixe: '/devenir-expert', app: 'diapertise' },
  { prefixe: '/medias/chaines', app: 'tele' },
  { prefixe: '/medias/emissions-tele', app: 'tele' },
  { prefixe: '/medias/programmes-tele', app: 'tele' },
  { prefixe: '/medias/stations', app: 'radio' },
  { prefixe: '/medias/emissions-radio', app: 'radio' },
  { prefixe: '/medias/programmes-radio', app: 'radio' },
]

const CIBLES = MODULES_AFRICANS.flatMap(categorie => [
  { prefixe: categorie.to, categorie, app: null as SousModuleAfricans | null },
  ...categorie.items.map(app => ({ prefixe: app.to, categorie, app })),
  ...RATTACHEMENTS.flatMap((r) => {
    const app = categorie.items.find(a => a.id === r.app)
    return app ? [{ prefixe: r.prefixe, categorie, app }] : []
  }),
])

/**
 * Catégorie et application auxquelles appartient un chemin. La cible la plus
 * LONGUE l'emporte : `/universite/gouvernance` (Novagouv) vit à l'intérieur de
 * `/universite` (Muniversa), un simple préfixe allumerait les deux.
 */
export function situerDansLeMenu(chemin: string) {
  let gagnante: (typeof CIBLES)[number] | undefined
  for (const cible of CIBLES) {
    const correspond = chemin === cible.prefixe || chemin.startsWith(`${cible.prefixe}/`)
    if (correspond && cible.prefixe.length > (gagnante?.prefixe.length ?? 0)) gagnante = cible
  }
  return { categorie: gagnante?.categorie ?? null, app: gagnante?.app ?? null }
}
