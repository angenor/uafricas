/**
 * Fuseau horaire d'un pays (ISO2), pour l'heure locale d'un ami dans la
 * messagerie (maquette du fil v2, § 7.3 : « Heure locale de l'ami affichée »).
 *
 * Un fuseau par pays : celui de la capitale. Les pays d'Afrique en ont un
 * seul, sauf la RD Congo (Kinshasa ici, Lubumbashi a une heure de plus) ; les
 * grands pays de la diaspora (États-Unis, Brésil, Canada) en ont plusieurs,
 * ils sont donc absents : mieux vaut ne pas donner d'heure qu'en donner une
 * fausse.
 */
const FUSEAUX: Record<string, string> = {
  DZ: 'Africa/Algiers', AO: 'Africa/Luanda', BJ: 'Africa/Porto-Novo', BW: 'Africa/Gaborone',
  BF: 'Africa/Ouagadougou', BI: 'Africa/Bujumbura', CV: 'Atlantic/Cape_Verde', CM: 'Africa/Douala',
  CF: 'Africa/Bangui', TD: 'Africa/Ndjamena', KM: 'Indian/Comoro', CG: 'Africa/Brazzaville',
  CD: 'Africa/Kinshasa', CI: 'Africa/Abidjan', DJ: 'Africa/Djibouti', EG: 'Africa/Cairo',
  GQ: 'Africa/Malabo', ER: 'Africa/Asmara', SZ: 'Africa/Mbabane', ET: 'Africa/Addis_Ababa',
  GA: 'Africa/Libreville', GM: 'Africa/Banjul', GH: 'Africa/Accra', GN: 'Africa/Conakry',
  GW: 'Africa/Bissau', KE: 'Africa/Nairobi', LS: 'Africa/Maseru', LR: 'Africa/Monrovia',
  LY: 'Africa/Tripoli', MG: 'Indian/Antananarivo', MW: 'Africa/Blantyre', ML: 'Africa/Bamako',
  MR: 'Africa/Nouakchott', MU: 'Indian/Mauritius', MA: 'Africa/Casablanca', MZ: 'Africa/Maputo',
  NA: 'Africa/Windhoek', NE: 'Africa/Niamey', NG: 'Africa/Lagos', RW: 'Africa/Kigali',
  ST: 'Africa/Sao_Tome', SN: 'Africa/Dakar', SC: 'Indian/Mahe', SL: 'Africa/Freetown',
  SO: 'Africa/Mogadishu', ZA: 'Africa/Johannesburg', SS: 'Africa/Juba', SD: 'Africa/Khartoum',
  TZ: 'Africa/Dar_es_Salaam', TG: 'Africa/Lome', TN: 'Africa/Tunis', UG: 'Africa/Kampala',
  EH: 'Africa/El_Aaiun', ZM: 'Africa/Lusaka', ZW: 'Africa/Harare',
  // Diaspora : pays à un seul fuseau.
  FR: 'Europe/Paris', BE: 'Europe/Brussels', CH: 'Europe/Zurich', GB: 'Europe/London',
  DE: 'Europe/Berlin', IT: 'Europe/Rome', ES: 'Europe/Madrid', PT: 'Europe/Lisbon',
  NL: 'Europe/Amsterdam', HT: 'America/Port-au-Prince', JM: 'America/Jamaica',
  CU: 'America/Havana', DO: 'America/Santo_Domingo', TT: 'America/Port_of_Spain',
  GP: 'America/Guadeloupe', MQ: 'America/Martinique', GF: 'America/Cayenne', RE: 'Indian/Reunion',
  CO: 'America/Bogota',
}

/** Heure locale « 22:19 » dans le pays, ou null si le fuseau est inconnu. */
export function heureDansPays(iso2: string | null | undefined, locale: string, maintenant = new Date()): string | null {
  const fuseau = iso2 ? FUSEAUX[iso2.toUpperCase()] : undefined
  if (!fuseau) return null
  try {
    return new Intl.DateTimeFormat(locale, { hour: '2-digit', minute: '2-digit', timeZone: fuseau }).format(maintenant)
  }
  catch {
    return null
  }
}
