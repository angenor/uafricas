import type { CleFileAdmin } from '~/utils/navigationAdmin'
import { FILES_ADMIN } from '~/utils/navigationAdmin'
import { useUserStore } from '~/stores/user'

export interface FileATraiter {
  cle: CleFileAdmin
  nombre: number
  plus_ancien: string | null
}

/** Relecture au plus toutes les 30 s, même si l'on change d'écran sans cesse. */
const DELAI_MIN_MS = 30_000

/**
 * Compteurs des files de modération, partagés par le menu, la page
 * « À traiter » et le tableau de bord (un seul appel pour les trois).
 * Relus au changement d'écran — on vient souvent de traiter un élément — et
 * après une action par `rafraichir(true)`.
 */
export const useAdminATraiter = () => {
  const { adminFetch } = useAdmin()
  const userStore = useUserStore()
  const files = useState<FileATraiter[]>('admin-a-traiter', () => [])
  const chargeA = useState<number>('admin-a-traiter-date', () => 0)
  const erreur = useState<boolean>('admin-a-traiter-erreur', () => false)
  // Vrai après la première RÉPONSE, pas au départ de la requête : sinon le
  // client, qui la lance avant d'hydrater, rendrait autre chose que le serveur.
  const lu = useState<boolean>('admin-a-traiter-lu', () => false)

  const rafraichir = async (forcer = false) => {
    if (import.meta.server) return
    // Jeton pas encore rafraîchi au premier rendu : le gabarit relance la
    // lecture dès qu'il arrive.
    if (!userStore.accessToken) return
    if (!forcer && Date.now() - chargeA.value < DELAI_MIN_MS) return
    chargeA.value = Date.now()
    try {
      const rep = await adminFetch<{ data: FileATraiter[] }>('/api/admin/a-traiter')
      files.value = rep.data ?? []
      erreur.value = false
      lu.value = true
    } catch {
      erreur.value = true
    }
  }

  const parCle = computed(() => new Map(files.value.map(f => [f.cle, f])))
  const nombre = (cle?: CleFileAdmin) => (cle ? parCle.value.get(cle)?.nombre ?? 0 : 0)
  const total = computed(() => files.value.reduce((s, f) => s + f.nombre, 0))

  /** Les files non vides, dans l'ordre du menu, avec leur entrée. */
  const enAttente = computed(() =>
    FILES_ADMIN
      .map(entree => ({ entree, file: parCle.value.get(entree.file) }))
      .filter((x): x is { entree: typeof x.entree; file: FileATraiter } => !!x.file && x.file.nombre > 0),
  )

  /** Le plus ancien élément, toutes files confondues. */
  const plusAncien = computed(() => {
    const dates = enAttente.value.map(x => x.file.plus_ancien).filter((d): d is string => !!d)
    return dates.length ? dates.sort()[0]! : null
  })

  return { files, erreur, rafraichir, nombre, total, enAttente, plusAncien, charge: computed(() => lu.value) }
}

/** « depuis 4 jours », « depuis 3 h », « depuis quelques minutes ». */
export function ageAttente(iso: string | null, maintenant = Date.now()): string {
  if (!iso) return ''
  const ms = maintenant - new Date(iso).getTime()
  const heures = Math.floor(ms / 3_600_000)
  if (heures < 1) return 'depuis quelques minutes'
  if (heures < 24) return `depuis ${heures} h`
  const jours = Math.floor(heures / 24)
  return jours === 1 ? 'depuis 1 jour' : `depuis ${jours} jours`
}
