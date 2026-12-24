/**
 * Afrofactcheck : thèmes, photos et règles d'affichage de la maquette v1
 * (`Bouillons/afrofactcheck-v1`). La base ne garde que la CLÉ d'une photo ;
 * son texte, son lieu et son crédit sont ici.
 */
import type { Sujet, Verite } from '~/composables/useAfrofactcheck'

export type JeuPartie = 'pagne' | 'mot' | 'perles'
export type Jeu = JeuPartie | 'vote'
export type Facon = Jeu | 'arguments'
export const JEUX: Jeu[] = ['pagne', 'mot', 'perles', 'vote']
export const FACONS: Facon[] = ['vote', 'pagne', 'mot', 'perles', 'arguments']

const DOSSIER = '/afrofactcheck'
export const dessin = (nom: string) => `${DOSSIER}/dessins/${nom}.svg`
/** Icône d'un jeu, dessin de la maquette. */
export const iconeJeu = (jeu: Facon) => dessin(`i-${jeu === 'perles' ? 'logo' : jeu}`)

/** `cle` = valeur en base ; `texte` = clé i18n `factcheck.themes.<texte>`. */
export const THEMES_FACTCHECK = [
  { cle: 'Histoire', texte: 'histoire', photo: 'lalibela' },
  { cle: 'Sciences', texte: 'sciences', photo: 'richat' },
  { cle: 'Éducation', texte: 'education', photo: 'manuscrit' },
  { cle: 'Santé', texte: 'sante', photo: 'table' },
  { cle: 'Climat', texte: 'climat', photo: 'cap' },
  { cle: 'Économie', texte: 'economie', photo: 'faidherbe' },
  { cle: 'Gouvernance', texte: 'gouvernance', photo: 'nil' },
  { cle: 'Cultures', texte: 'cultures', photo: 'stone' },
  { cle: 'Métiers', texte: 'metiers', photo: 'jesus' },
  { cle: 'Découvertes', texte: 'decouvertes', photo: 'gizeh' },
  { cle: 'Inventeurs', texte: 'inventeurs', photo: 'nyira' },
  { cle: 'Préjugés', texte: 'prejuges', photo: 'kili' },
] as const

export const cleTheme = (theme: string | null | undefined) =>
  `factcheck.themes.${THEMES_FACTCHECK.find(t => t.cle === theme)?.texte ?? 'tout'}`

type Bilingue = [fr: string, en: string]
interface FichePhoto {
  alt: Bilingue
  lieu: Bilingue
  /** Ce que la photo montre vraiment, quand le lieu en dirait trop avant la réponse. */
  vrai?: Bilingue
  credit: string
  pays: string
}

