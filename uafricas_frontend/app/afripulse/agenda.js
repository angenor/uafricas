// Les grands rendez-vous du continent. mois : de 0 (janvier) à 11. quand : période habituelle, à confirmer chaque année.
// genre : festival, culture, memoire, nature. À relire par l'équipe Afripulse.
const AGENDA = [
  { id: 'vodun', nom: 'Vodun Days', pays: 'bj', ville: 'Ouidah', mois: 0, quand: 'Vers le 10 janvier', genre: 'memoire', texte: 'Cérémonies, masques et concerts, de la ville jusqu’à la plage.' },
  { id: 'timkat', nom: 'Timkat', pays: 'et', ville: 'Gondar et Lalibela', mois: 0, quand: '19 ou 20 janvier', genre: 'culture', texte: 'L’Épiphanie orthodoxe : processions, chants et bain sacré.' },
  { id: 'busara', nom: 'Sauti za Busara', pays: 'tz', ville: 'Zanzibar', mois: 1, quand: 'Février', genre: 'festival', texte: 'Les musiques d’Afrique de l’Est dans le vieux fort.' },
  { id: 'mindelo', nom: 'Carnaval de Mindelo', pays: 'cv', ville: 'Mindelo', mois: 1, quand: 'Février ou début mars', genre: 'festival', texte: 'Le grand carnaval de l’archipel.' },
  { id: 'fespaco', nom: 'FESPACO', pays: 'bf', ville: 'Ouagadougou', mois: 1, quand: 'Fin février, années impaires', genre: 'culture', texte: 'Le grand rendez-vous du cinéma africain.' },
  { id: 'jazzcap', nom: 'Cape Town Jazz Festival', pays: 'za', ville: 'Le Cap', mois: 2, quand: 'Mars ou avril', genre: 'festival', texte: 'Le jazz au pied de la montagne de la Table.' },
  { id: 'femua', nom: 'FEMUA', pays: 'ci', ville: 'Abidjan', mois: 3, quand: 'Avril ou mai', genre: 'festival', texte: 'Le festival d’Anoumabo, créé par le groupe Magic System.' },
  { id: 'sables', nom: 'Marathon des Sables', pays: 'ma', ville: 'Sud marocain', mois: 3, quand: 'Avril', genre: 'nature', texte: 'Environ 250 km à pied dans le Sahara.' },
  { id: 'jazzstlouis', nom: 'Jazz à Saint-Louis', pays: 'sn', ville: 'Saint-Louis', mois: 4, quand: 'Mai ou juin', genre: 'festival', texte: 'Le jazz retrouve ses racines, sur l’île.' },
  { id: 'dakart', nom: 'Dak’Art', pays: 'sn', ville: 'Dakar', mois: 4, quand: 'Années paires, dates variables', genre: 'culture', texte: 'La biennale de l’art africain contemporain.' },
  { id: 'gnaoua', nom: 'Festival Gnaoua', pays: 'ma', ville: 'Essaouira', mois: 5, quand: 'Juin', genre: 'festival', texte: 'Les maîtres gnaoua jouent avec le monde entier.' },
  { id: 'evala', nom: 'Evala', pays: 'tg', ville: 'Région de Kara', mois: 6, quand: 'Juillet', genre: 'culture', texte: 'Les luttes d’initiation des jeunes Kabyè.' },
  { id: 'panafest', nom: 'PANAFEST', pays: 'gh', ville: 'Cape Coast et Elmina', mois: 6, quand: 'Fin juillet, années impaires', genre: 'memoire', texte: 'Théâtre, veillées et marches des diasporas.' },
  { id: 'migration', nom: 'La grande migration', pays: 'ke', ville: 'Masai Mara', mois: 7, quand: 'De juillet à octobre', genre: 'nature', texte: 'Les gnous et les zèbres traversent la rivière Mara.' },
  { id: 'osun', nom: 'Osun-Osogbo', pays: 'ng', ville: 'Osogbo', mois: 7, quand: 'Août', genre: 'culture', texte: 'Pèlerinage yoruba dans la forêt sacrée.' },
  { id: 'umhlanga', nom: 'Umhlanga', pays: 'sz', ville: 'Ludzidzini', mois: 7, quand: 'Fin août, début septembre', genre: 'culture', texte: 'La danse des roseaux, une grande fête royale.' },
  { id: 'kwita', nom: 'Kwita Izina', pays: 'rw', ville: 'Kinigi', mois: 8, quand: 'Septembre', genre: 'nature', texte: 'On donne leur nom aux bébés gorilles.' },
  { id: 'meskel', nom: 'Meskel', pays: 'et', ville: 'Addis-Abeba', mois: 8, quand: '27 ou 28 septembre', genre: 'culture', texte: 'La fête de la Vraie Croix et ses grands feux.' },
  { id: 'cure', nom: 'Cure salée', pays: 'ne', ville: 'In-Gall', mois: 8, quand: 'Septembre', genre: 'culture', texte: 'Le rassemblement des éleveurs touaregs et peuls.' },
  { id: 'abou', nom: 'Le soleil d’Abou Simbel', pays: 'eg', ville: 'Abou Simbel', mois: 9, quand: '22 octobre et 22 février', genre: 'culture', texte: 'À l’aube, le soleil éclaire les statues au fond du temple.' },
  { id: 'carthage', nom: 'Cinéma à Carthage', pays: 'tn', ville: 'Tunis', mois: 9, quand: 'D’octobre à décembre', genre: 'culture', texte: 'Les Journées cinématographiques, nées en 1966.' },
  { id: 'lamu', nom: 'Festival culturel de Lamu', pays: 'ke', ville: 'Lamu', mois: 10, quand: 'Novembre', genre: 'festival', texte: 'Courses de boutres et poésie swahilie.' },
  { id: 'ngondo', nom: 'Ngondo', pays: 'cm', ville: 'Douala', mois: 11, quand: 'Début décembre', genre: 'culture', texte: 'La fête des peuples de l’eau, sur le Wouri.' },
  { id: 'afrofuture', nom: 'AfroFuture', pays: 'gh', ville: 'Accra', mois: 11, quand: 'Fin décembre', genre: 'memoire', texte: 'La fin d’année des diasporas : musique, mode, retrouvailles.' },
  { id: 'douz', nom: 'Festival du Sahara', pays: 'tn', ville: 'Douz', mois: 11, quand: 'Décembre', genre: 'culture', texte: 'Courses de dromadaires et chants du désert.' },
];
const GENRES_AGENDA = { festival: 'Festival', culture: 'Culture', memoire: 'Mémoire et diaspora', nature: 'Nature' };

export { AGENDA, GENRES_AGENDA };
