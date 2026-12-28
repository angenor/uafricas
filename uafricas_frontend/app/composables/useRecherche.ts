// Recherche globale du site public : interroge en parallèle les listes
// publiques de chaque module, plus le catalogue des jeux (local).
// Sert la fenêtre ⌘K (`layout/RecherchePopup`) et la page `/recherche`.

import { CATALOGUE_JEUX } from '~/utils/catalogueJeux'
import { MODULES_AFRICANS } from '~/utils/navigation-modules'

// ── Interfaces ──────────────────────────────────────────────────

export interface ResultatRecherche {
  id: string
  titre: string
  sousTexte?: string
  /** CLÉ de traduction de la catégorie, traduite à l'affichage. */
  categorie: string
  icone: string
  lien: string
}

export interface GroupeResultats {
  /** Identifiant court de la source, repris par `/recherche?type=`. */
  cle: string
  /** CLÉ de traduction de la catégorie, traduite à l'affichage. */
  categorie: string
  icone: string
  resultats: ResultatRecherche[]
  total: number
}

interface ApiResponse<T> {
  success: boolean
  data: T | null
  error: string | null
}

// ── Constantes ──────────────────────────────────────────────────

const CLE_RECHERCHES_RECENTES = 'uafricas_recherches_recentes'
const MAX_RECHERCHES_RECENTES = 5
const PAR_PAGE_FENETRE = 5
export const LONGUEUR_MIN_RECHERCHE = 2

// ── Sources ─────────────────────────────────────────────────────

interface SourceRecherche {
  cle: string
  icone: string
  /** Absent : source locale (`chercherLocal`). */
  endpoint?: string
  /** Paramètres fixes ajoutés à la requête. */
  parametres?: Record<string, string>
  extraireResultats?: (data: any, terme: string) => ResultatRecherche[]
  chercherLocal?: (terme: string) => ResultatRecherche[]
}

const categorieDe = (cle: string) => `coquille.recherche.categories.${cle}`

const joindre = (...morceaux: Array<string | null | undefined>) =>
  morceaux.map(m => (m ?? '').toString().trim()).filter(Boolean).join(' · ')

const couper = (texte: string, longueur = 110) =>
  texte.length > longueur ? `${texte.slice(0, longueur).trimEnd()}…` : texte

const resultat = (cle: string, icone: string, r: Omit<ResultatRecherche, 'categorie' | 'icone'>): ResultatRecherche => ({
  ...r,
  categorie: categorieDe(cle),
  icone,
})

/** Tout ce que le menu nomme : six catégories et leurs applications. */
const entreesDuMenu = (t: (cle: string) => string) => MODULES_AFRICANS.flatMap(m => [
  ...m.items.map(a => ({
    id: a.id,
    nom: t(`${a.cle}.label`),
    autresNoms: [a.label, ...(a.anciensNoms ?? [])],
    phrase: t(`${a.cle}.description`),
    motsCles: `${a.label} ${a.anciensNoms?.join(' ') ?? ''} ${a.motsCles ?? ''}`,
    icone: a.icon,
    lien: a.to,
  })),
  {
    id: m.id,
    nom: t(`${m.cle}.label`),
    autresNoms: [m.module],
    phrase: `${m.module} · ${t(`${m.cle}.description`)}`,
    motsCles: m.module,
    icone: m.icon,
    lien: m.to,
  },
])

/**
 * L'application dont le terme est exactement le nom (ancien nom compris) :
 * taper « Factcheck » puis Entrée mène à Factcheck, pas à la page de résultats.
 */
export const applicationNommee = (terme: string, t: (cle: string) => string): string | null => {
  const q = normaliserRecherche(terme.trim())
  const entrees = entreesDuMenu(t)
  return (entrees.find(e => normaliserRecherche(e.nom) === q)
    ?? entrees.find(e => e.autresNoms.some(n => normaliserRecherche(n) === q)))?.lien ?? null
}

/**
 * Titre d'une carte du fil (`GET /api/fil`), pour la rubrique « Dans le fil ».
 * Une carte sans titre lisible (jeu, carte ajoutée) n'y paraît pas.
 */