const PHOTOS: Record<string, FichePhoto> = {
  gizeh: { pays: 'eg', credit: 'Ricardo Liberato, CC BY-SA 2.0', alt: ['Les pyramides de Gizeh dans le désert', 'The pyramids of Giza in the desert'], lieu: ['Gizeh, Égypte', 'Giza, Egypt'] },
  meroe: { pays: 'sd', credit: 'Laurent de Walick, CC BY 2.0', alt: ['Deux pyramides de Méroé parmi les dunes', 'Two Meroe pyramids among the dunes'], lieu: ['Méroé, Soudan', 'Meroe, Sudan'] },
  cap: { pays: 'za', credit: 'Satdeep Gill, CC BY-SA 4.0', alt: ['L’océan au cap de Bonne-Espérance', 'The ocean at the Cape of Good Hope'], lieu: ['Cap de Bonne-Espérance, Afrique du Sud', 'Cape of Good Hope, South Africa'] },
  table: { pays: 'za', credit: 'Dietmar Rabich, CC BY-SA 4.0', alt: ['La montagne de la Table au-dessus de la mer', 'Table Mountain above the sea'], lieu: ['Le Cap, Afrique du Sud', 'Cape Town, South Africa'] },
  blyde: { pays: 'za', credit: 'Claidheamhmor, CC BY-SA 4.0', alt: ['Un canyon sous un grand ciel', 'A canyon under a wide sky'], lieu: ['Le ciel d’Afrique du Sud', 'The sky of South Africa'], vrai: ['Afrique du Sud', 'South Africa'] },
  fes: { pays: 'ma', credit: 'Jerzystrzelecki, CC BY 3.0', alt: ['Les toits de la médina de Fès', 'The rooftops of the Fez medina'], lieu: ['Une vieille ville savante', 'An old city of learning'], vrai: ['Fès, Maroc', 'Fez, Morocco'] },
  faidherbe: { pays: 'sn', credit: 'Manu25, CC BY-SA 4.0', alt: ['Un long pont de fer sur le fleuve Sénégal', 'A long iron bridge over the Senegal River'], lieu: ['Saint-Louis, Sénégal', 'Saint-Louis, Senegal'] },
  jesus: { pays: 'ke', credit: 'Mutisya Maingi, CC BY-SA 4.0', alt: ['Le fort Jésus et ses marchands', 'Fort Jesus and its traders'], lieu: ['Mombasa, Kenya', 'Mombasa, Kenya'] },
  volcans: { pays: 'rw', credit: 'Dave Proffer, CC BY 2.0', alt: ['Des volcans au-dessus des arbres', 'Volcanoes above the trees'], lieu: ['Quelque part en Afrique', 'Somewhere in Africa'], vrai: ['Parc des Volcans, Rwanda', 'Volcanoes National Park, Rwanda'] },
  goree: { pays: 'sn', credit: 'Fawaz.tairou, CC BY-SA 4.0', alt: ['L’île de Gorée au loin sur la mer', 'Gorée Island far out at sea'], lieu: ['Île de Gorée, Sénégal', 'Gorée Island, Senegal'] },
  mara: { pays: 'ke', credit: 'Volodymyr Burdiak, CC BY-SA 4.0', alt: ['Trois zèbres dans les herbes hautes', 'Three zebras in tall grass'], lieu: ['Masai Mara, Kenya', 'Maasai Mara, Kenya'] },
  stone: { pays: 'tz', credit: 'Diego Delso, CC BY-SA 4.0', alt: ['Des bateaux devant le front de mer de Stone Town', 'Boats off the Stone Town waterfront'], lieu: ['Zanzibar, Tanzanie', 'Zanzibar, Tanzania'] },
  kahuzi: { pays: 'cd', credit: 'Forest Service, USDA, domaine public', alt: ['Une cascade dans une immense forêt', 'A waterfall in a vast forest'], lieu: ['Kahuzi-Biega, RD Congo', 'Kahuzi-Biega, DR Congo'] },
  osun: { pays: 'ng', credit: 'ExploreWithTunde, CC BY-SA 4.0', alt: ['Une rivière au milieu des arbres', 'A river among the trees'], lieu: ['Osun-Osogbo, Nigeria', 'Osun-Osogbo, Nigeria'] },
  ghardaia: { pays: 'dz', credit: 'Bernard Gagnon, CC BY 4.0', alt: ['Une rue commerçante de Ghardaïa', 'A shopping street in Ghardaïa'], lieu: ['Ghardaïa, Algérie', 'Ghardaïa, Algeria'] },
  fogo: { pays: 'cv', credit: 'Cayambe, CC BY-SA 3.0', alt: ['Le volcan Pico do Fogo', 'The Pico do Fogo volcano'], lieu: ['Pico do Fogo, Cabo Verde', 'Pico do Fogo, Cabo Verde'] },
  nyira: { pays: 'cd', credit: 'Cai Tjeenk Willink, CC BY-SA 3.0', alt: ['Le lac de lave du Nyiragongo', 'The Nyiragongo lava lake'], lieu: ['Nyiragongo, RD Congo', 'Nyiragongo, DR Congo'] },
  matobo: { pays: 'zw', credit: 'Susan Adams, CC BY-SA 2.0', alt: ['Des rochers empilés par la nature', 'Boulders stacked by nature'], lieu: ['Collines de Matobo, Zimbabwe', 'Matobo Hills, Zimbabwe'] },
  zimbabwe: { pays: 'zw', credit: 'Janice Bell, CC BY-SA 4.0', alt: ['Le Grand Enclos de pierre, vu du ciel', 'The stone Great Enclosure from above'], lieu: ['Grand Zimbabwe', 'Great Zimbabwe'] },
  kili: { pays: 'tz', credit: 'Sergey Pesterev, CC BY-SA 4.0', alt: ['Le Kilimandjaro enneigé au-dessus de la savane', 'Snow-capped Kilimanjaro above the savanna'], lieu: ['Vu depuis Amboseli, Kenya', 'Seen from Amboseli, Kenya'], vrai: ['Kilimandjaro, Tanzanie', 'Kilimanjaro, Tanzania'] },
  tombouctou: { pays: 'ml', credit: 'upyernoz, CC BY 2.0', alt: ['La mosquée Djinguereber, en terre', 'The earthen Djinguereber mosque'], lieu: ['Tombouctou, Mali', 'Timbuktu, Mali'] },
  manuscrit: { pays: 'ml', credit: 'Elias Altmimi, domaine public', alt: ['Deux pages de manuscrit avec des cercles d’astronomie', 'Two manuscript pages with astronomical circles'], lieu: ['Manuscrit de Tombouctou, Mali', 'Timbuktu manuscript, Mali'] },
  chinguetti: { pays: 'mr', credit: 'Radosław Botev, CC BY 3.0 PL', alt: ['Des dunes et quelques palmiers', 'Dunes and a few palm trees'], lieu: ['Chinguetti, Mauritanie', 'Chinguetti, Mauritania'] },
  ounianga: { pays: 'td', credit: 'Jacques Taberlet, CC BY-SA 3.0', alt: ['Un lac bleu et des palmiers entre les sables', 'A blue lake and palm trees between the sands'], lieu: ['Lacs d’Ounianga, Tchad', 'Lakes of Ounianga, Chad'] },
  richat: { pays: 'mr', credit: 'NASA, domaine public', alt: ['La structure de Richat vue de l’espace', 'The Richat Structure seen from space'], lieu: ['L’Afrique vue de l’espace', 'Africa seen from space'], vrai: ['Structure de Richat, Mauritanie', 'Richat Structure, Mauritania'] },
  simbel: { pays: 'eg', credit: 'Diego Delso, CC BY-SA 4.0', alt: ['Les quatre colosses d’Abou Simbel', 'The four colossi of Abu Simbel'], lieu: ['Abou Simbel, Égypte', 'Abu Simbel, Egypt'] },
  nil: { pays: 'bi', credit: 'Kibengado, CC BY-SA 4.0', alt: ['Une source aménagée au milieu de la forêt', 'A spring laid out in the forest'], lieu: ['Source du Nil, Rutovu, Burundi', 'Source of the Nile, Rutovu, Burundi'] },
  zuma: { pays: 'ng', credit: 'Hui Linbo, CC BY-SA 4.0', alt: ['Le rocher de Zuma au bord d’une route', 'Zuma Rock beside a road'], lieu: ['Zuma Rock, Nigeria', 'Zuma Rock, Nigeria'] },
  agadez: { pays: 'ne', credit: 'Vincent van Zeijst, CC BY-SA 4.0', alt: ['Agadez et son minaret de terre', 'Agadez and its earthen minaret'], lieu: ['Agadez, Niger', 'Agadez, Niger'] },
  victoria: { pays: 'zm', credit: 'Diego Delso, CC BY-SA 4.0', alt: ['Les chutes Victoria vues du ciel', 'Victoria Falls from above'], lieu: ['Chutes Victoria, Zambie', 'Victoria Falls, Zambia'] },
  lalibela: { pays: 'et', credit: 'Bernard Gagnon, CC BY-SA 3.0', alt: ['Une église en croix taillée dans la roche', 'A cross-shaped church cut into the rock'], lieu: ['Lalibela, Éthiopie', 'Lalibela, Ethiopia'] },
  simien: { pays: 'et', credit: 'Ondřej Žváček, CC BY 2.5', alt: ['Les falaises des monts Simien', 'The cliffs of the Simien Mountains'], lieu: ['Monts Simien, Éthiopie', 'Simien Mountains, Ethiopia'] },
}
const CLICHES = Object.keys(PHOTOS).filter(c => c !== 'goree')
/** Drapeaux dessinés en grand pour la maquette ; les autres viennent d'Afripulse. */
const GRANDS_DRAPEAUX = ['br', 'ca', 'co', 'cu', 'fr', 'ht']
/** Dessiné pour AfricanS aux proportions officielles. */
const DRAPEAU_US = `${DOSSIER}/photos/d-us.svg`
/** Ceux de la médiathèque du jeu, nets à toute taille. */
const DRAPEAUX_NETS = 'ao bf bi bj bw cd cf cg ci cm cv dj dz eg er et ga gh gm gn gq gw ke km lr ls ly ma mg ml mr mu mw mz na ne ng rw sc sd sl sn so ss st sz td tg tn tz ug za zm zw'.split(' ')

