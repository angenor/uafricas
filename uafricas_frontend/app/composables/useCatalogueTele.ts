/**
 * Catalogue des chaînes télé, chargé par pages successives selon des filtres.
 *
 * Partagé par la vitrine `/medias/tele` et ses quatre pages dédiées
 * (International, Thématiques, Territoires, En direct) : chacune ne fait que
 * fixer ses filtres, le chargement, la pagination et le départage des réponses
 * concurrentes vivent ici une seule fois.
 */
import type { TeleSection, TeleSectionsFiltres } from '~/composables/useTelevision'
import type { RoleDetenteur } from '~/composables/useMediaDetention'

export type FiltresCatalogueTele = Pick<TeleSectionsFiltres, 'origine' | 'territoire' | 'en_direct' | 'thematiques'>

export const useCatalogueTele = (filtres: () => FiltresCatalogueTele, parPage = 6) => {
  const { listerSections } = useTelevision()
  const { mesSupports } = useMediaDetention()
  const userStore = useUserStore()

  const sections = ref<TeleSection[]>([])
  const page = ref(1)
  const totalPages = ref(1)
  const total = ref(0)
  const chargement = ref(false)
  /** Faux tant que la première page n'est pas revenue : distingue « rien à
   *  afficher » de « pas encore chargé ». */
  const charge = ref(false)

  /**
   * Rôle du visiteur sur les chaînes qu'il détient, indexé par chaîne : un
   * seul appel, plutôt qu'une interrogation par section. Il laisse
   * `SectionChaine` révéler « Gérer ma chaîne » aux seuls détenteurs, le
   * serveur restant seul juge des droits réels (`garde_detenteur`).
   */
  const rolesParChaine = ref<Record<string, RoleDetenteur>>({})

  const chargerMesChaines = async () => {
    if (!userStore.accessToken) return
    const supports = await mesSupports()
    rolesParChaine.value = Object.fromEntries(
      supports
        .filter(s => s.type_support === 'chaine_tv')
        .map(s => [s.support_id, s.role]),
    )
  }

  /**
   * Départage les réponses concurrentes : changer deux fois de filtre coup sur
   * coup lance deux requêtes, et la première à revenir n'est pas forcément
   * celle qui décrit l'état courant des filtres.
   */
  let jeton = 0

  const chargerPage = async (numero: number, forcer = false) => {
    // Le défilement infini n'empile pas les pages ; un changement de filtre,
    // lui, doit passer même si une page est encore en vol.
    if (chargement.value && !forcer) return
    const courant = ++jeton
    chargement.value = true
    const resultat = await listerSections({ ...filtres(), page: numero, par_page: parPage })
    if (courant !== jeton) return

    if (resultat) {
      sections.value = numero === 1 ? resultat.sections : [...sections.value, ...resultat.sections]
      totalPages.value = resultat.totalPages
      total.value = resultat.total
      page.value = resultat.page
    }
    chargement.value = false
    charge.value = true
  }

  const encore = computed(() => page.value < totalPages.value)

  const recharger = () => chargerPage(1, true)

  /** Tout changement de filtre relance la liste depuis la première page. */
  watch(() => JSON.stringify(filtres()), () => { recharger() })

  onMounted(() => {
    recharger()
    // Sans incidence sur l'affichage : la liste n'attend pas cette réponse.
    chargerMesChaines()
  })

  return {
    sections,
    total,
    chargement,
    charge,
    encore,
    rolesParChaine,
    suivante: () => chargerPage(page.value + 1),
    recharger,
  }
}

/**
 * Sélection d'une page dédiée, tenue dans l'URL (`?choix=id1,id2`) : la page
 * filtrée se partage et se met en favori, et le bouton Précédent du
 * navigateur défait le dernier choix.
 *
 * Liste séparée par des virgules, comme le paramètre `thematique` de l'API.
 */
export const useSelectionDansUrl = (cle = 'choix') => {
  const route = useRoute()
  const router = useRouter()

  return computed<string[]>({
    get: () => {
      const brut = route.query[cle]
      const valeur = Array.isArray(brut) ? brut[0] : brut
      return valeur ? valeur.split(',').filter(Boolean) : []
    },
    set: (valeur) => {
      const query = { ...route.query }
      if (valeur.length) query[cle] = valeur.join(',')
      else delete query[cle]
      router.replace({ query })
    },
  })
}
