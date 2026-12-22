/**
 * Mots-clés proposés au « # » avant que le fil ait les siens (maquette v2,
 * repris tels quels). Le mot s'écrit tel quel ; sa phrase d'aide se traduit
 * (`accueil.mentions.mots.<cle>`).
 */
export const MOTS_CLES_DEPART: readonly { mot: string, cle: string }[] = [
  { mot: 'AfricanS', cle: 'africans' },
  { mot: 'Teranga', cle: 'teranga' },
  { mot: 'Ubuntu', cle: 'ubuntu' },
  { mot: 'Panafricanisme', cle: 'panafricanisme' },
  { mot: 'UnionAfricaine', cle: 'union_africaine' },
  { mot: 'Agenda2063', cle: 'agenda_2063' },
  { mot: 'ZLECAf', cle: 'zlecaf' },
  { mot: 'Diaspora', cle: 'diaspora' },
  { mot: 'Racines', cle: 'racines' },
  { mot: 'LanguesAfricaines', cle: 'langues_africaines' },
  { mot: 'Patrimoine', cle: 'patrimoine' },
  { mot: 'MadeInAfrica', cle: 'made_in_africa' },
  { mot: 'Développement', cle: 'developpement' },
  { mot: 'Éducation', cle: 'education' },
  { mot: 'Santé', cle: 'sante' },
  { mot: 'Agriculture', cle: 'agriculture' },
  { mot: 'Entrepreneuriat', cle: 'entrepreneuriat' },
  { mot: 'Jeunesse', cle: 'jeunesse' },
  { mot: 'Femmes', cle: 'femmes' },
  { mot: 'Climat', cle: 'climat' },
  { mot: 'Innovation', cle: 'innovation' },
  { mot: 'Solidarité', cle: 'solidarite' },
  { mot: 'Paix', cle: 'paix' },
  { mot: 'Numérique', cle: 'numerique' },
]

/** Sans accents ni majuscules : la comparaison que fait le serveur. */
export const sansAccents = (s: string) => s.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase()

/**
 * Nom écrit après « @ » : lettres, chiffres et « _ » seulement, comme le
 * serveur l'exige (`publication::jeton_present`). « Awa Diop » → « Awa_Diop ».
 */
export const jetonDe = (nom: string) =>
  nom.normalize('NFC').replace(/[^\p{L}\p{N}]+/gu, '_').replace(/^_+|_+$/g, '').slice(0, 80)