export const drapeauFactcheck = (iso: string) => `/afripulse/images/drapeaux/${iso}.webp`

export interface ImageFactcheck {
  src: string
  alt: string
  lieu: string
  /** « Photo : … » ou « Drapeau : … » se composent à l'affichage. */
  credit: string
  drapeau: boolean
}

function fiche(cle: string, langue: string, montrer: boolean): ImageFactcheck {
  const p = PHOTOS[cle]!
  const n = langue.startsWith('en') ? 1 : 0
  return { src: `${DOSSIER}/photos/${cle}.webp`, alt: p.alt[n], lieu: (montrer ? p.vrai ?? p.lieu : p.lieu)[n], credit: p.credit, drapeau: false }
}

/** Une photo par sa clé, hors d'un sujet (vignettes, bannières). */
export const photo = (cle: string, langue: string) => fiche(cle in PHOTOS ? cle : 'mara', langue, true)

/** La photo d'un pays, ou rien. */
export const photoDuPays = (iso: string, langue: string): ImageFactcheck | null => {
  const cle = CLICHES.find(c => PHOTOS[c]!.pays === iso)
  return cle ? fiche(cle, langue, true) : null
}

function grandDrapeau(iso: string, nomPays: (iso: string) => string): ImageFactcheck {
  const nom = nomPays(iso)
  return {
    src: iso === 'us' ? DRAPEAU_US : GRANDS_DRAPEAUX.includes(iso) ? `${DOSSIER}/photos/d-${iso}.webp` : DRAPEAUX_NETS.includes(iso) ? `/medias-jeu/drapeaux/${iso}.svg` : drapeauFactcheck(iso),
    alt: nom, lieu: nom, credit: iso === 'us' ? 'AfricanS' : DRAPEAUX_NETS.includes(iso) ? 'Wikimedia Commons' : 'flag-icons, licence MIT', drapeau: true,
  }
}

