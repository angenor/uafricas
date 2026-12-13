// Composable pour la recherche globale via les endpoints API reels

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
const PAR_PAGE_RECHERCHE = 5

// ── Definition des sources de recherche ─────────────────────────

interface SourceRecherche {
  endpoint: string
  categorie: string
  icone: string
  extraireResultats: (data: any) => ResultatRecherche[]
}

const definirSources = (t: (cle: string) => string): SourceRecherche[] => [
  {
    endpoint: '/api/evenements',
    categorie: 'coquille.recherche.categories.evenements',
    icone: 'fa-solid fa-calendar',
    extraireResultats: (data: any) =>
      (data.evenements || []).map((e: any) => ({
        id: e.id,
        titre: e.titre,
        sousTexte: `${e.type || ''} · ${e.pays || ''}${e.ville ? ', ' + e.ville : ''}`,
        categorie: 'coquille.recherche.categories.evenements',
        icone: 'fa-solid fa-calendar',
        lien: `/evenements/${e.id}`,
      })),
  },
  {
    endpoint: '/api/annonces',
    categorie: 'coquille.recherche.categories.marche',
    icone: 'fa-solid fa-store',
    extraireResultats: (data: any) =>
      (data.annonces || []).map((a: any) => ({
        id: a.id,
        titre: a.titre,
        sousTexte: `${a.categorie || ''} · ${a.type_echange || ''} · ${a.pays || ''}`,
        categorie: 'coquille.recherche.categories.marche',
        icone: 'fa-solid fa-store',
        lien: `/marche-africain/${a.id}`,
      })),
  },
  {
    endpoint: '/api/livres',
    categorie: 'coquille.recherche.categories.bibliotheque',
    icone: 'fa-solid fa-book',
    extraireResultats: (data: any) =>
      (data.livres || []).map((l: any) => ({
        id: l.id,
        titre: l.titre,
        sousTexte: `${l.type_document || ''} · ${l.info_auteur || ''}`,
        categorie: 'coquille.recherche.categories.bibliotheque',
        icone: 'fa-solid fa-book',
        lien: `/bibliotheque/numerique`,
      })),
  },
  {
    endpoint: '/api/experts',
    categorie: 'coquille.recherche.categories.experts',
    icone: 'fa-solid fa-user-tie',
    extraireResultats: (data: any) =>
      (data.experts || []).map((exp: any) => ({
        id: exp.id,
        titre: `${exp.prenom || ''} ${exp.nom || ''}`.trim(),
        sousTexte: `${exp.expertiseInfo?.domaine || ''} · ${exp.pays || ''}`,
        categorie: 'coquille.recherche.categories.experts',
        icone: 'fa-solid fa-user-tie',
        lien: `/experts/${exp.id}`,
      })),
  },
  {
    endpoint: '/api/projets',
    categorie: 'coquille.recherche.categories.projets',
    icone: 'fa-solid fa-rocket',
    extraireResultats: (data: any) =>
      (data.projets || []).map((p: any) => ({
        id: p.id,
        titre: p.titre,
        sousTexte: `${p.organisation || ''} · ${p.pays || ''}`,
        categorie: 'coquille.recherche.categories.projets',
        icone: 'fa-solid fa-rocket',
        lien: `/financer-projet`,
      })),
  },
  {
    endpoint: '/api/television/chaines',
    categorie: 'coquille.recherche.categories.television',
    icone: 'fa-solid fa-tv',
    extraireResultats: (data: any) =>
      (data.chaines || []).map((c: any) => ({
        id: c.id,
        titre: c.nom,
        sousTexte: `${c.categorie || ''} · ${c.pays || ''}`,
        categorie: 'coquille.recherche.categories.television',
        icone: 'fa-solid fa-tv',
        lien: '/medias/tele',
      })),
  },
  {
    endpoint: '/api/stations-radio',
    categorie: 'coquille.recherche.categories.radios',
    icone: 'fa-solid fa-radio',
    extraireResultats: (data: any) =>
      (data.stations || []).map((r: any) => ({
        id: r.id,
        titre: r.nom,
        sousTexte: `${r.genre || ''} · ${r.pays || ''}`,
        categorie: 'coquille.recherche.categories.radios',
        icone: 'fa-solid fa-radio',
        lien: '/medias/radios',
      })),
  },
  {
    endpoint: '/api/centres-culturels',
    categorie: 'coquille.recherche.categories.centres',
    icone: 'fa-solid fa-masks-theater',
    extraireResultats: (data: any) => {
      // L'endpoint peut retourner un tableau ou un objet pagine
      const centres = Array.isArray(data) ? data : (data.centres || [])
      return centres.map((c: any) => ({
        id: c.id,
        titre: c.nom,
        sousTexte: c.adresse || c.adress || '',
        categorie: 'coquille.recherche.categories.centres',
        icone: 'fa-solid fa-masks-theater',
        lien: '/africa-culture',
      }))
    },
  },
  {
    endpoint: '/api/moocs',
    categorie: 'coquille.recherche.categories.formations',
    icone: 'fa-solid fa-graduation-cap',
    extraireResultats: (data: any) =>
      (data.moocs || []).map((m: any) => ({
        id: m.id,
        titre: m.titre,
        sousTexte: m.description ? m.description.substring(0, 60) + '...' : '',
        categorie: 'coquille.recherche.categories.formations',
        icone: 'fa-solid fa-graduation-cap',
        lien: `/universite/formations`,
      })),
  },
  {
    endpoint: '/api/sabbatiques',
    categorie: 'coquille.recherche.categories.sabbatiques',
    icone: 'fa-solid fa-plane',
    extraireResultats: (data: any) =>
      (data.programmes || []).map((s: any) => ({
        id: s.id,
        titre: s.titre,
        sousTexte: `${s.pays || ''}${s.ville ? ', ' + s.ville : ''}`,
        categorie: 'coquille.recherche.categories.sabbatiques',
        icone: 'fa-solid fa-plane',
        lien: '/echanges-sabbatiques',
      })),
  },
  {
    endpoint: '/api/fiches-pays',
    categorie: 'coquille.recherche.categories.opportunites',
    icone: 'fa-solid fa-earth-africa',
    extraireResultats: (data: any) => {
      const fiches = Array.isArray(data) ? data : (data.fiches || data.pays || [])
      return fiches.map((p: any) => ({
        id: p.id,
        titre: p.nom,
        sousTexte: `${p.region || ''} · ${t('coquille.recherche.capitale')} ${p.capitale || ''}`,
        categorie: 'coquille.recherche.categories.opportunites',
        icone: 'fa-solid fa-earth-africa',
        lien: `/opportunite-afrique/${p.id}`,
      }))
    },
  },
  {
    endpoint: '/api/africantives',
    categorie: 'coquille.recherche.categories.africantives',
    icone: 'fa-solid fa-lightbulb',
    extraireResultats: (data: any) =>
      (data.africantives || []).map((a: any) => ({
        id: a.id,
        titre: a.titre || a.nom,
        sousTexte: `${a.domaine || ''} · ${a.pays || ''}`,
        categorie: 'coquille.recherche.categories.africantives',
        icone: 'fa-solid fa-lightbulb',
        lien: `/africantives/${a.id}`,
      })),
  },
]

