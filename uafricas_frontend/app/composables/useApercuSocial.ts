/**
 * Aperçu d'une page sur les réseaux sociaux (WhatsApp, Facebook, LinkedIn, X,
 * Telegram) : titre, description et image lus par leurs robots.
 *
 * Ces robots n'exécutent pas JavaScript : ils ne voient que le HTML rendu par
 * le serveur. La page doit donc charger son contenu par `useAsyncData` (ou
 * `await` au niveau du setup), jamais dans `onMounted`, sinon l'aperçu
 * retombe sur le logo générique posé par `nuxt.config.ts`.
 *
 * L'image est rendue ABSOLUE : Facebook et WhatsApp ignorent un chemin
 * relatif comme `/uploads/…`. L'URL de la page (`og:url`) est posée par
 * `app.vue`.
 */
export interface ApercuSocial {
  titre: string
  description?: string | null
  /** URL absolue ou chemin servi par le site (`/uploads/…`, `/medias-…`). */
  image?: string | null
  /** `article` pour un contenu daté ou rédigé ; `website` par défaut. */
  type?: 'website' | 'article' | 'profile' | 'video.other'
}

const LONGUEUR_DESCRIPTION = 200

/** Ramène un texte à une phrase d'aperçu : sans balises, espaces réduits, 200 caractères. */
export function resumerPourApercu(texte?: string | null): string {
  if (!texte) return ''
  const brut = texte.replace(/<[^>]*>/g, ' ').replace(/\s+/g, ' ').trim()
  if (brut.length <= LONGUEUR_DESCRIPTION) return brut
  const coupe = brut.slice(0, LONGUEUR_DESCRIPTION - 1)
  const dernierEspace = coupe.lastIndexOf(' ')
  return `${(dernierEspace > 120 ? coupe.slice(0, dernierEspace) : coupe).trimEnd()}…`
}

/** Rend une URL d'image absolue par rapport au site public. */
export function imageAbsolue(image: string | null | undefined, siteUrl: string): string | undefined {
  if (!image) return undefined
  try {
    const url = new URL(image, siteUrl.endsWith('/') ? siteUrl : `${siteUrl}/`)
    if (url.protocol !== 'https:' && url.protocol !== 'http:') return undefined
    // Facebook, WhatsApp et LinkedIn n'affichent pas le SVG : le logo le remplace.
    if (url.pathname.toLowerCase().endsWith('.svg')) return undefined
    return url.href
  }
  catch {
    return undefined
  }
}

export function useApercuSocial(source: () => ApercuSocial | null | undefined) {
  const { public: { siteUrl } } = useRuntimeConfig()
  const apercu = computed(() => source() ?? null)
  const titre = computed(() => apercu.value?.titre ? `${apercu.value.titre} | AfricanS` : undefined)
  const description = computed(() => resumerPourApercu(apercu.value?.description) || undefined)
  const image = computed(() => imageAbsolue(apercu.value?.image, String(siteUrl)))

  useSeoMeta({
    description: () => description.value,
    ogTitle: () => titre.value,
    ogDescription: () => description.value,
    ogType: () => (apercu.value ? apercu.value.type ?? 'website' : undefined),
    // Sans image propre, le logo de `nuxt.config.ts` reste en place.
    ogImage: () => image.value,
    // Les dimensions et le texte du logo ne décrivent pas l'image du contenu :
    // `null` retire les balises posées par `nuxt.config.ts`.
    ogImageWidth: () => (image.value ? null : undefined),
    ogImageHeight: () => (image.value ? null : undefined),
    ogImageAlt: () => (image.value ? apercu.value?.titre : undefined),
    twitterCard: 'summary_large_image',
    twitterTitle: () => titre.value,
    twitterDescription: () => description.value,
    twitterImage: () => image.value,
  })
}