/** Rang stable tiré de l'identifiant : la même image à chaque affichage. */
const rangDe = (id: string) => Number.parseInt(id.replace(/\D/g, '').slice(0, 6) || '0', 10)

/**
 * L'image d'un sujet, avec la règle de repli de la maquette : une photo du pays
 * ou son drapeau, Gorée pour les Afrodescendants, un cliché d'Afrique sinon.
 * La photo de la réponse n'arrive qu'avec la vérité.
 */
export function imageDuSujet(s: Sujet, langue: string, nomPays: (iso: string) => string, verite?: Verite | null): ImageFactcheck {
  const cle = verite ? verite.photo ?? s.photo : s.photo
  if (cle?.startsWith('d-')) return grandDrapeau(cle.slice(2), nomPays)
  if (cle && cle in PHOTOS) return fiche(cle, langue, !!verite)
  const rang = rangDe(s.id)
  const iso = s.pays.length ? s.pays[rang % s.pays.length] : undefined
  if (!iso) return fiche(s.portee === 'afrodescendants' ? 'goree' : CLICHES[rang % CLICHES.length]!, langue, !!verite)
  const duPays = CLICHES.filter(c => PHOTOS[c]!.pays === iso)
  if (!duPays.length || rang % 3 === 0) return grandDrapeau(iso, nomPays)
  return fiche(duPays[rang % duPays.length]!, langue, !!verite)
}

