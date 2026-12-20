import { simplifier } from './etoffe.js';
import { SOURCES, NOTIONS } from './contenus.js';
import { note } from './jeux.js';

// L'Académie Crezbafuli : une langue africaine commune, construite avec le public.
// Le comité directeur sera communiqué par AfricanS : ne rien inventer, garder l'emplacement.
const COMITE = [];
// Gouvernance : propositions à adopter (rien n'est encore décidé).
const GOUV = {
  academie: { titre: 'L’Académie', note: 'Proposition', compo: [['livre', 'Linguistes', 'Un par grande famille de langues'], ['bulles', 'Lexicographes', 'Ils écrivent le dictionnaire commun'], ['apprendre', 'Enseignants', 'Ils testent les mots en classe'], ['jouer', 'Jeunes', 'Ils font vivre la langue en ligne']],
    criteres: ['Parler au moins deux langues africaines', 'Une compétence reconnue en langues', 'L’équilibre des cinq régions, de la diaspora, des femmes et des hommes', 'L’indépendance : aucune attache partisane', 'Un mandat de 4 ans, renouvelable une fois'] },
  comite: { titre: 'Le comité directeur', note: 'Proposition', compo: [['langues', '6 régions', 'Nord, Ouest, Centre, Est, Austral et la diaspora'], ['sym-academie', 'L’Académie', 'Sa présidente ou son président'], ['sym-alliances', 'L’ACALAN', 'L’Académie africaine des langues de l’Union africaine'], ['jouer', 'Une voix jeune', 'Moins de 30 ans'], ['cercle', 'La société civile', 'Associations et communautés']],
    criteres: ['11 membres au plus', 'Décisions publiées sur la plateforme', 'Avis public avant chaque décision importante'] },
};
// Services de langue nationaux, adresses relevées le 2026-12-19. Sans adresse : site officiel non trouvé.
const SERVICES_LANGUE = [['ZA', 'Afrique du Sud', 'PanSALB, Conseil des langues', 'https://www.pansalb.org'], ['DZ', 'Algérie', 'Haut Commissariat à l’Amazighité', 'https://www.hcamazighite.dz'], ['GH', 'Ghana', 'Bureau of Ghana Languages', 'https://bgl.gov.gh'], ['HT', 'Haïti', 'Akademi Kreyòl Ayisyen', 'https://akademikreyol.net'], ['MG', 'Madagascar', 'Akademia Malagasy', 'https://akademia-malagasy.mg'], ['MA', 'Maroc', 'Institut royal de la culture amazighe', 'https://www.ircam.ma'], ['NG', 'Nigeria', 'Institut national des langues nigérianes', 'https://www.ninlan.edu.ng'], ['RW', 'Rwanda', 'Rwanda Cultural Heritage Academy', 'https://www.rwandaheritage.gov.rw'],
  ['ML', 'Mali', 'Académie malienne des langues', ''], ['SN', 'Sénégal', 'Direction de l’alphabétisation et des langues nationales', ''], ['TZ', 'Tanzanie', 'Baraza la Kiswahili la Taifa', ''], ['DJ', 'Corne de l’Afrique', 'Académie régionale de la langue somalie', '']];
const LIENS_UA = [['Union africaine', 'https://au.int/fr', 'sym-alliances'], ['ACALAN, Académie africaine des langues', 'https://acalan-au.org', 'sym-academie']]; // [{ nom, fonction, langues, region, photo }]
const ETAPES = [['Proposer', 'Chacun suggère une forme, une phrase ou une règle.'], ['Débattre', 'Les locuteurs des treize langues commentent et votent.'], ['Relire', 'Des linguistes vérifient le son, le sens et l’équilibre.'], ['Adopter', 'Le comité directeur publie la décision et ses raisons.']];
const PARTICIPER = [['transmettre', 'Dire un mot', 'Enregistrer comment votre langue nomme une chose', 'transmettre'], ['academie', 'Proposer une forme', 'Choisir un mot de départ et le transformer', 'etabli'], ['rencontrer', 'Venir en séance', 'Une séance publique en visioconférence chaque mois', 'langues'], ['apprendre', 'Relire', 'Vérifier un mot dans votre langue', 'relire']];
// D'où vient chaque proposition ? Sert à équilibrer les emprunts.
const origine = (forme) => { const f = simplifier(forme); for (const n of NOTIONS) for (let i = 0; i < n.mots.length; i++) { const m = simplifier(n.mots[i].split('|').pop()); if (m.length > 1 && (f === m || (m.length > 3 && f.startsWith(m.slice(0, 4))))) return SOURCES[i][0]; } return null; };

export { COMITE, GOUV, SERVICES_LANGUE, LIENS_UA, ETAPES, PARTICIPER, origine };
