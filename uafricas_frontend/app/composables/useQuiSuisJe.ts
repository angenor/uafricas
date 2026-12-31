/** « Qui suis-je ? » : un accomplissement, trois noms, un indice de plus à chaque erreur. Partagé par l'activité et par « J'admire ». */
export const useQuiSuisJe = () => {
  const { jouer } = useSonsJeu()
  const { status, deGenre, garder } = useBaobabAfc()
  const tous = deGenre('personnalite')
  const servables = computed(() => tous.value.filter(f => f.contenu.accomplissements?.length))
  const slug = ref('')
  const noms = ref<FicheBaobab[]>([])
  const rates = ref<string[]>([])
  const gagne = ref(false)
  const moi = computed(() => servables.value.find(f => f.slug === slug.value))
  const tirer = () => {
    const reste = servables.value.filter(f => f.slug !== slug.value)
    const p = melanger(reste.some(f => f.garde !== 'reconnu') ? reste.filter(f => f.garde !== 'reconnu') : reste)[0]
    if (!p) return
    slug.value = p.slug; rates.value = []; gagne.value = false
    const autres = melanger(servables.value.filter(f => f.slug !== p.slug)).sort((a, b) => +(b.theme === p.theme) - +(a.theme === p.theme))
    noms.value = melanger([p, ...autres.slice(0, 2)])
  }
  onMounted(() => { watch(() => servables.value.length, (n) => { if (n >= 3 && !slug.value) tirer() }, { immediate: true }) })
  /** Le nom est retiré des indices : une phrase qui le contient donnerait la réponse. */
  const indices = computed(() => {
    const f = moi.value
    if (!f) return []
    const mots = f.nom.split(/\s+/).filter(m => m.length > 3)
    const taire = (t: string) => mots.reduce((s, m) => s.replaceAll(m, '…'), t)
    return [...f.contenu.accomplissements!.map(a => [a.quand, taire(a.fait)].filter(Boolean).join(' : ')), f.sous_titre ? taire(f.sous_titre) : '', taire(f.resume)].filter(Boolean)
  })
  const vus = computed(() => (gagne.value ? indices.value : indices.value.slice(0, rates.value.length + 1)))
  const repondre = (f: FicheBaobab) => {
    if (gagne.value || rates.value.includes(f.slug)) return
    if (f.slug !== slug.value) { rates.value.push(f.slug); jouer('faux'); return }
    gagne.value = true; jouer('juste')
    if (moi.value) garder(moi.value, 'reconnu')
  }
  return { status, tous, servables, noms, rates, gagne, moi, vus, tirer, repondre }
}
