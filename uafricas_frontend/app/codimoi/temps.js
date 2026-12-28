// La règle du temps et la carte de « Temps et lieux » : conversions, sans état.
export const surCarte = (lon, lat) => [6.202 * lon + 116.2, 250.4 - 6.293 * lat];
export const versMonde = (x, y) => [(x - 116.2) / 6.202, (250.4 - y) / 6.293];
export const distanceKm = (a, b, c, d) => { const r = Math.PI / 180, h = Math.sin((d - b) * r / 2) ** 2 + Math.cos(b * r) * Math.cos(d * r) * Math.sin((c - a) * r / 2) ** 2; return 12742 * Math.asin(Math.sqrt(h)); };
// La règle du temps donne plus de place aux siècles les mieux remplis.
export const REPERES = [[-3100, 0], [-1000, 12], [0, 22], [800, 34], [1200, 48], [1500, 64], [1800, 84], [2026, 100]];
export const position = (an) => { for (let i = 1; i < REPERES.length; i++) if (an <= REPERES[i][0]) { const [a, p] = REPERES[i - 1], [b, q] = REPERES[i]; return Math.max(0, p + (q - p) * (an - a) / (b - a)); } return 100; };
export const anneeA = (x) => { for (let i = 1; i < REPERES.length; i++) if (x <= REPERES[i][1]) { const [a, p] = REPERES[i - 1], [b, q] = REPERES[i]; return Math.round(a + (b - a) * (x - p) / (q - p)); } return 2026; };
export const direAn = (an) => (an < 0 ? `${-an} av. n. è.` : an === 0 ? 'an 1' : `${an}`);
export const romain = (n) => [[10, 'X'], [9, 'IX'], [5, 'V'], [4, 'IV'], [1, 'I']].reduce((r, [v, s]) => { while (n >= v) { r += s; n -= v; } return r; }, '');
export const direSiecle = (an) => { const n = Math.max(1, Math.ceil(Math.abs(an) / 100)); return `${romain(n)}${n === 1 ? 'er' : 'e'} siècle${an < 0 ? ' avant notre ère' : ''}`; };

export const GRADUATIONS = [-3000, -1000, 1, 500, 1000, 1200, 1400, 1600, 1800, 1900, 2000];