const titreCarteFil = (c: any): string => {
  const d = c.donnee ?? {}
  switch (c.genre) {
    case 'codimoi': return couper(d.contenu || '')
    case 'territoire_partage': return d.fiche?.nom || ''
    case 'element_partage': return d.element?.titre || ''
    case 'profil_partage': return `${d.profil?.prenom || ''} ${d.profil?.nom || ''}`.trim()
    case 'contribution_partage': return d.contribution?.titre || ''
    case 'video_partage': return d.video?.titre || ''
    case 'media_partage': return d.media?.titre || ''
    case 'avis_recherche': return `${d.prenom_recherche || ''} ${d.nom_recherche || ''}`.trim()
    case 'expert': return `${d.prenom || ''} ${d.nom || ''}`.trim()
    case 'mot': return d.signification || ''
    case 'decouvrir': return d.titre || ''
    default: return d.titre || ''
  }
}

const definirSources = (t: (cle: string) => string): SourceRecherche[] => [
  {
    // « Dans le fil » (décision 9) : choisir une carte filtre le fil sur ces mots.
    cle: 'fil',
    icone: 'fa-solid fa-newspaper',
    endpoint: '/api/fil',
    extraireResultats: (data: any, terme: string) =>
      (data.cartes || [])
        .map((c: any) => ({ c, titre: titreCarteFil(c) }))
        .filter((x: { titre: string }) => x.titre)
        .map(({ c, titre }: { c: any, titre: string }) => resultat('fil', 'fa-solid fa-newspaper', {
          id: c.cle,
          titre,
          sousTexte: c.application ? t(`menu.apps.${c.application}.label`) : '',
          lien: `/?q=${encodeURIComponent(terme.trim())}`,
        })),
  },
  {
    cle: 'applications',
    icone: 'fa-solid fa-layer-group',
    chercherLocal: (terme: string) => {
      const q = normaliserRecherche(terme.trim())
      return entreesDuMenu(t)
        .filter(e => normaliserRecherche(`${e.nom} ${e.phrase} ${e.motsCles}`).includes(q))
        .map(e => resultat('applications', e.icone, { id: e.id, titre: e.nom, sousTexte: e.phrase, lien: e.lien }))
    },
  },
  {
    cle: 'opportunites',
    icone: 'fa-solid fa-earth-africa',
    endpoint: '/api/fiches-pays',
    extraireResultats: (data: any) => {
      const fiches = Array.isArray(data) ? data : (data.fiches || data.pays || [])
      return fiches.map((p: any) => resultat('opportunites', 'fa-solid fa-earth-africa', {
        id: p.id,
        titre: p.nom,
        sousTexte: joindre(p.region, p.capitale ? `${t('coquille.recherche.capitale')} ${p.capitale}` : ''),
        lien: `/opportunite-afrique/${p.id}`,
      }))
    },
  },
  {
    cle: 'activites',
    icone: 'fa-solid fa-gamepad',
    chercherLocal: (terme: string) => {
      const q = normaliserRecherche(terme.trim())
      return CATALOGUE_JEUX
        .filter(j => normaliserRecherche(`${j.titre} ${j.phrase}`).includes(q))
        .map(j => resultat('activites', j.icone, { id: j.vers, titre: j.titre, sousTexte: j.phrase, lien: j.vers }))
    },
  },
  {
    cle: 'proverbes',
    icone: 'fa-solid fa-feather',
    endpoint: '/api/codimoi',
    extraireResultats: (data: any) =>
      (data.posts || []).map((p: any) => resultat('proverbes', 'fa-solid fa-feather', {
        id: p.id,
        titre: couper(p.contenu || ''),
        sousTexte: joindre(p.nom_auteur_originel, p.groupe_ethnique, p.pays),
        lien: `/codi-moi?s=${p.id}`,
      })),
  },
  {
    cle: 'factcheck',
    icone: 'fa-solid fa-scale-balanced',
    endpoint: '/api/gouvernance/contributions',
    parametres: { type: 'factcheck' },
    extraireResultats: (data: any) =>
      (data.contributions || []).map((c: any) => resultat('factcheck', 'fa-solid fa-scale-balanced', {
        id: c.id,
        titre: couper(c.factcheck?.prejuge?.titre || c.titre || ''),
        sousTexte: c.factcheck?.contrePrejuge?.titre ? couper(c.factcheck.contrePrejuge.titre, 90) : '',
        lien: '/universite/gouvernance/factcheck',
      })),
  },
  {
    cle: 'membres',
    icone: 'fa-solid fa-user',
    endpoint: '/api/utilisateurs',
    extraireResultats: (data: any) =>
      (data.membres || []).map((m: any) => resultat('membres', 'fa-solid fa-user', {
        id: m.id,
        titre: `${m.prenom || ''} ${m.nom || ''}`.trim(),
        sousTexte: joindre(m.fonction, m.ville, m.pays),
        lien: `/profil/${m.id}`,
      })),
  },
  {
    cle: 'evenements',
    icone: 'fa-solid fa-calendar',
    endpoint: '/api/evenements',
    extraireResultats: (data: any) =>
      (data.evenements || []).map((e: any) => resultat('evenements', 'fa-solid fa-calendar', {
        id: e.id,
        titre: e.titre,
        sousTexte: joindre(e.type, e.pays, e.ville),
        lien: `/evenements/${e.id}`,
      })),
  },
  {
    cle: 'marche',
    icone: 'fa-solid fa-store',
    endpoint: '/api/annonces',
    extraireResultats: (data: any) =>
      (data.annonces || []).map((a: any) => resultat('marche', 'fa-solid fa-store', {
        id: a.id,
        titre: a.titre,
        sousTexte: joindre(a.categorie, a.pays, a.ville),
        lien: `/marche-africain/${a.id}`,
      })),
  },
  {
    cle: 'experts',
    icone: 'fa-solid fa-user-tie',
    endpoint: '/api/experts',
    extraireResultats: (data: any) =>
      (data.experts || []).map((exp: any) => resultat('experts', 'fa-solid fa-user-tie', {
        id: exp.id,
        titre: `${exp.prenom || ''} ${exp.nom || ''}`.trim(),
        sousTexte: joindre(exp.expertiseInfo?.domaine, exp.pays),
        lien: `/afrodiapertise/expert/${exp.id}`,
      })),
  },
  {
    cle: 'africantives',
    icone: 'fa-solid fa-lightbulb',
    endpoint: '/api/africantives',
    extraireResultats: (data: any) =>
      (data.africantives || []).map((a: any) => resultat('africantives', 'fa-solid fa-lightbulb', {
        id: a.id,
        titre: a.titre || a.nom,
        sousTexte: joindre(a.domaine, a.pays),
        lien: `/africantives/${a.id}`,
      })),
  },
  {
    cle: 'bibliotheque',
    icone: 'fa-solid fa-book',
    endpoint: '/api/livres',
    extraireResultats: (data: any) =>
      (data.livres || []).map((l: any) => resultat('bibliotheque', 'fa-solid fa-book', {
        id: l.id,
        titre: l.titre,
        sousTexte: joindre(l.type_document, l.info_auteur),
        lien: '/bibliotheque/numerique',
      })),
  },
  {
    cle: 'formations',
    icone: 'fa-solid fa-graduation-cap',
    endpoint: '/api/moocs',
    extraireResultats: (data: any) =>
      (data.moocs || []).map((m: any) => resultat('formations', 'fa-solid fa-graduation-cap', {
        id: m.id,
        titre: m.titre,
        sousTexte: m.description ? couper(texteBrut(m.description, 200), 70) : '',
        lien: `/universite/formations/${m.id}`,
      })),
  },
  {
    cle: 'projets',
    icone: 'fa-solid fa-rocket',
    endpoint: '/api/projets',
    extraireResultats: (data: any) =>
      (data.projets || []).map((p: any) => resultat('projets', 'fa-solid fa-rocket', {
        id: p.id,
        titre: p.titre,
        sousTexte: joindre(p.organisation, p.pays),
        lien: '/financer-projet',
      })),
  },
  {
    cle: 'television',
    icone: 'fa-solid fa-tv',
    endpoint: '/api/television/chaines',
    extraireResultats: (data: any) =>
      (data.chaines || []).map((c: any) => resultat('television', 'fa-solid fa-tv', {
        id: c.id,
        titre: c.nom,
        sousTexte: joindre(c.categorie, c.country || c.pays),
        lien: c.slug ? `/medias/chaines/${c.slug}` : '/medias/tele',
      })),
  },
  {
    cle: 'radios',
    icone: 'fa-solid fa-radio',
    endpoint: '/api/stations-radio',
    extraireResultats: (data: any) =>
      (data.stations || []).map((r: any) => resultat('radios', 'fa-solid fa-radio', {
        id: r.id,
        titre: r.nom,
        sousTexte: joindre(r.genre, r.pays),
        lien: r.slug ? `/medias/stations/${r.slug}` : '/medias/radios',
      })),
  },
  {
    cle: 'centres',
    icone: 'fa-solid fa-masks-theater',
    endpoint: '/api/centres-culturels',
    extraireResultats: (data: any) => {
      const centres = Array.isArray(data) ? data : (data.centres || [])
      return centres.map((c: any) => resultat('centres', 'fa-solid fa-masks-theater', {
        id: c.id,
        titre: c.nom,
        sousTexte: c.adresse || c.adress || '',
        lien: `/centres/${c.id}`,
      }))
    },
  },
  {
    cle: 'sabbatiques',
    icone: 'fa-solid fa-plane',
    endpoint: '/api/sabbatiques',
    extraireResultats: (data: any) =>
      (data.programmes || []).map((s: any) => resultat('sabbatiques', 'fa-solid fa-plane', {
        id: s.id,
        titre: s.titre,
        sousTexte: joindre(s.pays, s.ville),
        lien: '/afrodiapertise/conges',
      })),
  },
]

