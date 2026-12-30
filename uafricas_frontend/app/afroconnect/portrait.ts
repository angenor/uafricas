/**
 * Le portrait dessiné d'Afroconnect (maquette « afroconnect-v1 ») : un visage
 * composé de quelques choix, jamais une photo. Le serveur n'accepte que de petits
 * nombres, chacun dans sa plage (`services/afroconnect.rs::portrait_valide`) : les
 * deux listes se tiennent. Aucun texte de membre n'entre dans ce SVG.
 */
export interface Portrait {
  /** teint 0-4, coiffe 0-11, couleur du tissu 0-5, fond 0-5, tenue 0-3, lieu 0-13 */
  s: number, h: number, t: number, f: number, c: number, d?: number
  /** sourire, lunettes, barbe, boucles, collier, cheveux blancs : 0 ou 1 */
  m?: number, l?: number, b?: number, e?: number, n?: number, w?: number
}

const PEAU = [['#4A2C1F', '#381F15', '#7B3B33'], ['#65402B', '#4C2D1C', '#8F4539'], ['#85563A', '#694029', '#A4523F'], ['#A66F4A', '#875536', '#B4604C'], ['#C6916A', '#A6724D', '#BD6B58']]
const FOND = [['#FFC24B', '#FFD583', '#F2A62C'], ['#187A18', '#4C9C46', '#0F5F14'], ['#EAC7A8', '#F7E3CF', '#D9A57C'], ['#C4602C', '#DB8350', '#A54818'], ['#2B3A78', '#50609F', '#1E2A5C'], ['#8A3A0F', '#AD5B2C', '#6A2A08']]
const TISSU = [['#A74916', '#FFC24B', '#FFFDF8'], ['#187A18', '#FFC24B', '#FFFDF8'], ['#2B3A78', '#F7E3CF', '#FFC24B'], ['#FFFDF8', '#A74916', '#187A18'], ['#FFC24B', '#5A2A0C', '#A74916'], ['#2A251E', '#FFC24B', '#C4602C']]

/** Clés de texte des coiffes, dans l'ordre des nombres. */
export const COIFFES = ['court', 'afro', 'chignon', 'tresses', 'foulard', 'bonnet', 'rase', 'nattes', 'voile', 'casquette', 'locks', 'tires'] as const
/** Le lieu dessiné derrière un visage : 0 = une couleur seule. */
export const LIEUX_PORTRAIT = ['', 'ecole', 'quartier', 'ville', 'pirogue', 'conte', 'foot', 'brousse', 'marche', 'cote', 'mont', 'troupe', 'livres', 'palabre'] as const
export const PORTRAIT_DEPART: Portrait = { s: 1, h: 1, t: 1, f: 0, c: 0, m: 1 }

/** Un visage au hasard (« Au hasard »). */
export const portraitAuHasard = (): Portrait => {
  const n = (max: number) => Math.floor(Math.random() * max)
  const oui = (chance: number) => (Math.random() < chance ? 1 : 0)
  return { s: n(5), h: n(12), t: n(6), f: n(6), c: n(4), d: oui(0.4) ? n(14) : 0, m: oui(0.7), l: oui(0.2), b: oui(0.2), e: oui(0.4), n: oui(0.2), w: oui(0.15) }
}

const trois = (liste: string[][], i: number | undefined) => (liste[i ?? 0] ?? liste[0]!) as [string, string, string]
const repete = (n: number, f: (i: number) => string) => Array.from({ length: n }, (_, i) => f(i)).join('')
const trait = (d: string, couleur: string, l: number, plus = '') => `<path d="${d}" stroke="${couleur}" stroke-width="${l}" fill="none" stroke-linecap="round"${plus}/>`

