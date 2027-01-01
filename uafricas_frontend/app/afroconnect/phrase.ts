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
/** Reconnues dans une phrase, mais tenues hors de « Cap sur la ville ». */
const VILLES_PLUS: Record<string, string> = {
  ci: 'Divo|Lakota|Soubré|Abengourou|Bondoukou|Odienné|Séguéla|Dimbokro|Agboville|Adzopé|Aboisso|Grand-Bassam|Bingerville|Sassandra|Ferkessédougou|Boundiali|Toumodi|Dabou|Guiglo|Duékoué|Issia|Oumé|Bouaflé|Sinfra|Katiola|Tabou|Bongouanou|Daoukro|Danané|Touba|Mankono|Cocody|Yopougon',
  bf: 'Koudougou|Banfora|Ouahigouya|Kaya|Fada N’Gourma|Dédougou|Tenkodogo|Gaoua|Dori', sn: 'Rufisque|Mbour|Diourbel|Louga|Tambacounda|Kolda|Touba Mbacké', ml: 'Ségou|Tombouctou|Gao|Koutiala|Djenné', gn: 'Nzérékoré|Kindia|Boké|Mamou', tg: 'Atakpamé|Kpalimé|Dapaong', bj: 'Abomey|Abomey-Calavi|Bohicon|Natitingou',
  ne: 'Tahoua|Dosso', gh: 'Tamale|Takoradi|Sunyani', ng: 'Port Harcourt|Benin City|Kaduna|Ilorin|Jos|Calabar', cm: 'Bamenda|Maroua|Ngaoundéré|Buea|Dschang|Kribi|Bertoua', ga: 'Franceville', cg: 'Dolisie', cd: 'Mbuji-Mayi|Kananga|Matadi', td: 'Moundou|Abéché', ke: 'Nakuru|Eldoret', tz: 'Arusha|Mwanza',
  ma: 'Tanger|Agadir|Meknès|Oujda', dz: 'Annaba|Tlemcen', tn: 'Sousse|Kairouan', sd: 'Khartoum', mw: 'Lilongwe|Blantyre', na: 'Windhoek', bw: 'Gaborone', mu: 'Port-Louis', sc: 'Victoria', km: 'Moroni', gm: 'Banjul', st: 'São Tomé', gq: 'Malabo', er: 'Asmara', ss: 'Djouba', ls: 'Maseru', sz: 'Mbabane', ly: 'Tripoli',
  fr: 'Limoges|Nantes|Strasbourg|Montpellier|Rennes|Nice|Grenoble|Rouen|Reims|Dijon|Angers|Poitiers|Tours|Clermont-Ferrand|Orléans|Nancy|Metz|Caen|Brest|Le Havre|Le Mans|Amiens|Besançon|Perpignan|Pau|La Rochelle|Saint-Étienne|Créteil|Saint-Denis|Montreuil|Versailles|Aix-en-Provence|Avignon|Mulhouse|Tourcoing|Roubaix', be: 'Anvers|Gand|Namur|Charleroi|Louvain-la-Neuve', ch: 'Zurich|Berne|Neuchâtel|Fribourg',
  ca: 'Sherbrooke|Gatineau|Trois-Rivières|Laval|Vancouver|Calgary|Edmonton|Winnipeg|Halifax|Moncton', us: 'Chicago|Houston|Boston|Philadelphie|Los Angeles|Miami|Baltimore|Détroit|Dallas', gb: 'Manchester|Birmingham|Liverpool|Oxford|Cambridge', de: 'Berlin|Hambourg|Munich|Francfort|Cologne', it: 'Rome|Milan|Turin|Naples', es: 'Madrid|Barcelone|Valence|Séville', pt: 'Lisbonne|Porto', nl: 'Amsterdam|Rotterdam',
}
/** Ce qu'on dit à la place du nom entier. */
const DIMINUTIFS: Record<string, string> = { ouaga: 'Ouagadougou', bobo: 'Bobo-Dioulasso', yakro: 'Yamoussoukro', ndjamena: 'N’Djamena', ndar: 'Saint-Louis', mtl: 'Montréal' }
const LISTE = Object.entries(VILLES).flatMap(([pays, v]) => v.split('|').map(nom => ({ nom, pays, cle: plat(nom) }))).sort((a, b) => b.cle.length - a.cle.length)
const PLUS = Object.entries(VILLES_PLUS).flatMap(([pays, v]) => v.split('|').map(nom => ({ nom, pays, cle: plat(nom) })))
const TOUTES = [...LISTE, ...PLUS, ...Object.entries(DIMINUTIFS).map(([cle, nom]) => ({ ...LISTE.find(v => v.nom === nom)!, cle }))].sort((a, b) => b.cle.length - a.cle.length)
export const VILLES_CONNUES = [...LISTE, ...PLUS].map(v => v.nom).sort((a, b) => a.localeCompare(b))
/** Le pays d'une ville connue, pour remplir le champ d'à côté. */
export const paysDeVille = (ville: string) => TOUTES.find(v => v.cle === plat(ville))?.pays ?? ''

