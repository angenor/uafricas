import { entreePourChemin, libelleSegment } from '~/utils/navigationAdmin'

export interface MaillonAriane {
  libelle: string
  vers?: string
}

/**
 * Fil d'Ariane du back-office, tiré de la navigation (`utils/navigationAdmin`) :
 * Espace › Entrée du menu › ce qui suit dans l'adresse. Une fiche nomme son
 * objet par `definirTitreAdmin('Anansi et…')`, sinon le maillon dit « Fiche ».
 * Le titre est rangé avec l'adresse de la page qui l'a posé : il ne vaut que
 * pour elle, quel que soit l'ordre de montage et de démontage des pages.
 */
const useTitresAdmin = () => useState<{ chemin: string; titre: string } | null>('admin-titre-page', () => null)

export const definirTitreAdmin = (titre: MaybeRefOrGetter<string | null | undefined>) => {
  const etat = useTitresAdmin()
  const chemin = useRoute().path
  watchEffect(() => {
    const t = toValue(titre)
    etat.value = t ? { chemin, titre: t } : null
  })
}

export const useAdminFilAriane = () => {
  const route = useRoute()
  const titres = useTitresAdmin()
  const titre = computed(() => (titres.value?.chemin === route.path ? titres.value.titre : null))

  return computed<MaillonAriane[]>(() => {
    const chemin = route.path.replace(/\/+$/, '')
    if (chemin === '/admin') return [{ libelle: 'Accueil' }]
    if (chemin === '/admin/a-traiter') return [{ libelle: 'À traiter' }]

    const entree = entreePourChemin(chemin)
    if (!entree) {
      const dernier = chemin.split('/').pop() ?? ''
      return [{ libelle: titre.value ?? libelleSegment(dernier) }]
    }

    const maillons: MaillonAriane[] = [
      { libelle: entree.espace.libelle },
      { libelle: entree.libelle, vers: entree.route },
    ]
    const reste = chemin.slice(entree.route.length).split('/').filter(Boolean)
    reste.forEach((segment, i) => {
      const dernier = i === reste.length - 1
      // Le titre posé par la page nomme le premier identifiant de l'adresse :
      // « Contes › Anansi… › Modifier », pas « Contes › Fiche › Modifier ».
      const libelle = libelleSegment(segment)
      const nomme = libelle === 'Fiche' && titre.value ? titre.value : libelle
      const vers = dernier ? undefined : `${entree.route}/${reste.slice(0, i + 1).join('/')}`
      maillons.push({ libelle: nomme, vers })
    })
    if (!reste.length && titre.value && titre.value !== entree.libelle) maillons.push({ libelle: titre.value })
    // Le dernier maillon n'est jamais un lien : c'est la page où l'on est.
    const fin = maillons[maillons.length - 1]
    if (fin) fin.vers = undefined
    return maillons
  })
}
