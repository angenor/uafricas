const MENU = [{ id: 'langues', nom: 'Langues', icone: 'sym-langues' }, { id: 'transmettre', nom: 'Transmettre', icone: 'sym-transmettre' }, { id: 'decouvrir', nom: 'Découvrir', icone: 'sym-decouvrir' }];
// Les écrans rangés sous une entrée du menu
const SOUS = { langue: 'langues', alliances: 'decouvrir', academie: 'decouvrir', observatoire: 'decouvrir', relecture: '', dictionnaire: 'transmettre', deposer: 'transmettre', contribuer: 'transmettre', collier: '', jouer: '', parcours: 'langues', village: 'decouvrir' };
const PAGES = [...MENU.map((m) => m.id), ...Object.keys(SOUS), 'village', 'collier', 'parcours', 'accueil'];

export { MENU, SOUS, PAGES };