const TYPES: Array<[string, RegExp]> = [
  ['naissance', /\b(nee?s?|naissance|born|birth)\b/], ['universite', /\b(universite|university|fac|faculte|institut|formation|licence|master|doctorat|these)\b/],
  ['ecole', /\b(ecole|college|lycee|primaire|secondaire|maternelle|cm[12]|school|etudie)\b/], ['origine', /\b(ressortissante?|originaire|racines|from the village)\b/],
  ['loisir', /\b(passion|foot|football|danse|chorale|musique|loisir|club|equipe|couture|dance|choir|team)\b/],
  ['evenement', /\b(festival|finale|fespaco|dak ?art|masa|festac|panafest|concert|mariage|carnaval|evenement|event|wedding)\b/],
  ['travail', /\b(travail\w*|boulot|metier|entreprise|atelier|embauchee?|bosse|work\w*|job)\b/], ['ville_residence', /\b(vis|vit|habite|aujourd hui|vecu|live|lived)\b/],
]
const contient = (t: string, mot: string) => ` ${t.replace(/[^\p{L}\p{N} ]/gu, ' ').replace(/\s+/g, ' ')} `.includes(` ${mot} `)
const MOTS = /\b(je|j|suis|ai|etait|etais|ne|nee|en|a|au|aux|dans|de|du|des|depuis|vers|pendant|puis|ensuite|et|l|le|la|les|un|une|mon|ma|i|was|born|in|at|from|to|the|then|my|went|jusqu|jusque|travail\w*|vis|habite|vecu|passion|ressortissante?|originaire|jouais|jouer|annees?|now|maintenant|aujourd|hui)\b/gi

