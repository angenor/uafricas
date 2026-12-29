/**
 * Les pages de l'espace « Mon compte » : la SOURCE UNIQUE.
 *
 * Elles étaient listées à deux endroits qui ne se connaissaient pas, le menu
 * déroulant de la barre supérieure et rien d'autre : chaque page de compte se
 * trouvait par la barre d'adresse ou par un lien perdu dans une autre page.
 * Le rail des huit pages en a besoin à son tour, et deux copies auraient
 * divergé à la première page ajoutée sans que rien ne le signale.
 *
 * `dansLeMenu` distingue les deux emplois : la barre supérieure offre un
 * raccourci vers l'essentiel, le rail donne l'espace entier. Un menu déroulant
 * de huit entrées surplombant chaque page ne serait plus un raccourci.
 */
export interface EntreeCompte {
  /** Libellé français (back-office, repli). */
  libelle: string
  /** Clé de traduction du libellé, traduite à l'affichage (feature 015-i18n). */
  cle: string
  vers: string
  icone: string
  /** Retenue par le menu déroulant de la barre supérieure. */
  dansLeMenu?: boolean
}

export const NAV_COMPTE: EntreeCompte[] = [
  { libelle: 'Mon profil', cle: 'coquille.compte.profil', aide: 'coquille.compte.aide.profil', dessin: 'user', clair: '#F3E1D3', fonce: '#A74916', vers: '/mon-compte/profil', icone: 'fa-solid fa-user', dansLeMenu: true },
  { libelle: 'Mon engagement', cle: 'coquille.compte.engagement', aide: 'coquille.compte.aide.engagement', dessin: 'medal', clair: '#F8EBCB', fonce: '#8A6200', vers: '/mon-compte/engagement', icone: 'fa-solid fa-medal', dansLeMenu: true },
  { libelle: 'Mes activités', cle: 'coquille.compte.activites', aide: 'coquille.compte.aide.activites', dessin: 'device-gamepad-2', clair: '#DDEBDA', fonce: '#187A18', vers: '/mon-compte/activites', icone: 'fa-solid fa-gamepad', dansLeMenu: true },
  { libelle: 'Mes ami(e)s', cle: 'coquille.compte.amis', aide: 'coquille.compte.aide.amis', dessin: 'users', clair: '#DFE0EE', fonce: '#2B2D6E', vers: '/mon-compte/amis', icone: 'fa-solid fa-user-check', dansLeMenu: true },
  { libelle: 'Mes contributions', cle: 'coquille.compte.contributions', aide: 'coquille.compte.aide.contributions', dessin: 'notebook', clair: '#FBE3D5', fonce: '#B5481F', vers: '/mon-compte/contributions', icone: 'fa-solid fa-clipboard-list', dansLeMenu: true },
  { libelle: 'Mon marché', cle: 'afrozmarket.barre.moi', aide: 'afrozmarket.moi.aide', dessin: 'building-store', clair: '#FBEACB', fonce: '#8A4B00', vers: '/marche-africain/mon-marche', icone: 'fa-solid fa-store', dansLeMenu: true },
  { libelle: 'Mes supports médias', cle: 'coquille.compte.mes_supports', vers: '/mon-compte/mes-supports', icone: 'fa-solid fa-tv' },
  { libelle: 'Invitations médias', cle: 'coquille.compte.invitations_medias', vers: '/mon-compte/invitations-medias', icone: 'fa-solid fa-envelope' },
  { libelle: 'Propositions médias', cle: 'coquille.compte.propositions_medias', vers: '/mon-compte/propositions-medias', icone: 'fa-solid fa-paper-plane' },
  { libelle: 'Recommandations', cle: 'coquille.compte.recommandations', vers: '/mon-compte/recommandations-accompagnateur', icone: 'fa-solid fa-handshake' },
  { libelle: 'Mon espace Humantech', cle: 'coquille.compte.humantech', vers: '/mon-compte/humantech', icone: 'fa-solid fa-microphone' },
]
