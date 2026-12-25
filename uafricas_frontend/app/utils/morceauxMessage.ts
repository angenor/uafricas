// Découpe le texte d'un message en morceaux : du texte, une adresse du
// site (« /mon-compte/humantech ») ou une adresse extérieure en https.
// Rien n'est jamais rendu en HTML : la page n'affiche que des morceaux.

export type MorceauMessage =
  | { genre: 'texte', texte: string }
  | { genre: 'interne', texte: string, vers: string }
  | { genre: 'externe', texte: string, vers: string }

// Une adresse du site commence par « / » après un blanc ou en début de
// texte, suivi d'une lettre : « et/ou » ou « 1/2 » ne sont pas des liens.
const MOTIF = /(https?:\/\/[^\s<>"]+)|((?:^|(?<=\s))\/[a-z][a-z0-9\-_/]*(?:\?[^\s<>"]*)?)/gi

// La ponctuation qui termine une phrase n'appartient pas au lien.
const FIN = /[.,;:!?)\]»]+$/

export function morceauxMessage(texte: string): MorceauMessage[] {
  const morceaux: MorceauMessage[] = []
  let depuis = 0
  for (const trouve of texte.matchAll(MOTIF)) {
    let lien = trouve[0]
    const debut = trouve.index ?? 0
    const fin = lien.match(FIN)
    if (fin) lien = lien.slice(0, -fin[0].length)
    if (lien.length < 2) continue
    if (debut > depuis) morceaux.push({ genre: 'texte', texte: texte.slice(depuis, debut) })
    morceaux.push(lien.startsWith('/')
      ? { genre: 'interne', texte: lien, vers: lien }
      : { genre: 'externe', texte: lien, vers: lien })
    depuis = debut + lien.length
  }
  if (depuis < texte.length) morceaux.push({ genre: 'texte', texte: texte.slice(depuis) })
  return morceaux
}
