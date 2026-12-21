/**
 * AfroLang, étape 2 : le tour de parole en salle (migration 79,
 * `handlers/afrolang_parole.rs`).
 *
 * L'état vit sur le serveur. Un paquet LiveKit `moderation.parole` dit seulement
 * « l'état a changé » : on le relit alors, et toutes les 20 s par sécurité (un
 * paquet peut se perdre). On ne croit jamais le contenu du paquet.
 */
import type { Room } from 'livekit-client'
import { useUserStore } from '~/stores/user'

interface ApiResponse<T> {
  success: boolean
  data: T | null
  error: string | null
}

export interface PersonneParole {
  utilisateur_id: string
  nom: string
  depuis: number
}

export interface EtatParole {
  parole_a: PersonneParole | null
  demandes: PersonneParole[]
}

const RELECTURE_MS = 20_000
/** Erreur sans message du serveur : le composant la dit avec `commun.etats.erreur_generique`. */
export const ERREUR_GENERIQUE = 'generique'

export const useTourParole = (sessionId: () => string, room: () => Room | null) => {
  const apiBase = useRuntimeConfig().public.apiBaseUrl as string
  const userStore = useUserStore()
  const etat = ref<EtatParole>({ parole_a: null, demandes: [] })
  const erreur = ref('')
  const occupe = ref(false)

  const moi = computed(() => userStore.user?.id ?? '')
  const jeParle = computed(() => etat.value.parole_a?.utilisateur_id === moi.value)
  const jaiDemande = computed(() => etat.value.demandes.some((d) => d.utilisateur_id === moi.value))

  const appeler = async (chemin: string, options: Record<string, unknown> = {}) => {
    const r = await $fetch<ApiResponse<EtatParole>>(
      `${apiBase}/api/afrolang/sessions/${sessionId()}/parole${chemin}`,
      { ...options, headers: userStore.accessToken ? { Authorization: `Bearer ${userStore.accessToken}` } : {} },
    )
    if (r.data) etat.value = r.data
  }

  const relire = async () => {
    try { await appeler('') } catch { /* la salle se reconnecte : on relira */ }
  }

  const agir = async (chemin: string, options: Record<string, unknown>) => {
    if (occupe.value) return
    occupe.value = true
    erreur.value = ''
    try { await appeler(chemin, options) }
    catch (e) {
      const brut = (e as { data?: { error?: string } })?.data?.error
      erreur.value = brut?.replace(/^(Conflit|Validation|Acces interdit|Non trouve|Non autorise|Limite atteinte|Erreur base de donnees)\s*:\s*/, '') || ERREUR_GENERIQUE
    }
    finally { occupe.value = false }
  }

  const demander = () => agir('/demande', { method: 'POST' })
  const retirer = () => agir('/demande', { method: 'DELETE' })
  const donner = (id: string) => agir('/donner', { method: 'POST', body: { utilisateur_id: id } })
  const refuser = (id: string) => agir('/refuser', { method: 'POST', body: { utilisateur_id: id } })
  const rendre = () => agir('/rendre', { method: 'POST' })

  const decodeur = new TextDecoder()
  const surPaquet = (payload: Uint8Array) => {
    try {
      const d = JSON.parse(decodeur.decode(payload)) as { type?: string, subtype?: string }
      if (d.type === 'moderation' && d.subtype === 'parole') void relire()
    }
    catch { /* paquet d'un autre usage */ }
  }

  let minuterie: ReturnType<typeof setInterval> | null = null
  let salleSuivie: Room | null = null
  const suivre = (r: Room | null) => {
    if (salleSuivie) salleSuivie.off('dataReceived', surPaquet)
    salleSuivie = r
    if (r) { r.on('dataReceived', surPaquet); void relire() }
  }

  onMounted(() => {
    suivre(room())
    minuterie = setInterval(() => { if (!document.hidden) void relire() }, RELECTURE_MS)
  })
  watch(room, suivre)
  onBeforeUnmount(() => {
    if (minuterie) clearInterval(minuterie)
    suivre(null)
  })

  return { etat, erreur, occupe, jeParle, jaiDemande, demander, retirer, donner, refuser, rendre }
}
