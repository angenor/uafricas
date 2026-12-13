// Données mock pour la page AfricaCulture

export interface CultureCard {
  id: number
  /** Clé i18n (traduite à l'affichage par `t()`). */
  title: string
  /** Clé i18n (traduite à l'affichage par `t()`). */
  description: string
  image: string
  link: string
  borderColor: 'green' | 'chocolat'
}

export interface AfricaCultureHero {
  title: string
  backgroundClass: string
}

export interface AfricaCulturePageData {
  hero: AfricaCultureHero
  cards: CultureCard[]
}

export const africaCulturePageData: AfricaCulturePageData = {
  hero: {
    title: 'AfricaCulture',
    backgroundClass: 'bg-font-centre-culturel',
  },
  cards: [
    {
      id: 1,
      title: 'culture.cartes.promotion.titre',
      description: 'culture.cartes.promotion.description',
      image: '/images/centre-culturel.jpg',
      link: '/promotion-valeur',
      borderColor: 'green',
    },
    {
      id: 2,
      title: 'culture.cartes.expertise.titre',
      description: 'culture.cartes.expertise.description',
      image: '/images/diaspora1.jpg',
      link: '/experts',
      borderColor: 'chocolat',
    },
    {
      id: 3,
      title: 'culture.cartes.opportunites.titre',
      description: 'culture.cartes.opportunites.description',
      image: '/images/fiche-opportunite.jpg',
      link: '/opportunite-afrique',
      borderColor: 'green',
    },
    {
      id: 4,
      title: 'culture.cartes.sabbatiques.titre',
      description: 'culture.cartes.sabbatiques.description',
      image: '/images/sabbatique.jpg',
      link: '/echanges-sabbatiques',
      borderColor: 'chocolat',
    },
  ],
}

