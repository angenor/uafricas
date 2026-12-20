import { ETAT } from './services.js';
import { CONFIRME, accords } from './dictionnaire.js';

// La même enveloppe que Codimoi et Afripulse : en-tête AfricanS, barre de l'application, aide, compte, contribution.
const APPORTS = [
  { id: 'voix', nom: 'Une voix', dit: 'Enregistrer un aîné, un mot, un chant', icone: 'transmettre', va: 'transmettre', pts: 20 },
  { id: 'salle', nom: 'Une salle', dit: 'Proposer une leçon, une causerie ou un atelier', icone: 'rencontrer', va: 'salle', pts: 15 },
  { id: 'alliance', nom: 'Une alliance', dit: 'Ajouter des cousins à plaisanterie', icone: 'alliances', va: 'alliances', pts: 10 },
  { id: 'mot', nom: 'Un mot', dit: 'Remplir le dictionnaire de ta langue', icone: 'livre', va: 'dictionnaire', pts: 5 },
  { id: 'ressource', nom: 'Une ressource', dit: 'Document, lexique, vidéo ou lien', icone: 'apprendre', va: 'deposer', pts: 10 },
  { id: 'garde', nom: 'Du temps', dit: 'Aider une langue, relire des mots', icone: 'mentor', va: 'langues', pts: 10 },
];
// Les points viennent à la publication ou à la confirmation, jamais à l'envoi. Le serveur refait ce calcul.
const estPublie = (x) => x.statut === 'publiee';
const mesPoints = () => ETAT.voix.filter(estPublie).length * 20 + ETAT.creees.length * 15 + ETAT.alliances.filter(estPublie).length * 10 + ETAT.depots.filter(estPublie).length * 10 + ETAT.dico.filter((m) => estPublie(m) || accords(m) >= CONFIRME).length * 5 + ETAT.mots.filter(estPublie).length * 5 + ETAT.collier.length + Object.values(ETAT.avis).filter(Boolean).length;
const ETATS_ENVOI = { attente: 'En relecture', publiee: 'Publié', refusee: 'Non retenu' };

export { APPORTS, estPublie, mesPoints, ETATS_ENVOI };