// ── Composable principal ────────────────────────────────────────

export const useRecherche = () => {
  const config = useRuntimeConfig()
  const apiBase = config.public.apiBaseUrl as string
  const { t } = useI18n()

  const termeRecherche = ref('')
  const resultatsGroupes = ref<GroupeResultats[]>([])
  const enChargement = ref(false)
  const nombreTotalResultats = ref(0)

  const sources = definirSources(t)

  // Recherches recentes (localStorage)
  const recherchesRecentes = ref<string[]>([])

  if (import.meta.client) {
    try {
      const stockees = localStorage.getItem(CLE_RECHERCHES_RECENTES)
      if (stockees) {
        recherchesRecentes.value = JSON.parse(stockees)
      }
    }
    catch {
      // Ignorer erreur localStorage
    }
  }

  const sauvegarderRecherche = (terme: string) => {
    if (!terme.trim()) return
    const recentes = recherchesRecentes.value.filter(r => r !== terme)
    recentes.unshift(terme)
    recherchesRecentes.value = recentes.slice(0, MAX_RECHERCHES_RECENTES)
    if (import.meta.client) {
      try {
        localStorage.setItem(CLE_RECHERCHES_RECENTES, JSON.stringify(recherchesRecentes.value))
      }
      catch {
        // Ignorer
      }
    }
  }

  const viderRecherchesRecentes = () => {
    recherchesRecentes.value = []
    if (import.meta.client) {
      localStorage.removeItem(CLE_RECHERCHES_RECENTES)
    }
  }

  const viderRecherche = () => {
    termeRecherche.value = ''
    resultatsGroupes.value = []
    nombreTotalResultats.value = 0
  }

  // Recherche parallele sur tous les endpoints
  const effectuerRecherche = async (terme: string) => {
    if (!terme.trim() || terme.trim().length < 2) {
      resultatsGroupes.value = []
      nombreTotalResultats.value = 0
      enChargement.value = false
      return
    }

    const params = new URLSearchParams({
      recherche: terme.trim(),
      par_page: String(PAR_PAGE_RECHERCHE),
      page: '1',
    })

    // Appeler tous les endpoints en parallele
    const promesses = sources.map(async (source): Promise<GroupeResultats | null> => {
      try {
        const url = `${apiBase}${source.endpoint}?${params.toString()}`
        const reponse = await $fetch<ApiResponse<any>>(url, { timeout: 5000 })

        if (!reponse.success || !reponse.data) return null

        const resultats = source.extraireResultats(reponse.data)
        if (resultats.length === 0) return null

        const total = reponse.data.total || resultats.length

        return {
          categorie: source.categorie,
          icone: source.icone,
          resultats,
          total,
        }
      }
      catch {
        // Endpoint indisponible ou erreur, on ignore silencieusement
        return null
      }
    })

    const resultats = await Promise.allSettled(promesses)

    const groupes: GroupeResultats[] = []
    let totalResultats = 0

    for (const resultat of resultats) {
      if (resultat.status === 'fulfilled' && resultat.value) {
        groupes.push(resultat.value)
        totalResultats += resultat.value.total
      }
    }

    // Trier les groupes par nombre de resultats
    groupes.sort((a, b) => b.total - a.total)

    resultatsGroupes.value = groupes
    nombreTotalResultats.value = totalResultats
    enChargement.value = false
  }

  // Debounce 350ms (un peu plus que 250ms pour les appels reseau)
  let timeoutId: ReturnType<typeof setTimeout> | null = null

  watch(termeRecherche, (nouveau) => {
    if (timeoutId) clearTimeout(timeoutId)

    if (!nouveau.trim() || nouveau.trim().length < 2) {
      resultatsGroupes.value = []
      nombreTotalResultats.value = 0
      enChargement.value = false
      return
    }

    enChargement.value = true
    timeoutId = setTimeout(() => {
      effectuerRecherche(nouveau)
    }, 350)
  })

  return {
    termeRecherche,
    resultatsGroupes,
    enChargement,
    nombreTotalResultats,
    recherchesRecentes,
    viderRecherche,
    viderRecherchesRecentes,
    sauvegarderRecherche,
  }
}