/** « 9 sur 10 » se lit partout pareil : le seuil et le niveau viennent du serveur. */
export type Niveau = 'griot' | 'connaisseur' | 'voyageur'

/** Où habitent les Afrodescendants de la liste, hors d'Afrique. */
export const PAYS_DIASPORA = ['ht', 'br', 'us', 'co', 'ca', 'fr', 'gp', 'mq', 'gf', 'cu', 'jm', 'gb', 'do', 'tt', 've', 'mx']

/** Le nom d'un pays, d'Afrique ou d'ailleurs : `NOMS_PAYS_FR` ne couvre que le continent. */
const NOMS_MONDE_FR = new Intl.DisplayNames(['fr'], { type: 'region' })
export const nomPaysMonde = (iso: string, locale: string): string =>
  nomTerritoireLocalise(iso, locale, NOMS_PAYS_FR[iso] ?? (/^[a-z]{2}$/.test(iso) ? NOMS_MONDE_FR.of(iso.toUpperCase()) : iso))

/** « en Algérie », « au Bénin » : la préposition ne se devine pas en français. */
const PREPOSITIONS: Record<string, string> = Object.fromEntries((
  'za:en,dz:en,ao:en,bj:au,bw:au,bf:au,bi:au,cv:au,cm:au,cf:en,km:aux,cg:au,cd:en,ci:en,dj:à,eg:en,er:en,sz:en,et:en,ga:au,gm:en,gh:au,gn:en,gw:en,gq:en,ke:au,ls:au,lr:au,ly:en,mg:à,mw:au,ml:au,ma:au,mu:à,mr:en,mz:au,na:en,ne:au,ng:au,ug:en,rw:au,st:à,sn:au,sc:aux,sl:en,so:en,sd:au,ss:au,tz:en,td:au,tg:au,tn:en,zm:en,zw:au,eh:au,'
  + 'ht:en,br:au,us:aux,co:en,ca:au,fr:en,gp:en,mq:en,gf:en,cu:à,jm:en,gb:au,do:en,tt:à,ve:au,mx:au').split(',').map(l => l.split(':') as [string, string]))
export const auPays = (iso: string, nom: string, langue: string) =>
  langue.startsWith('fr') ? `${PREPOSITIONS[iso] ?? 'en'} ${nom}` : nom

/** Des phrases que l'on entend, pas encore vérifiées (maquette) : à lancer d'un geste. */
export const IDEES_FACTCHECK: { theme: string, pays: string | null, facon: Facon, afro?: boolean, phrase: string }[] = [
  { theme: 'Histoire', pays: 'ml', facon: 'pagne', phrase: 'Mansa Moussa était l’homme le plus riche de tous les temps.' },
  { theme: 'Climat', pays: null, facon: 'vote', phrase: 'Le Sahara avance chaque année.' },
  { theme: 'Économie', pays: null, facon: 'vote', phrase: 'Les pays africains commercent peu entre eux.' },
  { theme: 'Gouvernance', pays: null, facon: 'vote', phrase: 'Toutes les frontières africaines datent de la conférence de Berlin.' },
  { theme: 'Cultures', pays: 'ng', facon: 'vote', phrase: 'Nollywood tourne plus de films qu’Hollywood.' },
  { theme: 'Métiers', pays: 'ml', facon: 'perles', phrase: 'Le bogolan est teint avec de la boue.' },
  { theme: 'Santé', pays: 'cd', facon: 'mot', phrase: 'Le virus Ebola porte le nom d’un médecin.' },
  { theme: 'Préjugés', pays: null, facon: 'vote', phrase: 'Les Africains arrivent toujours en retard.' },
  { theme: 'Cultures', pays: null, facon: 'vote', afro: true, phrase: 'Le blues a des racines ouest-africaines.' },
]

export const URL_FACTCHECK = '/universite/gouvernance/factcheck'
