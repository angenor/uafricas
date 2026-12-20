/**
 * Photos des filières d'AfroZmarket : médiathèque libre sous
 * `public/medias-afrozmarket/` (Wikimedia Commons, crédits dans LICENCES.md).
 * Une filière sans photo n'a pas d'entrée : sa page montre son pictogramme.
 */
import catalogue from '~~/public/medias-afrozmarket/catalogue.json'

export interface PhotoFiliere {
  slug: string
  fichier: string
  sujet_fr: string
  pays_iso2: string
  auteur: string
  licence: string
  url_source: string
}

const PHOTOS: Record<string, PhotoFiliere> = Object.fromEntries(
  (catalogue as PhotoFiliere[]).map(p => [p.slug, p]),
)

export const photoFiliere = (slug: string): (PhotoFiliere & { url: string }) | null => {
  const p = PHOTOS[slug]
  return p ? { ...p, url: `/medias-afrozmarket/${p.fichier}` } : null
}

export const SLUGS_ILLUSTRES = Object.keys(PHOTOS)