/** Classe les résultats d'un groupe : le titre qui commence par le terme d'abord. */
const classer = (resultats: ResultatRecherche[], terme: string) =>
  resultats
    .map((r, i) => ({ r, i, rang: rangPertinence(r.titre, terme) }))
    .sort((a, b) => a.rang - b.rang || a.i - b.i)
    .map(x => x.r)

// ── Composable ──────────────────────────────────────────────────

export const useRecherche = () => {
  const config = useRuntimeConfig()
  const apiBase = config.public.apiBaseUrl as string
  const { t } = useI18n()

  const termeRecherche = ref('')
  const resultatsGroupes = ref<GroupeResultats[]>([])
  const enChargement = ref(false)
  const nombreTotalResultats = ref(0)
  /** Nombre de rubriques qui n'ont pas répondu à la dernière recherche. */
  const sourcesEnEchec = ref(0)

  const sources = definirSources(t)
  const sourceParCle = (cle: string) => sources.find(s => s.cle === cle)

  /**
   * Interroge UNE source. `null` : la rubrique n'a pas répondu (distinct
   * d'une réponse vide, pour pouvoir le dire à l'écran).
   */
  const interrogerSource = async (
    source: SourceRecherche,
    terme: string,
    page: number,
    parPage: number,
  ): Promise<{ resultats: ResultatRecherche[], total: number } | null> => {
    if (source.chercherLocal) {
      const tous = classer(source.chercherLocal(terme), terme)
      return { resultats: tous.slice((page - 1) * parPage, page * parPage), total: tous.length }
    }
    try {
      const params = new URLSearchParams({
        ...(source.parametres ?? {}),
        recherche: terme.trim(),
        par_page: String(parPage),
        page: String(page),
      })
      const reponse = await $fetch<ApiResponse<any>>(`${apiBase}${source.endpoint}?${params}`, { timeout: 6000 })
      if (!reponse.success || !reponse.data) return null
      const resultats = classer(source.extraireResultats!(reponse.data, terme), terme)
      return { resultats, total: Number(reponse.data.total) || resultats.length }
    }
    catch {
      return null
    }
  }

  /** Tous les groupes non vides pour un terme, les plus pertinents d'abord. */
  const rechercherPartout = async (terme: string, parPage = PAR_PAGE_FENETRE) => {
    const reponses = await Promise.all(sources.map(s => interrogerSource(s, terme, 1, parPage)))
    let echecs = 0
    const groupes: Array<GroupeResultats & { meilleurRang: number }> = []
    reponses.forEach((rep, i) => {
      const source = sources[i]!
      if (rep === null) { echecs++; return }
      if (rep.resultats.length === 0) return
      groupes.push({
        cle: source.cle,
        categorie: categorieDe(source.cle),
        icone: source.icone,
        resultats: rep.resultats,
        total: rep.total,
        meilleurRang: rangPertinence(rep.resultats[0]!.titre, terme),
      })
    })
    // Un groupe dont le meilleur titre commence par le terme passe devant ;
    // à pertinence égale, l'ordre des sources (fixe) est gardé.
    // Les applications restent en tête : leur nom est une destination.
    // « Dans le fil » vient d'abord (inventaire § 1.1), puis les applications.
    const rangDe = (g: { cle: string, meilleurRang: number }) => (g.cle === 'fil' ? -2 : g.cle === 'applications' ? -1 : g.meilleurRang)
    groupes.sort((a, b) => rangDe(a) - rangDe(b))
    return {
      groupes: groupes.map(({ meilleurRang: _m, ...g }) => g),
      total: groupes.reduce((s, g) => s + g.total, 0),
      echecs,
    }
  }

  // ── Recherches récentes (localStorage) ──
  const recherchesRecentes = ref<string[]>([])

  if (import.meta.client) {
    try {
      const stockees = localStorage.getItem(CLE_RECHERCHES_RECENTES)
      if (stockees) recherchesRecentes.value = JSON.parse(stockees)
    }
    catch {
      // stockage indisponible : on se passe de l'historique
    }
  }

  const ecrireRecentes = () => {
    if (!import.meta.client) return
    try {
      if (recherchesRecentes.value.length) localStorage.setItem(CLE_RECHERCHES_RECENTES, JSON.stringify(recherchesRecentes.value))
      else localStorage.removeItem(CLE_RECHERCHES_RECENTES)
    }
    catch {
      // idem
    }
  }

  const sauvegarderRecherche = (terme: string) => {
    const propre = terme.trim()
    if (propre.length < LONGUEUR_MIN_RECHERCHE) return
    recherchesRecentes.value = [propre, ...recherchesRecentes.value.filter(r => r !== propre)].slice(0, MAX_RECHERCHES_RECENTES)
    ecrireRecentes()
  }

  const retirerRecherche = (terme: string) => {
    recherchesRecentes.value = recherchesRecentes.value.filter(r => r !== terme)
    ecrireRecentes()
  }

  const viderRecherchesRecentes = () => {
    recherchesRecentes.value = []
    ecrireRecentes()
  }

  const viderRecherche = () => {
    termeRecherche.value = ''
    resultatsGroupes.value = []
    nombreTotalResultats.value = 0
    sourcesEnEchec.value = 0
  }

  // ── Recherche à la frappe (fenêtre) ──
  // Chaque requête porte un numéro : une réponse lente d'un terme déjà
  // remplacé ne doit pas écraser celle du terme courant.
  let numeroRequete = 0
  let minuterie: ReturnType<typeof setTimeout> | null = null

  watch(termeRecherche, (nouveau) => {
    if (minuterie) clearTimeout(minuterie)
    const terme = nouveau.trim()
    numeroRequete++

    if (terme.length < LONGUEUR_MIN_RECHERCHE) {
      resultatsGroupes.value = []
      nombreTotalResultats.value = 0
      sourcesEnEchec.value = 0
      enChargement.value = false
      return
    }

    enChargement.value = true
    const numero = numeroRequete
    minuterie = setTimeout(async () => {
      const { groupes, total, echecs } = await rechercherPartout(terme)
      if (numero !== numeroRequete) return
      resultatsGroupes.value = groupes
      nombreTotalResultats.value = total
      sourcesEnEchec.value = echecs
      enChargement.value = false
    }, 300)
  })

  return {
    termeRecherche,
    resultatsGroupes,
    enChargement,
    nombreTotalResultats,
    sourcesEnEchec,
    recherchesRecentes,
    sources,
    sourceParCle,
    viderRecherche,
    viderRecherchesRecentes,
    retirerRecherche,
    sauvegarderRecherche,
    rechercherPartout,
    interrogerSource,
  }
}