/** Les mots d'un morceau, sans ses années, sans `cle` (un pays), et sans les petits mots des deux bouts. */
const reste = (brut: string, cle = ''): string[] => {
  let m = brut.replace(/\b\d{4}\b/g, ' ').replace(/[()«»"!?:]/g, ' ').split(/\s+/).filter(v => v && !/^[-–—/.]+$/.test(v))
  if (cle) for (let i = 0; i < m.length; i++) for (let j = i + 1; j <= m.length; j++) if (plat(m.slice(i, j).join(' ')) === cle || plat(m.slice(i, j).join(' ')).replace(/^(?:l|d) /, '') === cle) { m = [...m.slice(0, i), ...m.slice(j)]; break }
  const petit = (v: string) => !plat(v).replace(/ /g, '-').split('-').join(' ').replace(MOTS, '').trim() || BOUTS.test(plat(v))
  while (m.length && petit(m[0]!)) m.shift()
  while (m.length && petit(m.at(-1)!)) m.pop()
  if (m[0]) m[0] = m[0].replace(/^[dl][’']/i, '')
  return m
}
const BOUTS = /^(?:j |c |d |l )?(?:etudie|etudiee|frequente|fait|faite|alle|allee|studied|attended|grandi|entre|jusqu a|jusqu en|environ|a|y|on|nous|avec|par|sur|chez|pour)$/
const majuscule = (t: string) => t.charAt(0).toUpperCase() + t.slice(1)

export const lirePhrase = (texte: string, pays: Array<{ code: string, nom: string }>): EtapeLue[] => {
  const noms = pays.map(p => ({ code: p.code, cle: plat(p.nom), nom: p.nom })).sort((a, b) => b.cle.length - a.cle.length)
  // `sure` : la ville est connue ; `village` : un premier lieu suivi d'une ville plus grande.
  const L: Array<EtapeLue & { sure: boolean, village: string }> = []
  // Un point-virgule, un point ou « puis » ferme l'étape ; la virgule, elle, la précise.
  for (const bloc of texte.split(/[;\n]|\.(?=\s|$)|\s+(?:puis|ensuite|then)\s+/i)) {
    let debut = true
    for (const brut of bloc.split(',').map(s => s.trim()).filter(Boolean)) {
      const t = plat(brut)
      const ans = [...t.matchAll(/\b(19[2-9]\d|20\d\d)\b/g)].map(m => Number(m[1])).filter(a => a <= new Date().getFullYear()).sort((a, b) => a - b)
      const type = TYPES.find(([, r]) => r.test(t))?.[0]
      const p = noms.find(n => n.cle && contient(t, n.cle))
      const sansPays = reste(brut, p?.cle)
      const mots = sansPays.join(' ')
      // La ville la plus à droite : « Université de Limoges à Paris » se passe à Paris.
      const vus = TOUTES.filter(v => contient(plat(mots), v.cle)).map(v => ({ v, ou: plat(mots).lastIndexOf(v.cle) }))
      const ville = vus.length ? vus.reduce((a, b) => (b.ou > a.ou ? b : a)).v : undefined
      // Un lieu que nous ne connaissons pas : le nom propre qui suit « à » ; seul entre deux virgules, il se suffit.
      const apres = !ville ? [...mots.matchAll(/(?:^|\s)(?:à|a|au|aux|in|at)\s+(\p{Lu}[\p{L}’'-]+(?:[ -]\p{Lu}[\p{L}’'-]+){0,2})/gu)].at(-1)?.[1] ?? '' : ''
      const seul = !ville && !apres && (!type || type === 'naissance' || type === 'ville_residence' || type === 'origine') ? (/(\p{Lu}[\p{L}’'-]+(?:[ -]\p{Lu}[\p{L}’'-]+){0,2})$/u.exec(mots)?.[1] ?? (!type && sansPays.length > 0 && sansPays.length < 3 ? majuscule(mots) : '')) : ''
      const libre = apres || seul
      const lieu = ville?.nom ?? libre
      const code = p?.code ?? ville?.pays ?? ''
      const avant = L.at(-1)
      const autreLieu = !!avant && !!lieu && !!avant.ville && plat(lieu) !== plat(avant.ville) && (avant.sure || !!avant.village || (ans.length > 0 && avant.annee_debut !== null))
      if (!type && avant && !autreLieu && !(debut && lieu && avant.ville)) {
        // « , Divo, en Côte d'Ivoire, en 1987 » : la suite de l'étape d'avant.
        if (lieu && avant.ville && plat(lieu) !== plat(avant.ville)) { avant.village = avant.ville; avant.ville = lieu; avant.sure = !!ville }
        else if (lieu && !avant.ville) { avant.ville = lieu; avant.sure = !!ville }
        avant.pays = p?.code || avant.pays || code
        if (avant.annee_debut === null) { avant.annee_debut = ans[0] ?? null; avant.annee_fin = ans[1] ?? null }
        else avant.annee_fin ??= ans[0] && ans[0] > avant.annee_debut ? ans[0] : null
        debut = false
        continue
      }
      debut = false
      if (!type && !p && !ville && !(lieu && (avant || ans.length))) continue
      let nom = ''
      if (type && !['naissance', 'ville_residence', 'origine', 'travail'].includes(type)) {
        nom = mots
        // « école Tata 2 à Tiassalé » : le lieu a sa case ; « Université de Limoges » garde son nom.
        if (lieu) nom = nom.replace(/\s(?:à|a|au|in|at)\s+(.+)$/iu, (tout, fin: string) => (plat(fin) === plat(lieu) || plat(fin) === ville?.cle ? '' : tout))
        nom = majuscule(reste(nom).join(' ')).slice(0, 80)
      }
      L.push({ type: type ?? 'ville_residence', nom, ville: lieu, pays: code, annee_debut: ans[0] ?? null, annee_fin: ans[1] ?? null, sure: !!ville, village: '' })
    }
  }
  // Le village ou le quartier reste écrit, à côté de la ville qui sert à retrouver les autres.
  return L.slice(0, 20).map(({ sure: _s, village, ...e }) => ({ ...e, nom: village && !plat(e.nom).includes(plat(village)) ? [e.nom, village].filter(Boolean).join(', ').slice(0, 80) : e.nom }))
}
const AFRIQUE = 'ci sn ml bf gn tg bj ne gh ng cm ga cg cd rw bi ug ke et tz ao mz zw zm za mg cv ma dz tn eg td cf gw lr sl mr dj so'.split(' ')
/** Les villes de « Cap sur la ville » : les noms doubles d'une même ville sont écartés. */
export const VILLES_AFRIQUE = LISTE.filter(v => AFRIQUE.includes(v.pays) && !['Addis Ababa', 'Cape Town'].includes(v.nom)).map(({ nom, pays }) => ({ nom, pays }))
