// Les pays des communautés afrodescendantes et des grandes diasporas africaines, hors d'Afrique.
// Pour ajouter un pays : une ligne ici (avec son code ISO), puis refaire donnees/carte.js.
//
//  type 'afro'     : communauté afrodescendante ancienne.
//  type 'diaspora' : population importante venue d'Afrique plus récemment.
//  au              : « au Brésil », « en Colombie »…
//  villes          : [nom, longitude, latitude]. La première sert de point de départ sur la carte.

const REGIONS = [
  { id: 'nord', nom: 'Amérique du Nord' },
  { id: 'centrale', nom: 'Amérique centrale' },
  { id: 'caraibes', nom: 'Caraïbes' },
  { id: 'sud', nom: 'Amérique du Sud' },
  { id: 'europe', nom: 'Europe' },
  { id: 'orient', nom: 'Moyen-Orient' },
  { id: 'asie', nom: 'Asie et océans' },
];

const TYPES_COMMUNAUTE = [
  { id: 'afro', nom: 'Communauté afrodescendante', pluriel: 'Communautés afrodescendantes' },
  { id: 'diaspora', nom: 'Grande diaspora', pluriel: 'Grandes diasporas' },
];

const COMMUNAUTES = [
  { iso: '840', nom: 'États-Unis', au: 'aux', region: 'nord', type: 'afro', qui: 'Afro-Américains, Gullah Geechee, diasporas nigériane, éthiopienne et ghanéenne', villes: [['New York', -74, 40.7], ['Houston', -95.4, 29.8], ['Atlanta', -84.4, 33.7], ['Washington', -77, 38.9]] },
  { iso: '124', nom: 'Canada', au: 'au', region: 'nord', type: 'diaspora', qui: 'Diasporas d’Afrique et des Caraïbes, Afro-Néo-Écossais', villes: [['Montréal', -73.6, 45.5], ['Toronto', -79.4, 43.7], ['Halifax', -63.6, 44.6]] },
  { iso: '484', nom: 'Mexique', au: 'au', region: 'nord', type: 'afro', qui: 'Afro-Mexicains du Guerrero, d’Oaxaca et de Veracruz', villes: [['Veracruz', -96.1, 19.2]] },

  { iso: '084', nom: 'Belize', au: 'au', region: 'centrale', type: 'afro', qui: 'Créoles et Garifunas', villes: [['Belize City', -88.2, 17.5]] },
  { iso: '320', nom: 'Guatemala', au: 'au', region: 'centrale', type: 'afro', qui: 'Garifunas de Livingston', villes: [['Livingston', -88.75, 15.83]] },
  { iso: '340', nom: 'Honduras', au: 'au', region: 'centrale', type: 'afro', qui: 'Garifunas et Créoles de la côte nord', villes: [['La Ceiba', -86.8, 15.8]] },
  { iso: '222', nom: 'Salvador', au: 'au', region: 'centrale', type: 'afro', qui: 'Afro-Salvadoriens', villes: [['San Salvador', -89.2, 13.7]] },
  { iso: '558', nom: 'Nicaragua', au: 'au', region: 'centrale', type: 'afro', qui: 'Créoles et Garifunas de la côte caraïbe', villes: [['Bluefields', -83.77, 12]] },
  { iso: '188', nom: 'Costa Rica', au: 'au', region: 'centrale', type: 'afro', qui: 'Afro-Costariciens de Limón', villes: [['Limón', -83.03, 9.99]] },
  { iso: '591', nom: 'Panama', au: 'au', region: 'centrale', type: 'afro', qui: 'Congos et Afro-Antillais de Colón', villes: [['Colón', -79.9, 9.36]] },

  { iso: '332', nom: 'Haïti', au: 'en', region: 'caraibes', type: 'afro', qui: 'Peuple haïtien, première république noire en 1804', villes: [['Port-au-Prince', -72.3, 18.5]] },
  { iso: '192', nom: 'Cuba', au: 'à', region: 'caraibes', type: 'afro', qui: 'Afro-Cubains', villes: [['La Havane', -82.4, 23.1]] },
  { iso: '214', nom: 'République dominicaine', au: 'en', region: 'caraibes', type: 'afro', qui: 'Afro-Dominicains', villes: [['Saint-Domingue', -69.9, 18.5]] },
  { iso: '388', nom: 'Jamaïque', au: 'en', region: 'caraibes', type: 'afro', qui: 'Peuple jamaïcain et Marrons', villes: [['Kingston', -76.8, 18]] },
  { iso: '630', nom: 'Porto Rico', au: 'à', region: 'caraibes', type: 'afro', qui: 'Afro-Portoricains, notamment à Loíza', villes: [['Loíza', -65.88, 18.43]] },
  { iso: '044', nom: 'Bahamas', au: 'aux', region: 'caraibes', type: 'afro', qui: 'Peuple bahaméen', villes: [['Nassau', -77.35, 25.05]] },
  { iso: 'GP', nom: 'Guadeloupe', au: 'en', region: 'caraibes', type: 'afro', qui: 'Peuple guadeloupéen', villes: [['Pointe-à-Pitre', -61.53, 16.24]] },
  { iso: 'MQ', nom: 'Martinique', au: 'en', region: 'caraibes', type: 'afro', qui: 'Peuple martiniquais', villes: [['Fort-de-France', -61.1, 14.6]] },
  { iso: '212', nom: 'Dominique', au: 'à la', region: 'caraibes', type: 'afro', qui: 'Peuple dominiquais', villes: [['Roseau', -61.39, 15.3]] },
  { iso: '662', nom: 'Sainte-Lucie', au: 'à', region: 'caraibes', type: 'afro', qui: 'Peuple saint-lucien', villes: [['Castries', -61, 14]] },
  { iso: '670', nom: 'Saint-Vincent-et-les-Grenadines', au: 'à', region: 'caraibes', type: 'afro', qui: 'Peuple vincentais, terre d’origine des Garifunas', villes: [['Kingstown', -61.23, 13.16]] },
  { iso: '308', nom: 'Grenade', au: 'à la', region: 'caraibes', type: 'afro', qui: 'Peuple grenadien', villes: [['Saint-Georges', -61.75, 12.05]] },
  { iso: '052', nom: 'Barbade', au: 'à la', region: 'caraibes', type: 'afro', qui: 'Peuple barbadien', villes: [['Bridgetown', -59.6, 13.1]] },
  { iso: '028', nom: 'Antigua-et-Barbuda', au: 'à', region: 'caraibes', type: 'afro', qui: 'Peuple antiguayen et barbudien', villes: [['Saint John’s', -61.85, 17.12]] },
  { iso: '659', nom: 'Saint-Christophe-et-Niévès', au: 'à', region: 'caraibes', type: 'afro', qui: 'Peuple de Saint-Christophe-et-Niévès', villes: [['Basseterre', -62.7, 17.3]] },
  { iso: '780', nom: 'Trinité-et-Tobago', au: 'à', region: 'caraibes', type: 'afro', qui: 'Afro-Trinidadiens et Tobagoniens', villes: [['Port-d’Espagne', -61.5, 10.65]] },
  { iso: '531', nom: 'Curaçao', au: 'à', region: 'caraibes', type: 'afro', qui: 'Afro-Curaciens', villes: [['Willemstad', -68.93, 12.1]] },

  { iso: '076', nom: 'Brésil', au: 'au', region: 'sud', type: 'afro', qui: 'Afro-Brésiliens et Quilombolas', villes: [['Salvador de Bahia', -38.5, -12.9], ['Rio de Janeiro', -43.2, -22.9], ['São Paulo', -46.6, -23.5]] },
  { iso: '170', nom: 'Colombie', au: 'en', region: 'sud', type: 'afro', qui: 'Afro-Colombiens, Palenqueros et Raizales', villes: [['Carthagène', -75.5, 10.4], ['Cali', -76.5, 3.4]] },
  { iso: '862', nom: 'Venezuela', au: 'au', region: 'sud', type: 'afro', qui: 'Afro-Vénézuéliens, notamment à Barlovento', villes: [['Caracas', -66.9, 10.5]] },
  { iso: '218', nom: 'Équateur', au: 'en', region: 'sud', type: 'afro', qui: 'Afro-Équatoriens d’Esmeraldas et du Chota', villes: [['Esmeraldas', -79.65, 0.97]] },
  { iso: '604', nom: 'Pérou', au: 'au', region: 'sud', type: 'afro', qui: 'Afro-Péruviens, notamment à Chincha', villes: [['Lima', -77, -12]] },
  { iso: '068', nom: 'Bolivie', au: 'en', region: 'sud', type: 'afro', qui: 'Afro-Boliviens des Yungas', villes: [['La Paz', -68.1, -16.5]] },
  { iso: '152', nom: 'Chili', au: 'au', region: 'sud', type: 'afro', qui: 'Afro-Chiliens d’Arica', villes: [['Arica', -70.3, -18.5]] },
  { iso: '032', nom: 'Argentine', au: 'en', region: 'sud', type: 'afro', qui: 'Afro-Argentins, diasporas cap-verdienne et sénégalaise', villes: [['Buenos Aires', -58.4, -34.6]] },
  { iso: '858', nom: 'Uruguay', au: 'en', region: 'sud', type: 'afro', qui: 'Afro-Uruguayens, gardiens du candombe', villes: [['Montevideo', -56.2, -34.9]] },
  { iso: '600', nom: 'Paraguay', au: 'au', region: 'sud', type: 'afro', qui: 'Afro-Paraguayens de Kamba Cuá', villes: [['Asunción', -57.6, -25.3]] },
  { iso: '328', nom: 'Guyana', au: 'au', region: 'sud', type: 'afro', qui: 'Afro-Guyaniens', villes: [['Georgetown', -58.15, 6.8]] },
  { iso: '740', nom: 'Suriname', au: 'au', region: 'sud', type: 'afro', qui: 'Créoles et Marrons', villes: [['Paramaribo', -55.2, 5.85]] },
  { iso: 'GF', nom: 'Guyane', au: 'en', region: 'sud', type: 'afro', qui: 'Créoles et Bushinengués', villes: [['Cayenne', -52.3, 4.93]] },

  { iso: '250', nom: 'France', au: 'en', region: 'europe', type: 'diaspora', qui: 'Diasporas du Maghreb, d’Afrique de l’Ouest et d’Afrique centrale, Antillais', villes: [['Paris', 2.35, 48.85], ['Marseille', 5.4, 43.3], ['Lyon', 4.8, 45.75]] },
  { iso: '826', nom: 'Royaume-Uni', au: 'au', region: 'europe', type: 'diaspora', qui: 'Diasporas nigériane, ghanéenne et somalienne, Afro-Caribéens', villes: [['Londres', -0.1, 51.5], ['Birmingham', -1.9, 52.5]] },
  { iso: '056', nom: 'Belgique', au: 'en', region: 'europe', type: 'diaspora', qui: 'Diasporas congolaise, marocaine et rwandaise', villes: [['Bruxelles', 4.35, 50.85]] },
  { iso: '276', nom: 'Allemagne', au: 'en', region: 'europe', type: 'diaspora', qui: 'Diasporas marocaine, ghanéenne, nigériane et érythréenne', villes: [['Berlin', 13.4, 52.5]] },
  { iso: '380', nom: 'Italie', au: 'en', region: 'europe', type: 'diaspora', qui: 'Diasporas marocaine, égyptienne, sénégalaise et nigériane', villes: [['Rome', 12.5, 41.9]] },
  { iso: '724', nom: 'Espagne', au: 'en', region: 'europe', type: 'diaspora', qui: 'Diasporas marocaine, sénégalaise et équato-guinéenne', villes: [['Madrid', -3.7, 40.4]] },
  { iso: '620', nom: 'Portugal', au: 'au', region: 'europe', type: 'diaspora', qui: 'Diasporas cap-verdienne, angolaise et bissau-guinéenne', villes: [['Lisbonne', -9.1, 38.7]] },
  { iso: '528', nom: 'Pays-Bas', au: 'aux', region: 'europe', type: 'diaspora', qui: 'Afro-Surinamais, diasporas marocaine et ghanéenne', villes: [['Amsterdam', 4.9, 52.4]] },
  { iso: '756', nom: 'Suisse', au: 'en', region: 'europe', type: 'diaspora', qui: 'Diasporas érythréenne, congolaise et camerounaise', villes: [['Genève', 6.1, 46.2]] },
  { iso: '752', nom: 'Suède', au: 'en', region: 'europe', type: 'diaspora', qui: 'Diasporas somalienne, érythréenne et éthiopienne', villes: [['Stockholm', 18.1, 59.3]] },
  { iso: '578', nom: 'Norvège', au: 'en', region: 'europe', type: 'diaspora', qui: 'Diasporas somalienne et érythréenne', villes: [['Oslo', 10.75, 59.9]] },
  { iso: '208', nom: 'Danemark', au: 'au', region: 'europe', type: 'diaspora', qui: 'Diasporas somalienne et marocaine', villes: [['Copenhague', 12.6, 55.7]] },
  { iso: '246', nom: 'Finlande', au: 'en', region: 'europe', type: 'diaspora', qui: 'Diaspora somalienne', villes: [['Helsinki', 24.9, 60.2]] },
  { iso: '372', nom: 'Irlande', au: 'en', region: 'europe', type: 'diaspora', qui: 'Diaspora nigériane', villes: [['Dublin', -6.3, 53.3]] },
  { iso: '040', nom: 'Autriche', au: 'en', region: 'europe', type: 'diaspora', qui: 'Diasporas égyptienne et nigériane', villes: [['Vienne', 16.4, 48.2]] },
  { iso: '300', nom: 'Grèce', au: 'en', region: 'europe', type: 'diaspora', qui: 'Diasporas égyptienne et nigériane', villes: [['Athènes', 23.7, 38]] },

  { iso: '792', nom: 'Turquie', au: 'en', region: 'orient', type: 'afro', qui: 'Afro-Turcs de la région d’Izmir', villes: [['Izmir', 27.1, 38.4]] },
  { iso: '368', nom: 'Irak', au: 'en', region: 'orient', type: 'afro', qui: 'Afro-Irakiens de Bassora', villes: [['Bassora', 47.8, 30.5]] },
  { iso: '364', nom: 'Iran', au: 'en', region: 'orient', type: 'afro', qui: 'Afro-Iraniens de la côte du Golfe', villes: [['Bandar Abbas', 56.3, 27.2]] },
  { iso: '512', nom: 'Oman', au: 'à', region: 'orient', type: 'afro', qui: 'Omanais liés à Zanzibar et à la côte swahilie', villes: [['Mascate', 58.4, 23.6]] },
  { iso: '887', nom: 'Yémen', au: 'au', region: 'orient', type: 'afro', qui: 'Yéménites afrodescendants, diasporas somalienne et éthiopienne', villes: [['Aden', 45, 12.8]] },
  { iso: '682', nom: 'Arabie saoudite', au: 'en', region: 'orient', type: 'diaspora', qui: 'Diasporas égyptienne, soudanaise et éthiopienne, Afro-Saoudiens', villes: [['Djeddah', 39.2, 21.5]] },
  { iso: '784', nom: 'Émirats arabes unis', au: 'aux', region: 'orient', type: 'diaspora', qui: 'Diasporas égyptienne, soudanaise, kényane et nigériane', villes: [['Dubaï', 55.3, 25.2]] },
  { iso: '634', nom: 'Qatar', au: 'au', region: 'orient', type: 'diaspora', qui: 'Diasporas égyptienne, soudanaise et kényane', villes: [['Doha', 51.5, 25.3]] },
  { iso: '414', nom: 'Koweït', au: 'au', region: 'orient', type: 'diaspora', qui: 'Diasporas égyptienne et éthiopienne', villes: [['Koweït', 48, 29.4]] },
  { iso: '422', nom: 'Liban', au: 'au', region: 'orient', type: 'diaspora', qui: 'Diasporas éthiopienne et soudanaise', villes: [['Beyrouth', 35.5, 33.9]] },
  { iso: '400', nom: 'Jordanie', au: 'en', region: 'orient', type: 'diaspora', qui: 'Diasporas égyptienne et soudanaise', villes: [['Amman', 35.9, 31.95]] },
  { iso: '376', nom: 'Israël', au: 'en', region: 'orient', type: 'diaspora', qui: 'Communautés juives éthiopienne et marocaine, diaspora érythréenne', villes: [['Tel-Aviv', 34.8, 32.1]] },
  { iso: '275', nom: 'Palestine', au: 'en', region: 'orient', type: 'afro', qui: 'Afro-Palestiniens, notamment à Jérusalem et à Gaza', villes: [['Jéricho', 35.45, 31.86]] },

  { iso: '356', nom: 'Inde', au: 'en', region: 'asie', type: 'afro', qui: 'Siddis du Gujarat et du Karnataka', villes: [['Ahmedabad', 72.6, 23]] },
  { iso: '586', nom: 'Pakistan', au: 'au', region: 'asie', type: 'afro', qui: 'Sheedis de Karachi et du Sindh', villes: [['Karachi', 67, 24.9]] },
  { iso: '144', nom: 'Sri Lanka', au: 'au', region: 'asie', type: 'afro', qui: 'Afro-Sri Lankais de Puttalam', villes: [['Puttalam', 79.83, 8.03]] },
  { iso: 'RE', nom: 'La Réunion', au: 'à', region: 'asie', type: 'afro', qui: 'Créoles réunionnais', villes: [['Saint-Denis', 55.45, -20.9]] },
  { iso: '156', nom: 'Chine', au: 'en', region: 'asie', type: 'diaspora', qui: 'Commerçants et étudiants africains, notamment à Guangzhou', villes: [['Guangzhou', 113.3, 23.1]] },
  { iso: '036', nom: 'Australie', au: 'en', region: 'asie', type: 'diaspora', qui: 'Diasporas sud-soudanaise, éthiopienne et sud-africaine', villes: [['Melbourne', 144.9, -37.8]] },
];

export { REGIONS, TYPES_COMMUNAUTE, COMMUNAUTES };
