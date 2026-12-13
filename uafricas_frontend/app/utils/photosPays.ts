/**
 * Une photo de site par pays, tirée de la médiathèque libre du jeu
 * (`public/medias-jeu/sites`, crédits dans LICENCES.md). Sert d'illustration
 * aux pages qui parlent d'un pays (Journée d'un pays, Tour d'Afrique).
 * Générée depuis le dossier : un pays sans photo n'a pas d'entrée.
 */
export const PHOTO_SITE_PAR_PAYS: Record<string, string> = {
  ao: '/medias-jeu/sites/ao-chutes-kalandula.jpg',
  bf: '/medias-jeu/sites/bf-ruines-loropeni.jpg',
  bj: '/medias-jeu/sites/bj-palais-abomey.jpg',
  bw: '/medias-jeu/sites/bw-delta-okavango.jpg',
  cd: '/medias-jeu/sites/cd-rapides-fleuve-congo.jpg',
  ci: '/medias-jeu/sites/ci-basilique-yamoussoukro.jpg',
  cm: '/medias-jeu/sites/cm-mont-cameroun.jpg',
  cv: '/medias-jeu/sites/cv-pico-do-fogo.jpg',
  dz: '/medias-jeu/sites/dz-ghardaia.jpg',
  eg: '/medias-jeu/sites/eg-abou-simbel.jpg',
  er: '/medias-jeu/sites/er-asmara-fiat-tagliero.jpg',
  et: '/medias-jeu/sites/et-axoum.jpg',
  ga: '/medias-jeu/sites/ga-elephants-lope.jpg',
  gh: '/medias-jeu/sites/gh-cape-coast-castle.jpg',
  ke: '/medias-jeu/sites/ke-fort-jesus.jpg',
  ls: '/medias-jeu/sites/ls-chutes-maletsunyane.jpg',
  ly: '/medias-jeu/sites/ly-leptis-magna.jpg',
  ma: '/medias-jeu/sites/ma-ait-ben-haddou.jpg',
  mg: '/medias-jeu/sites/mg-allee-baobabs.jpg',
  ml: '/medias-jeu/sites/ml-mosquee-djenne.jpg',
  mr: '/medias-jeu/sites/mr-chinguetti.jpg',
  mu: '/medias-jeu/sites/mu-le-morne-brabant.jpg',
  mw: '/medias-jeu/sites/mw-lac-malawi.jpg',
  mz: '/medias-jeu/sites/mz-ilha-de-mocambique.jpg',
  na: '/medias-jeu/sites/na-sossusvlei.jpg',
  ne: '/medias-jeu/sites/ne-mosquee-agadez.jpg',
  ng: '/medias-jeu/sites/ng-zuma-rock.jpg',
  sc: '/medias-jeu/sites/sc-anse-source-d-argent.jpg',
  sd: '/medias-jeu/sites/sd-pyramides-meroe.jpg',
  sn: '/medias-jeu/sites/sn-ile-de-goree.jpg',
  tg: '/medias-jeu/sites/tg-koutammakou.jpg',
  tn: '/medias-jeu/sites/tn-amphitheatre-el-jem.jpg',
  tz: '/medias-jeu/sites/tz-kilimandjaro.jpg',
  ug: '/medias-jeu/sites/ug-bwindi-gorille.jpg',
  za: '/medias-jeu/sites/za-table-mountain.jpg',
  zm: '/medias-jeu/sites/zm-chutes-victoria.jpg',
  zw: '/medias-jeu/sites/zw-grand-zimbabwe.jpg',
}

/** Photo de site d'un pays (code ISO2, casse indifférente), ou `null`. */
export const photoSitePays = (iso: string | null | undefined): string | null =>
  (iso ? PHOTO_SITE_PAR_PAYS[iso.toLowerCase()] ?? null : null)
