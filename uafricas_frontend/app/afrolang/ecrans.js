import { traduire } from './langues.js';
import { ETAT, COMMUNS } from './services.js';

// Les écrans d'AfroLang. ETAT et COMMUNS viennent de services.js.
const direQuand = (m) => { if (m <= 0) return traduire('En cours'); if (m < 60) return `Dans ${m} min`; const d = new Date(Date.now() + m * 6e4); d.setMinutes(Math.round(d.getMinutes() / 10) * 10); const h = d.toLocaleTimeString('fr-FR', { hour: '2-digit', minute: '2-digit' }).replace(':', ' h '); return d.toDateString() === new Date().toDateString() ? `Aujourd’hui, ${h}` : `${d.toLocaleDateString('fr-FR', { weekday: 'long' })}, ${h}`.replace(/^./, (c) => c.toUpperCase()); };
const toutesSalles = () => [...COMMUNS.salles, ...ETAT.creees].sort((a, b) => (a.publique ? 1 : 0) - (b.publique ? 1 : 0) || a.dans - b.dans);



// Découvrir : tout ce qui n'est pas quotidien, et les autres applications d'AfricanS.

// Cadres de la carte : longitudes puis latitudes, sans aucune frontière.
const ZONES = [['Toute la carte', null], ['Ouest', [-18, 16, 3, 22]], ['Nord', [-18, 38, 18, 38]], ['Centre', [7, 32, -14, 14]], ['Est', [28, 52, -12, 19]], ['Sud', [10, 51, -36, -8]], ['Amériques', [-95, -44, -8, 40]]];
// Les 54 États d'Afrique membres de l'ONU. Les autres pays et territoires sont ceux de la diaspora (et La Réunion, Mayotte…).
const AFRIQUE_ONU = 'DZ AO BJ BW BF BI CV CM CF TD KM CG CD CI DJ EG GQ ER SZ ET GA GM GH GN GW KE LS LR LY MG MW ML MR MU MA MZ NA NE NG RW ST SN SC SL SO ZA SS SD TZ TG TN UG ZM ZW'.split(' ');

const PLANTES = ["<path d=\"M8 40h32\" stroke=\"#6B4A2B\" stroke-width=\"3\" stroke-linecap=\"round\"/><ellipse cx=\"24\" cy=\"34\" rx=\"6\" ry=\"4.500\" fill=\"#BFAE90\"/><path d=\"M24 30c0-4 2-6 5-7\" fill=\"none\" stroke=\"#A89878\" stroke-width=\"2\" stroke-dasharray=\"2 3\" stroke-linecap=\"round\"/>","<path d=\"M8 40h32\" stroke=\"#6B4A2B\" stroke-width=\"3\" stroke-linecap=\"round\"/><path d=\"M24 40V22\" stroke=\"#6B4A2B\" stroke-width=\"3\" stroke-linecap=\"round\"/><path d=\"M24 24c-1-7 4-12 11-12 0 7-4 12-11 12z\" fill=\"#B3261E\"/><circle cx=\"14\" cy=\"14\" r=\"1.800\" fill=\"#B3261E\" opacity=\".5\"/>","<path d=\"M8 40h32\" stroke=\"#6B4A2B\" stroke-width=\"3\" stroke-linecap=\"round\"/><path d=\"M24 40c0-10 4-16 10-20\" fill=\"none\" stroke=\"#6B4A2B\" stroke-width=\"3\" stroke-linecap=\"round\"/><path d=\"M29 24c-7 1-12-3-13-9 7-1 12 3 13 9z\" fill=\"#FF8746\"/><path d=\"M34 20c2-6 6-8 10-8-1 5-5 8-10 8z\" fill=\"#FF8746\"/><path d=\"M12 30l-2 5\" stroke=\"#FF8746\" stroke-width=\"3\" stroke-linecap=\"round\"/>","<path d=\"M8 40h32\" stroke=\"#6B4A2B\" stroke-width=\"3\" stroke-linecap=\"round\"/><path d=\"M24 40V16\" stroke=\"#6B4A2B\" stroke-width=\"3\" stroke-linecap=\"round\"/><path d=\"M24 30c-9 0-13-5-13-11 8 0 13 4 13 11zM24 24c8 0 12-5 12-11-7 0-12 4-12 11z\" fill=\"#FFC24B\"/><path d=\"M24 17c-3-4-1-9 0-11 2 3 3 7 0 11z\" fill=\"#E0A21E\"/>","<path d=\"M6 42h36\" stroke=\"#6B4A2B\" stroke-width=\"3\" stroke-linecap=\"round\"/><path d=\"M24 42V24M24 32l-6-5M24 29l6-5\" stroke=\"#6B4A2B\" stroke-width=\"3.400\" stroke-linecap=\"round\"/><circle cx=\"24\" cy=\"16\" r=\"11\" fill=\"#187A18\"/><circle cx=\"15\" cy=\"21\" r=\"7\" fill=\"#2E9A2E\"/><circle cx=\"33\" cy=\"21\" r=\"7\" fill=\"#2E9A2E\"/><circle cx=\"20\" cy=\"12\" r=\"2\" fill=\"#FFC24B\"/><circle cx=\"29\" cy=\"17\" r=\"2\" fill=\"#FFC24B\"/><path d=\"M36 42v-5\" stroke=\"#187A18\" stroke-width=\"2.400\" stroke-linecap=\"round\"/><path d=\"M36 38c-3 0-4-2-4-4 3 0 4 2 4 4zM36 38c3 0 4-2 4-4-3 0-4 2-4 4z\" fill=\"#2E9A2E\"/>"];

export { direQuand, toutesSalles, ZONES, AFRIQUE_ONU, PLANTES };