/** La coiffe : ce qui passe derrière la tête, puis ce qui passe devant. */
function coiffe(h: number, peau: string, noir: string, reflet: string, [t1, t2, t3]: [string, string, string]): [string, string] {
  const calotte = `<path d="M94 152C82 72 218 72 206 152C203 126 190 112 150 111C110 112 97 126 94 152Z" fill="${noir}"/>`
  const meches = (locks: boolean) => `<path d="M86 160C70 62 230 62 214 160Z" fill="${noir}"/>` + repete(8, (n) => {
    const i = n >> 1
    const cote = n % 2 ? 1 : -1
    const x = 150 + cote * (50 + i * (locks ? 11 : 9))
    const y = locks ? 262 - i * 9 : 306 - i * 8
    return trait(`M${x} 120Q${x + cote * 7} 200 ${x + cote * 3} ${y}`, i % 2 ? reflet : noir, locks ? 12 : 9)
      + `<circle cx="${x + cote * 3}" cy="${y - (locks ? 26 : 4)}" r="5" fill="${i % 2 ? t2 : '#FFC24B'}"/>`
  })
  switch (h) {
    case 0: return ['', calotte]
    case 1: return [`<ellipse cx="150" cy="116" rx="80" ry="76" fill="${noir}"/>` + repete(17, (i) => {
      const a = 2.55 + i * 4.33 / 16
      return `<circle cx="${(150 + 74 * Math.cos(a)).toFixed(1)}" cy="${(116 + 70 * Math.sin(a)).toFixed(1)}" r="${i % 2 ? 25 : 20}" fill="${noir}"/>`
    }) + trait('M96 82Q116 56 146 52M84 106Q88 92 94 86M168 54Q186 58 198 70', reflet, 6), calotte]
    case 2: return [`<circle cx="150" cy="54" r="38" fill="${noir}"/><circle cx="138" cy="44" r="16" fill="${reflet}" opacity=".6"/>`, `${calotte}<path d="M121 82Q150 96 179 82L176 94Q150 107 124 94Z" fill="${t2}"/>`]
    case 3: return [meches(false), calotte + trait('M150 84V111M128 88Q124 100 122 113M172 88Q176 100 178 113', peau, 2)]
    case 4: return [
      `<path d="M196 66C236 20 268 44 244 74C274 78 262 116 214 106Z" fill="${t2}"/>${trait('M204 84Q234 62 246 72M210 96Q236 88 250 92', t1, 3)}`,
      `<path d="M88 142C62 66 104 26 156 34C214 32 240 84 212 142C190 108 110 108 88 142Z" fill="${t1}"/>${trait('M92 128C110 74 160 52 212 66M88 104C112 58 150 42 190 44M104 116C130 88 176 78 217 98', t2, 5)}<path d="M88 142C110 104 190 104 212 142C190 118 110 118 88 142Z" fill="${t3}"/>`,
    ]
    case 5: return ['', `${calotte}<path d="M95 126C90 62 210 62 205 126Q150 104 95 126Z" fill="${t1}"/><path d="M95 126Q150 104 205 126L204 110Q150 88 96 110Z" fill="${t2}"/>`
      + [[108, 111], [126, 105], [145, 102], [164, 104], [183, 109]].map(([x, y]) => `<path d="M${x} ${y}l5 -6 5 6 -5 6Z" fill="${t1}"/>`).join('') + trait('M116 86Q150 70 184 86', t2, 3)]
    case 6: return ['', trait('M112 116Q130 100 150 99', '#fff', 5, ' opacity=".18"')]
    case 7: return ['', calotte + trait('M150 92V112M136 93Q133 103 132 113M164 93Q167 103 168 113M122 97Q115 108 113 120M178 97Q185 108 187 120M108 107Q101 118 100 132M192 107Q199 118 200 132', peau, 2.4)]
    case 8: return ['', `<path fill-rule="evenodd" d="M76 190C56 64 244 64 224 190C226 240 252 268 262 318Q150 372 38 318C48 268 74 240 76 190ZM101 152C101 204 118 240 150 242C182 240 199 204 199 152C199 98 101 98 101 152Z" fill="${t1}"/>${trait('M112 246Q150 278 216 236M96 262Q150 306 232 256M84 288Q150 330 240 284', t2, 3.5, ' opacity=".85"')}`]
    case 9: return ['', `${calotte}<path d="M94 122C88 58 212 58 206 122Q150 104 94 122Z" fill="${t1}"/>${trait('M150 72V108M118 84Q110 98 108 116M182 84Q190 98 192 116', t2, 2.5)}<path d="M88 124Q150 100 212 124Q224 138 204 139Q150 122 96 139Q76 138 88 124Z" fill="${t2}"/><circle cx="150" cy="70" r="5" fill="${t2}"/>`]
    case 10: return [meches(true), calotte]
    default: return [`<circle cx="212" cy="112" r="25" fill="${noir}"/>${trait('M200 98Q214 104 224 124', reflet, 3)}`, calotte + trait('M104 112Q144 86 200 106M100 126Q130 98 186 98', reflet, 2.5)]
  }
}

