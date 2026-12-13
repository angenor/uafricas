/**
 * Back-office du « direct » (feature 018) : programmation des Matchs en direct
 * (deux pays, ou deux créateurs qui les portent) et des Grand Quiz.
 * Les interfaces reprennent les DTO `MatchAdmin` et `QuizAdmin` de
 * `models/jeu_direct.rs`. Les listes de ces routes sont de simples tableaux.
 */
import type { ApiResponse } from '~/types/admin'

export type EtatDirect = 'brouillon' | 'publie' | 'annule'
export type FormatMatch = 'pays' | 'createurs'
/** `a` = pays A du match, `b` = pays B. */
export type CampMatch = 'a' | 'b'

export const LIBELLES_ETAT_DIRECT: Record<EtatDirect, string> = {
  brouillon: 'Brouillon',
  publie: 'Publié',
  annule: 'Annulé',
}

export const CLASSES_ETAT_DIRECT: Record<EtatDirect, string> = {
  brouillon: 'badge-ghost',
  publie: 'badge-success',
  annule: 'badge-error',
}

export const LIBELLES_FORMAT_MATCH: Record<FormatMatch, string> = {
  pays: 'Pays contre pays',
  createurs: 'Créateurs',
}

/** Bornes et valeurs par défaut tenues par le serveur. */
export const BORNES_MATCH = {
  duree: { min: 3, max: 30, defaut: 5 },
  sprint: { min: 30, max: 120, defaut: 60 },
} as const

export const BORNES_QUIZ = {
  questions: { min: 5, max: 30, defaut: 15 },
  dureeQuestion: { min: 8, max: 20, defaut: 10 },
  pause: { min: 3, max: 10, defaut: 5 },
} as const

/** `MatchAdmin`. */
export interface MatchAdminAPI {
  id: string
  titre: string
  theme: string
  pays_a_id: string
  pays_b_id: string
  pays_a: string
  pays_b: string
  format: FormatMatch
  createur_a_id: string | null
  createur_b_id: string | null
  createur_a: string | null
  createur_b: string | null
  createurs_exclus: string[]
  debut_at: string
  duree_minutes: number
  sprint_secondes: number
  etat: EtatDirect
  points_a: number
  points_b: number
  soutiens_a: number
  soutiens_b: number
  vainqueur: CampMatch | null
  close_at: string | null
}

/** `MatchRequest` : `debut_at` en RFC 3339 UTC. */
export interface MatchForm {
  titre: string
  theme: string
  pays_a_id: string
  pays_b_id: string
  format: FormatMatch
  createur_a_id: string | null
  createur_b_id: string | null
  debut_at: string
  duree_minutes: number | null
  sprint_secondes: number | null
}

/** `QuizAdmin`. */
export interface QuizAdminAPI {
  id: string
  titre: string
  debut_at: string
  nombre_questions: number
  duree_question_s: number
  pause_s: number
  modules: string[]
  tire: boolean
  etat: EtatDirect
  derniere_traitee: number
  close_at: string | null
  inscrits: number
}

/** `QuizRequest` : `debut_at` en RFC 3339 UTC, codes de `jeu.module`. */
export interface QuizForm {
  titre: string
  debut_at: string
  nombre_questions: number | null
  duree_question_s: number | null
  pause_s: number | null
  modules: string[]
}

/** Entrée du référentiel des pays (`GET /api/pays`). */
export interface PaysDirect {
  id: string
  nom: string
  continent?: string | null
}

/** Module de jeu proposé au tirage du quiz. */
export interface ModuleDirect {
  code: string
  libelle: string
  ouvert: boolean
}

/** Fin du match : début + durée. */
export const finDuMatch = (m: Pick<MatchAdminAPI, 'debut_at' | 'duree_minutes'>) =>
  new Date(new Date(m.debut_at).getTime() + m.duree_minutes * 60_000)

/** Durée totale estimée d'un quiz : (question + pause) × nombre. */
export const dureeQuizSecondes = (q: Pick<QuizAdminAPI, 'nombre_questions' | 'duree_question_s' | 'pause_s'>) =>
  q.nombre_questions * (q.duree_question_s + q.pause_s)

/** Le direct a-t-il commencé (le serveur refuse alors toute modification) ? */
export const aCommence = (debutIso: string) => new Date(debutIso).getTime() <= Date.now()

