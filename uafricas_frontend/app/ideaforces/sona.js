// Le dessin d'une idée, inspiré des sona : des points, et une seule ligne qui passe autour de chacun.
// Plus l'idée a de forces (1 à 6), plus la grille grandit. Le même texte donne toujours le même dessin.
// Côtés premiers entre eux : la ligne de base est unique. Les « miroirs » la font varier, on ne garde que ceux qui la laissent unique.
const GRILLES_SONA = [[1, 2], [2, 3], [3, 4], [4, 5], [5, 6], [5, 7]];
const dessinsSona = {};

function ligneSona(m, n, miroirs) {
  const l = 2 * m, h = 2 * n, points = [];
  let x = 1, y = 0, dx = 1, dy = 1;
  do {
    points.push([x, y]);
    x += dx; y += dy;
    if (x === 0 || x === l) dx = -dx;
    else if (y === 0 || y === h) dy = -dy;
    else if (miroirs[x + '-' + y] === 'v') dx = -dx;
    else if (miroirs[x + '-' + y] === 'h') dy = -dy;
  } while (!(x === 1 && y === 0 && dx === 1 && dy === 1) && points.length <= 4 * m * n);
  return points.length === 4 * m * n ? points : null;   // 4 passages par point : tout est relié
}

function dessinerSona(cle, forces) {
  const nom = cle + '|' + forces;
  if (dessinsSona[nom]) return dessinsSona[nom];
  const [m, n] = GRILLES_SONA[Math.min(6, Math.max(1, forces)) - 1];
  let graine = 7;
  for (const c of String(cle)) graine = (graine * 31 + c.charCodeAt(0)) >>> 0;
  const hasard = (max) => { graine = (Math.imul(graine, 1664525) + 1013904223) >>> 0; return Math.floor(graine / 4294967296 * max); };
  const miroirs = {};
  // Chaque miroir a son jumeau de l'autre côté : le dessin reste symétrique.
  for (let essai = 0; essai < m * n * 3; essai++) {
    const x = 1 + hasard(2 * m - 1), y = 1 + hasard(2 * n - 1);
    if ((x + y) % 2 === 0) continue;
    const a = x + '-' + y, b = (2 * m - x) + '-' + (2 * n - y), sens = x % 2 ? 'h' : 'v';
    if (miroirs[a] || Object.keys(miroirs).length >= m * n / 3) continue;
    miroirs[a] = miroirs[b] = sens;
    if (!ligneSona(m, n, miroirs)) { delete miroirs[a]; delete miroirs[b]; }
  }
  const p = ligneSona(m, n, miroirs), e = 20, milieu = (a, b) => (a[0] + b[0]) / 2 * e + ' ' + (a[1] + b[1]) / 2 * e;
  const trace = 'M' + milieu(p[p.length - 1], p[0]) + p.map((q, i) => 'Q' + q[0] * e + ' ' + q[1] * e + ' ' + milieu(q, p[(i + 1) % p.length])).join('') + 'Z';
  let ronds = '';
  for (let i = 0; i < m; i++) for (let k = 0; k < n; k++) ronds += `<circle cx="${(2 * i + 1) * e}" cy="${(2 * k + 1) * e}" r="4.2"></circle>`;
  return dessinsSona[nom] = `<svg class="sona" aria-hidden="true" viewBox="-6 -6 ${2 * m * e + 12} ${2 * n * e + 12}"><path pathLength="1" d="${trace}"></path>${ronds}</svg>`;
}

export { GRILLES_SONA, dessinsSona, ligneSona, dessinerSona };