function tenue(c: number, [t1, t2, t3]: [string, string, string]): string {
  if (c === 1) return `<path d="M112 268L150 350L188 268L176 262L150 318L124 262Z" fill="${t2}"/>${trait('M106 272L150 366L194 272', t3, 3)}<circle cx="150" cy="332" r="4" fill="${t1}"/>`
  if (c === 2) return repete(45, i => `<path d="M${(i % 9) * 38 + (Math.floor(i / 9) % 2) * 19 - 8} ${276 + Math.floor(i / 9) * 20}l8 -8 8 8 -8 8Z" fill="${Math.floor(i / 9) % 2 ? t2 : t3}"/>`)
  if (c === 3) return `<path d="M112 264L150 360L188 264Z" fill="#FFFDF8"/><path d="M104 266L122 258L150 300L128 326ZM196 266L178 258L150 300L172 326Z" fill="${t2}"/>`
  return repete(4, i => `<rect y="${284 + i * 22}" width="300" height="11" fill="${i % 2 ? t3 : t2}"/>` + repete(12, j => `<path d="M${j * 26 - 4} ${305 + i * 22}l13 -9 13 9Z" fill="${t3}" opacity=".9"/>`))
}

/** L'intérieur du SVG (viewBox 0 0 300 340). `id` : unique dans la page, pour la découpe des épaules. */
export function dessinerPortrait(p: Portrait, id: string): string {
  const [s, ombre, levre] = trois(PEAU, p.s)
  const [f1, f2, f3] = trois(FOND, p.f)
  const tissu = trois(TISSU, p.t)
  const [derriere, devant] = coiffe(p.h, s, p.w ? '#D8D2C8' : '#1D1512', p.w ? '#B9B2A6' : '#3A2C25', tissu)
  const poil = p.w ? '#CFC8BC' : '#1D1512'
  const lieu = LIEUX_PORTRAIT[p.d ?? 0]
  const feuille = (x: number, y: number, a: number, z: number) => `<g transform="translate(${x} ${y}) rotate(${a}) scale(${z})"><path d="M0 0C-24 -34 -20 -78 0 -112C20 -78 24 -34 0 0Z"/>${trait('M0 0V-96M0 -28L-11 -44M0 -28L11 -44M0 -54L-11 -70M0 -54L11 -70', f1, 2.5)}</g>`
  const feuilles = feuille(28, 300, -26, 1.15) + feuille(10, 250, 8, 1) + feuille(52, 312, 16, 0.8)
  const fond = lieu
    ? `<image href="/afroconnect/scenes/${lieu}.svg" width="300" height="346" preserveAspectRatio="xMidYMid slice"/><circle cx="150" cy="170" r="128" fill="${f2}" opacity=".62"/>`
    : `<circle cx="150" cy="160" r="130" fill="${f2}"/><g fill="${f3}">${feuilles}<g transform="translate(300 0) scale(-1 1)">${feuilles}</g></g>`
  const collier = p.n
    ? repete(11, (i) => {
        const a = Math.PI * i / 10
        return `<circle cx="${(150 - 36 * Math.cos(a)).toFixed(1)}" cy="${(266 + 31 * Math.sin(a)).toFixed(1)}" r="${i === 5 ? 7.5 : 5}" fill="${['#FFC24B', '#FFFDF8', '#C4602C'][i % 3]}"/>`
      })
    : ''
  const bouche = p.m
    ? `<path d="M127 205Q138 200 150 204Q162 200 173 205Q167 226 150 226Q133 226 127 205Z" fill="${levre}"/><path d="M133 208Q150 212 167 208Q162 219 150 219Q138 219 133 208Z" fill="#FFFDF8"/>${trait('M122 200Q124 204 127 205M178 200Q176 204 173 205', ombre, 2.5)}`
    : `<path d="M129 209Q140 202 150 206Q160 202 171 209Q160 221 150 221Q140 221 129 209Z" fill="${levre}"/>${trait('M127 208Q138 212 150 211Q162 212 173 208', ombre, 2.5)}`
  return `<defs><clipPath id="${id}"><path d="M14 346C16 304 60 283 122 268Q150 298 178 268C240 283 284 304 286 346Z"/></clipPath></defs>
<rect width="300" height="346" fill="${f1}"/>${fond}${derriere}
<path d="M123 212V274Q150 306 177 274V212Z" fill="${ombre}"/><path d="M123 226Q150 262 177 226V246Q150 280 123 246Z" fill="#000" opacity=".2"/>
<g clip-path="url(#${id})"><rect y="260" width="300" height="90" fill="${tissu[0]}"/>${tenue(p.c, tissu)}<path d="M14 346C16 304 60 283 100 273C66 296 56 320 54 346ZM286 346C284 304 240 283 200 273C234 296 244 320 246 346Z" fill="#000" opacity=".1"/></g>${collier}
<ellipse cx="96" cy="168" rx="9" ry="15" fill="${ombre}"/><ellipse cx="204" cy="168" rx="9" ry="15" fill="${ombre}"/>${p.e ? '<g fill="none" stroke="#FFC24B" stroke-width="4"><circle cx="94" cy="194" r="9"/><circle cx="206" cy="194" r="9"/></g>' : ''}
<path d="M97 150C97 84 203 84 203 150C204 192 194 221 173 237C160 246 140 246 127 237C106 221 96 192 97 150Z" fill="${s}"/>
<ellipse cx="117" cy="192" rx="14" ry="9" fill="${levre}" opacity=".38"/><ellipse cx="183" cy="192" rx="14" ry="9" fill="${levre}" opacity=".38"/>
${p.b ? `<path d="M96 168C97 218 113 254 150 256C187 254 203 218 204 168C199 193 188 198 173 197Q150 189 127 197C112 198 101 193 96 168Z" fill="${poil}"/>` : ''}${trait('M111 147Q124 137 140 144M160 144Q176 137 189 147', poil, 4.5)}
<path d="M114 163Q126 153 139 163Q126 171 114 163ZM161 163Q174 153 186 163Q174 171 161 163Z" fill="#FFFDF8"/><g fill="#4A2413"><circle cx="127" cy="162" r="5.4"/><circle cx="173" cy="162" r="5.4"/></g><g fill="#140C08"><circle cx="127" cy="162" r="2.9"/><circle cx="173" cy="162" r="2.9"/></g><g fill="#fff"><circle cx="129" cy="160" r="1.5"/><circle cx="175" cy="160" r="1.5"/></g>
${trait('M111 162Q125 149 140 163M160 163Q175 149 189 162', '#140C08', 3)}${trait('M115 155Q126 147 137 153M163 153Q174 147 185 155', ombre, 1.8)}${trait('M146 166Q145 176 142 182', ombre, 2, ' opacity=".6"')}${trait('M142 182Q137 190 144 192Q150 196 156 192Q163 190 158 182', ombre, 3)}${bouche}${devant}
${p.l ? `<g fill="none" stroke="${p.f === 4 || p.s < 2 ? '#FFC24B' : '#2A251E'}" stroke-width="4"><circle cx="126" cy="163" r="20"/><circle cx="174" cy="163" r="20"/><path d="M146 161Q150 157 154 161M106 159L97 155M194 159L203 155"/></g>` : ''}`
}
