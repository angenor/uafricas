/**
 * « Racontez votre route » : une phrase écrite ou dictée devient des étapes.
 * Fonction pure, sans réseau ; tout reste modifiable avant d'être enregistré.
 */
export interface EtapeLue { type: string, nom: string, ville: string, pays: string, annee_debut: number | null, annee_fin: number | null }

const VILLES: Record<string, string> = {
  ci: 'Abidjan|Bouaké|Tiassalé|Yamoussoukro|Daloa|Korhogo|San-Pédro|Man|Gagnoa', sn: 'Dakar|Thiès|Saint-Louis|Kaolack|Ziguinchor', ml: 'Bamako|Sikasso|Kayes|Mopti', bf: 'Ouagadougou|Bobo-Dioulasso',
  gn: 'Conakry|Kankan|Labé', tg: 'Lomé|Kara|Sokodé', bj: 'Cotonou|Porto-Novo|Parakou|Ouidah', ne: 'Niamey|Zinder|Maradi|Agadez', gh: 'Accra|Kumasi|Cape Coast', ng: 'Lagos|Abuja|Ibadan|Kano|Enugu',
  cm: 'Douala|Yaoundé|Garoua|Bafoussam', ga: 'Libreville|Port-Gentil', cg: 'Brazzaville|Pointe-Noire', cd: 'Kinshasa|Lubumbashi|Goma|Kisangani|Bukavu', rw: 'Kigali|Butare', bi: 'Bujumbura|Gitega', ug: 'Kampala|Entebbe',
  ke: 'Nairobi|Mombasa|Kisumu', et: 'Addis-Abeba|Addis Ababa|Lalibela', tz: 'Dar es Salaam|Dodoma|Zanzibar', ao: 'Luanda|Benguela', mz: 'Maputo|Beira', zw: 'Harare|Bulawayo', zm: 'Lusaka', za: 'Johannesburg|Durban|Le Cap|Cape Town|Soweto|Pretoria',
  mg: 'Antananarivo|Toamasina', cv: 'Praia|Mindelo', ma: 'Casablanca|Rabat|Fès|Marrakech', dz: 'Alger|Oran|Constantine', tn: 'Tunis|Sfax', eg: 'Le Caire|Alexandrie', td: 'N’Djamena', cf: 'Bangui', gw: 'Bissau', lr: 'Monrovia', sl: 'Freetown', mr: 'Nouakchott', dj: 'Djibouti', so: 'Mogadiscio',
  ht: 'Port-au-Prince|Jacmel|Cap-Haïtien', gp: 'Pointe-à-Pitre|Basse-Terre|Les Abymes', mq: 'Fort-de-France', gf: 'Cayenne', re: 'Saint-Denis de La Réunion', br: 'Salvador|Rio de Janeiro|São Paulo|Recife', us: 'New York|La Nouvelle-Orléans|Atlanta|Washington',
  fr: 'Paris|Marseille|Lyon|Bordeaux|Toulouse|Lille', be: 'Bruxelles|Liège', ca: 'Montréal|Québec|Toronto|Ottawa', gb: 'Londres|London', ch: 'Genève|Lausanne',
}
export const plat = (s: string) => s.normalize('NFD').replace(/\p{M}/gu, '').replace(/[’'\-]/g, ' ').replace(/\s+/g, ' ').trim().toLowerCase()
const LISTE = Object.entries(VILLES).flatMap(([pays, v]) => v.split('|').map(nom => ({ nom, pays, cle: plat(nom) }))).sort((a, b) => b.cle.length - a.cle.length)
export const VILLES_CONNUES = LISTE.map(v => v.nom).sort((a, b) => a.localeCompare(b))
/** Le pays d'une ville connue, pour remplir le champ d'à côté. */
export const paysDeVille = (ville: string) => LISTE.find(v => v.cle === plat(ville))?.pays ?? ''

const TYPES: Array<[string, RegExp]> = [
  ['naissance', /\b(nee?s?|naissance|born|birth)\b/], ['universite', /\b(universite|university|fac|faculte|institut|formation|licence|master)\b/],
  ['ecole', /\b(ecole|college|lycee|primaire|cm[12]|school|etudie)\b/], ['origine', /\b(ressortissante?|originaire|racines|from the village)\b/],
  ['loisir', /\b(passion|foot|football|danse|chorale|musique|loisir|club|equipe|couture|dance|choir|team)\b/],
  ['evenement', /\b(festival|finale|fespaco|dak ?art|masa|festac|panafest|concert|mariage|carnaval|evenement|event|wedding)\b/],
  ['travail', /\b(travail\w*|boulot|metier|entreprise|atelier|embauchee?|bosse|work\w*|job)\b/], ['ville_residence', /\b(vis|vit|habite|aujourd hui|vecu|live|lived)\b/],
]
const contient = (t: string, mot: string) => ` ${t.replace(/[^\p{L}\p{N} ]/gu, ' ').replace(/\s+/g, ' ')} `.includes(` ${mot} `)
const MOTS = /\b(je|j|suis|ai|etait|etais|ne|nee|en|a|au|aux|dans|de|du|des|depuis|vers|pendant|puis|ensuite|et|l|le|la|les|un|une|mon|ma|i|was|born|in|at|from|to|the|then|my|went|jusqu|jusque|travail\w*|vis|habite|vecu|passion|ressortissante?|originaire|jouais|jouer|annees?|now|maintenant|aujourd|hui)\b/gi

export const lirePhrase = (texte: string, pays: Array<{ code: string, nom: string }>): EtapeLue[] => {
  const noms = pays.map(p => ({ code: p.code, cle: plat(p.nom), nom: p.nom })).sort((a, b) => b.cle.length - a.cle.length)
  const L: Array<EtapeLue & { trouve: boolean }> = []
  for (const brut of texte.split(/[,;\n]|\.(?=\s|$)|\s+(?:puis|ensuite|then)\s+/i).map(s => s.trim()).filter(Boolean)) {
    const t = plat(brut)
    const ans = [...t.matchAll(/\b(19[2-9]\d|20\d\d)\b/g)].map(m => Number(m[1])).filter(a => a <= new Date().getFullYear()).sort((a, b) => a - b)
    const type = TYPES.find(([, r]) => r.test(t))?.[0]
    const ville = LISTE.find(v => contient(t, v.cle))
    const p = noms.find(n => contient(t, n.cle))
    // Une ville que nous ne connaissons pas : le nom propre qui suit « à » ou « in ».
    const autre = !ville ? /(?:^|\s)(?:à|a|au|in|at|de|of)\s+(\p{Lu}[\p{L}’'-]+(?:[ -]\p{Lu}[\p{L}’'-]+){0,2})/u.exec(brut)?.[1] ?? '' : ''
    const libre = autre && autre !== p?.nom ? autre : ''
    const avant = L.at(-1)
    if (!type && avant && !(ville && avant.ville && ville.nom !== avant.ville)) {
      // « , en Côte d'Ivoire, en 1987 » : la suite de l'étape d'avant.
      avant.ville ||= ville?.nom ?? libre
      avant.pays ||= p?.code ?? ville?.pays ?? ''
      avant.annee_debut ??= ans[0] ?? null
      avant.annee_fin ??= ans[1] ?? null
      continue
    }
    if (!type && !ville && !p && !libre) continue
    let nom = ''
    if (type && !['naissance', 'ville_residence', 'origine', 'travail'].includes(type)) {
      nom = brut.replace(/\b\d{4}\b/g, ' ')
      for (const v of [ville?.nom, p?.nom]) if (v) nom = nom.replace(v, ' ')
      nom = nom.split(/\s+/).filter(m => m && !m.replace(MOTS, '').match(/^[’':.-]*$/)).join(' ').replace(/^[:\s]+/, '').slice(0, 80)
      nom = nom.charAt(0).toUpperCase() + nom.slice(1)
    }
    L.push({ type: type ?? 'ville_residence', nom, ville: ville?.nom ?? libre, pays: p?.code ?? ville?.pays ?? '', annee_debut: ans[0] ?? null, annee_fin: ans[1] ?? null, trouve: true })
  }
  return L.slice(0, 12).map(({ trouve: _t, ...e }) => e)
}
const AFRIQUE = 'ci sn ml bf gn tg bj ne gh ng cm ga cg cd rw bi ug ke et tz ao mz zw zm za mg cv ma dz tn eg td cf gw lr sl mr dj so'.split(' ')
/** Les villes de « Cap sur la ville » : les noms doubles d'une même ville sont écartés. */
export const VILLES_AFRIQUE = LISTE.filter(v => AFRIQUE.includes(v.pays) && !['Addis Ababa', 'Cape Town'].includes(v.nom)).map(({ nom, pays }) => ({ nom, pays }))