export const useAdminDirect = () => {
  const { adminFetch } = useAdmin()
  const base = '/api/admin/jeu'

  // ── Référentiels ──────────────────────────────────────
  /** Pays d'Afrique du référentiel (tous si le continent n'est pas renseigné). */
  const listerPays = async () => {
    const tous = (await adminFetch<ApiResponse<PaysDirect[]>>('/api/pays')).data ?? []
    const afrique = tous.filter(p => p.continent === 'Afrique')
    return (afrique.length ? afrique : tous).sort((a, b) => a.nom.localeCompare(b.nom, 'fr'))
  }

  const listerModules = async (): Promise<ModuleDirect[]> =>
    ((await adminFetch<ApiResponse<ModuleDirect[]>>(`${base}/modules`)).data ?? [])
      .map(m => ({ code: m.code, libelle: m.libelle, ouvert: m.ouvert }))

  // ── Matchs en direct ──────────────────────────────────
  const listerMatchs = async () =>
    (await adminFetch<ApiResponse<MatchAdminAPI[]>>(`${base}/directs`)).data ?? []

  const obtenirMatch = async (id: string) =>
    (await adminFetch<ApiResponse<MatchAdminAPI>>(`${base}/directs/${id}`)).data

  const creerMatch = async (form: MatchForm) =>
    (await adminFetch<ApiResponse<MatchAdminAPI>>(`${base}/directs`, { method: 'POST', body: form })).data

  /** Refusé (409) dès que le match a commencé. */
  const modifierMatch = async (id: string, form: MatchForm) =>
    (await adminFetch<ApiResponse<MatchAdminAPI>>(`${base}/directs/${id}`, { method: 'PUT', body: form })).data

  const publierMatch = async (id: string) =>
    (await adminFetch<ApiResponse<MatchAdminAPI>>(`${base}/directs/${id}/publier`, { method: 'POST' })).data

  const annulerMatch = async (id: string) =>
    (await adminFetch<ApiResponse<MatchAdminAPI>>(`${base}/directs/${id}/annuler`, { method: 'POST' })).data

  /** `coupe` est faux si le créateur ne publiait pas de micro à cet instant. */
  const couperMicro = async (id: string, uid: string) =>
    (await adminFetch<ApiResponse<{ coupe: boolean }>>(`${base}/directs/${id}/createurs/${uid}/couper-micro`, { method: 'POST' })).data

  /** Définitif pour ce match : le créateur ne peut plus publier. */
  const exclureCreateur = async (id: string, uid: string) =>
    (await adminFetch<ApiResponse<MatchAdminAPI>>(`${base}/directs/${id}/createurs/${uid}/exclure`, { method: 'POST' })).data

  // ── Grand Quiz ────────────────────────────────────────
  const listerQuiz = async () =>
    (await adminFetch<ApiResponse<QuizAdminAPI[]>>(`${base}/quiz`)).data ?? []

  const obtenirQuiz = async (id: string) =>
    (await adminFetch<ApiResponse<QuizAdminAPI>>(`${base}/quiz/${id}`)).data

  const creerQuiz = async (form: QuizForm) =>
    (await adminFetch<ApiResponse<QuizAdminAPI>>(`${base}/quiz`, { method: 'POST', body: form })).data

  /** Seulement en brouillon. */
  const modifierQuiz = async (id: string, form: QuizForm) =>
    (await adminFetch<ApiResponse<QuizAdminAPI>>(`${base}/quiz/${id}`, { method: 'PUT', body: form })).data

  /** Tire les questions ; 409 s'il n'y a pas assez d'épreuves jouables. */
  const publierQuiz = async (id: string) =>
    (await adminFetch<ApiResponse<QuizAdminAPI>>(`${base}/quiz/${id}/publier`, { method: 'POST' })).data

  const annulerQuiz = async (id: string) =>
    (await adminFetch<ApiResponse<QuizAdminAPI>>(`${base}/quiz/${id}/annuler`, { method: 'POST' })).data

  return {
    listerPays, listerModules,
    listerMatchs, obtenirMatch, creerMatch, modifierMatch, publierMatch, annulerMatch, couperMicro, exclureCreateur,
    listerQuiz, obtenirQuiz, creerQuiz, modifierQuiz, publierQuiz, annulerQuiz,
  }
}

// ── Saisie des formulaires (date en heure locale `datetime-local`) ─────────

