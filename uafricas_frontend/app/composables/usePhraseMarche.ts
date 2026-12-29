import { CODES } from '~/marche/calculs'
import { comprendre, filiereRepond, plat } from '~/marche/comprendre'

/**
 * Un besoin écrit en une phrase, compris sur l'appareil, puis mené à la bonne
 * page d'AfroZmarket. Court et sans verbe, c'est une recherche de pays ou de
 * produit. Sert à l'accueil du marché et à celui d'AfricanS.
 */
export const usePhraseMarche = () => {
  const { x, atlas, charger, nom, nomFiliere } = useMarche()
  const mien = useMonPays()
  const R = '/marche-africain'
  const texte = ref('')
  const besoin = computed(() => comprendre(texte.value, atlas.value?.filieres ?? []))
  const court = computed(() => !besoin.value.sens && texte.value.trim().split(/\s+/).length < 4)
  const commence = (n: string, z: string) => plat(n).startsWith(z) || plat(n).split(/[ ,'’()-]+/).some(m => m.startsWith(z))
  const suggestions = computed(() => {
    const z = plat(texte.value)
    if (!z || !court.value || !atlas.value) return []
    return [
      ...CODES.filter(c => commence(nom(c), z)).map(c => ({ vers: `${R}/zlecaf/${c}`, pays: c, filiere: '', n: nom(c) })),
      ...atlas.value.filieres.filter(f => commence(nomFiliere(f.slug), z) || (z.length > 2 && filiereRepond(f, z))).map(f => ({ vers: `${R}/filieres/${f.slug}`, pays: '', filiere: f.slug, n: nomFiliere(f.slug) })),
    ].slice(0, 7)
  })
  const compris = computed(() => {
    const b = besoin.value
    if (court.value || !texte.value.trim()) return []
    return [b.sens && x(`sens.${b.sens}`), b.quantite, (b.f || b.autre) && nomFiliere(b.f, b.autre), b.a && x('phrase.de', { pays: nom(b.a) }), b.b && x('phrase.vers', { pays: nom(b.b) }), b.ville].filter(Boolean) as string[]
  })
  /** Mène à la bonne page, ou rend le mot à afficher quand rien n'est compris. */
  const envoyer = async (): Promise<string> => {
    if (!texte.value.trim()) return x('phrase.vide')
    await charger()
    if (court.value) {
      const s = suggestions.value[0]
      if (!s) return x('phrase.rien')
      await navigateTo(s.vers)
      return ''
    }
    const b = besoin.value
    if (['investit', 'troc', 'don'].includes(b.sens)) {
      await navigateTo({ path: `${R}/publier`, query: { genre: b.sens, produit: b.f || b.autre || undefined, de: b.a || undefined, vers: b.b || undefined, quantite: b.quantite || undefined, ville: b.ville || undefined } })
      return ''
    }
    const achete = b.sens === 'cherche'
    if (b.a && b.b) {
      await navigateTo({ path: `${R}/route/${b.a}-${b.b}`, query: { produit: b.f || b.autre || undefined, sens: achete ? 'acheter' : undefined } })
      return ''
    }
    if (!b.f && !b.a && !b.b && !b.autre) return x('phrase.rien')
    const chezMoi = achete ? b.b : b.a
    if (chezMoi) mien.value = chezMoi
    await navigateTo({ path: `${R}/guichet`, query: { sens: achete ? 'acheter' : 'vendre', filiere: b.f || undefined, de: b.a || undefined, vers: b.b || undefined } })
    return ''
  }
  return { texte, besoin, suggestions, compris, envoyer, charger }
}