/** Valeur d'un champ `datetime-local` (heure locale) → ISO UTC, et retour. */
const localVersIso = (local: string) => (local ? new Date(local).toISOString() : '')
const isoVersLocalDirect = (iso: string | null | undefined) => {
  if (!iso) return ''
  const d = new Date(iso)
  const p = (n: number) => String(n).padStart(2, '0')
  return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())}T${p(d.getHours())}:${p(d.getMinutes())}`
}

export interface MatchSaisie {
  titre: string
  theme: string
  pays_a_id: string
  pays_b_id: string
  format: FormatMatch
  createur_a_id: string | null
  createur_b_id: string | null
  debut: string
  duree_minutes: number | null
  sprint_secondes: number | null
}

export const matchSaisieVide = (): MatchSaisie => ({
  titre: '',
  theme: '',
  pays_a_id: '',
  pays_b_id: '',
  format: 'pays',
  createur_a_id: null,
  createur_b_id: null,
  debut: '',
  duree_minutes: BORNES_MATCH.duree.defaut,
  sprint_secondes: BORNES_MATCH.sprint.defaut,
})

export const saisieDepuisMatch = (m: MatchAdminAPI): MatchSaisie => ({
  titre: m.titre,
  theme: m.theme,
  pays_a_id: m.pays_a_id,
  pays_b_id: m.pays_b_id,
  format: m.format,
  createur_a_id: m.createur_a_id,
  createur_b_id: m.createur_b_id,
  debut: isoVersLocalDirect(m.debut_at),
  duree_minutes: m.duree_minutes,
  sprint_secondes: m.sprint_secondes,
})

/** Contrôles de surface avant l'envoi ; le serveur reste l'arbitre. */
export const verifierMatchSaisie = (s: MatchSaisie): string | null => {
  if (!s.debut) return 'Indiquez la date de début.'
  if (new Date(s.debut).getTime() <= Date.now()) return 'Le début doit être dans le futur.'
  if (!s.pays_a_id || !s.pays_b_id) return 'Choisissez les deux pays.'
  if (s.pays_a_id === s.pays_b_id) return 'Les deux pays doivent être différents.'
  if (s.format === 'createurs') {
    if (!s.createur_a_id || !s.createur_b_id) return 'Choisissez les deux créateurs.'
    if (s.createur_a_id === s.createur_b_id) return 'Les deux créateurs doivent être différents.'
  }
  return null
}

export const formDepuisMatchSaisie = (s: MatchSaisie): MatchForm => ({
  titre: s.titre.trim(),
  theme: s.theme.trim(),
  pays_a_id: s.pays_a_id,
  pays_b_id: s.pays_b_id,
  format: s.format,
  createur_a_id: s.format === 'createurs' ? s.createur_a_id : null,
  createur_b_id: s.format === 'createurs' ? s.createur_b_id : null,
  debut_at: localVersIso(s.debut),
  duree_minutes: s.duree_minutes || null,
  sprint_secondes: s.sprint_secondes || null,
})

export interface QuizSaisie {
  titre: string
  debut: string
  nombre_questions: number | null
  duree_question_s: number | null
  pause_s: number | null
  modules: string[]
}

export const quizSaisieVide = (): QuizSaisie => ({
  titre: '',
  debut: '',
  nombre_questions: BORNES_QUIZ.questions.defaut,
  duree_question_s: BORNES_QUIZ.dureeQuestion.defaut,
  pause_s: BORNES_QUIZ.pause.defaut,
  modules: [],
})

export const saisieDepuisQuiz = (q: QuizAdminAPI): QuizSaisie => ({
  titre: q.titre,
  debut: isoVersLocalDirect(q.debut_at),
  nombre_questions: q.nombre_questions,
  duree_question_s: q.duree_question_s,
  pause_s: q.pause_s,
  modules: [...q.modules],
})

export const verifierQuizSaisie = (s: QuizSaisie): string | null => {
  if (!s.debut) return 'Indiquez la date de début.'
  if (new Date(s.debut).getTime() <= Date.now()) return 'Le début doit être dans le futur.'
  if (!s.modules.length) return 'Choisissez au moins un module.'
  return null
}

export const formDepuisQuizSaisie = (s: QuizSaisie): QuizForm => ({
  titre: s.titre.trim(),
  debut_at: localVersIso(s.debut),
  nombre_questions: s.nombre_questions || null,
  duree_question_s: s.duree_question_s || null,
  pause_s: s.pause_s || null,
  modules: s.modules,
})

/** Message d'erreur lisible depuis une réponse d'API d'administration. */
export const messageErreurDirect = (e: unknown, defaut = 'L\'opération a échoué.') => {
  const err = e as { data?: { error?: string } }
  const brut = err?.data?.error
  if (!brut) return defaut
  return brut.replace(/^(Validation|Conflit|Non trouvé|Non trouve|NonTrouve|Accès interdit) ?: ?/, '')
}

export const dateLisibleDirect = (iso: string | Date | null | undefined) =>
  iso ? new Date(iso).toLocaleString('fr-FR', { weekday: 'short', day: 'numeric', month: 'short', year: 'numeric', hour: '2-digit', minute: '2-digit' }) : '—'
