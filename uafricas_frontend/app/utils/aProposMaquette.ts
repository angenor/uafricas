// Généré depuis la maquette du fil v2 (fenêtre « À propos d'AfricanS ») : ne pas retoucher à la main.
// Organisations d'exemple : la maquette les marque « Exemple », la fenêtre aussi.

export interface SponsorExemple { image: string, position: string, nom: string, soutien: string, badge: string, liens: string[] }
export interface PartenaireExemple { nom: string, domaine: string, marque: string, liens: string[] }

export const SPONSORS_EXEMPLE: SponsorExemple[] = [
  {
    image: "metier",
    position: "30% 50%",
    nom: "Fondation Kanaga",
    soutien: "Soutient les tisserands d’Afroculture",
    badge: "<circle cx=\"24\" cy=\"24\" r=\"22\" fill=\"#A74916\"/><text x=\"24\" y=\"29\" text-anchor=\"middle\" fill=\"#FFFDF8\" font-family=\"Young Serif, Georgia, serif\" font-size=\"15\">FK</text>",
    liens: [
      "Site web",
      "Facebook",
      "Instagram"
    ]
  },
  {
    image: "balafon",
    position: "30% 55%",
    nom: "Comptoir Nyota",
    soutien: "Soutient AfroLang et ses salles en direct",
    badge: "<circle cx=\"24\" cy=\"24\" r=\"16\" fill=\"#1C8C1C\"/><rect x=\"22.5\" y=\"1\" width=\"3\" height=\"6\" rx=\"1\" fill=\"#1C8C1C\" transform=\"rotate(0 24 24)\"/><rect x=\"22.5\" y=\"1\" width=\"3\" height=\"6\" rx=\"1\" fill=\"#1C8C1C\" transform=\"rotate(45 24 24)\"/><rect x=\"22.5\" y=\"1\" width=\"3\" height=\"6\" rx=\"1\" fill=\"#1C8C1C\" transform=\"rotate(90 24 24)\"/><rect x=\"22.5\" y=\"1\" width=\"3\" height=\"6\" rx=\"1\" fill=\"#1C8C1C\" transform=\"rotate(135 24 24)\"/><rect x=\"22.5\" y=\"1\" width=\"3\" height=\"6\" rx=\"1\" fill=\"#1C8C1C\" transform=\"rotate(180 24 24)\"/><rect x=\"22.5\" y=\"1\" width=\"3\" height=\"6\" rx=\"1\" fill=\"#1C8C1C\" transform=\"rotate(225 24 24)\"/><rect x=\"22.5\" y=\"1\" width=\"3\" height=\"6\" rx=\"1\" fill=\"#1C8C1C\" transform=\"rotate(270 24 24)\"/><rect x=\"22.5\" y=\"1\" width=\"3\" height=\"6\" rx=\"1\" fill=\"#1C8C1C\" transform=\"rotate(315 24 24)\"/><text x=\"24\" y=\"29\" text-anchor=\"middle\" fill=\"#FFFDF8\" font-family=\"Young Serif, Georgia, serif\" font-size=\"13\">CN</text>",
    liens: [
      "Site web",
      "LinkedIn"
    ]
  },
  {
    image: "manuscrit",
    position: "45% 45%",
    nom: "Banque Sinoé",
    soutien: "Soutient la numérisation des manuscrits",
    badge: "<rect x=\"9\" y=\"9\" width=\"30\" height=\"30\" rx=\"3\" transform=\"rotate(45 24 24)\" fill=\"#2B2D6E\"/><text x=\"24\" y=\"29\" text-anchor=\"middle\" fill=\"#FFFDF8\" font-family=\"Young Serif, Georgia, serif\" font-size=\"13\">BS</text>",
    liens: [
      "Site web",
      "LinkedIn",
      "X"
    ]
  },
  {
    image: "kente",
    position: "50% 50%",
    nom: "Maison Adinkra",
    soutien: "Soutient les créateurs de tissus d’Afroculture",
    badge: "<rect x=\"3\" y=\"3\" width=\"42\" height=\"42\" rx=\"4\" fill=\"#8E2F1A\"/><path d=\"M3 15h42M3 33h42\" stroke=\"#FFC24B\" stroke-width=\"3\"/><text x=\"24\" y=\"29\" text-anchor=\"middle\" fill=\"#FFFDF8\" font-family=\"Young Serif, Georgia, serif\" font-size=\"13\">MA</text>",
    liens: [
      "Site web",
      "Instagram"
    ]
  },
  {
    image: "thieb",
    position: "50% 50%",
    nom: "Groupe Teranga",
    soutien: "Soutient les recettes d’En cuisine",
    badge: "<circle cx=\"24\" cy=\"24\" r=\"22\" fill=\"#1C8C1C\"/><text x=\"24\" y=\"29\" text-anchor=\"middle\" fill=\"#FFFDF8\" font-family=\"Young Serif, Georgia, serif\" font-size=\"13\">GT</text>",
    liens: [
      "Site web",
      "Facebook"
    ]
  },
  {
    image: "djenne",
    position: "50% 40%",
    nom: "Fonds Bani",
    soutien: "Soutient les fiches de lieux d’Afripulse",
    badge: "<path d=\"M4 44V22a20 20 0 0 1 40 0v22z\" fill=\"#A74916\"/><text x=\"24\" y=\"33\" text-anchor=\"middle\" fill=\"#FFFDF8\" font-family=\"Young Serif, Georgia, serif\" font-size=\"14\">FB</text>",
    liens: [
      "Site web",
      "LinkedIn"
    ]
  }
]

export const PARTENAIRES_EXEMPLE: PartenaireExemple[] = [
  {
    nom: "Wax Data",
    domaine: "Données",
    marque: "<rect x=\"3\" y=\"3\" width=\"42\" height=\"42\" rx=\"4\" fill=\"#A74916\"/><path d=\"M3 15h42M3 33h42\" stroke=\"#FFC24B\" stroke-width=\"3\"/><text x=\"24\" y=\"29\" text-anchor=\"middle\" fill=\"#FFFDF8\" font-family=\"Young Serif, Georgia, serif\" font-size=\"14\">WD</text>",
    liens: [
      "Site web",
      "LinkedIn"
    ]
  },
  {
    nom: "Nuage Sahel",
    domaine: "Hébergement",
    marque: "<path d=\"M4 44V22a20 20 0 0 1 40 0v22z\" fill=\"#2B2D6E\"/><text x=\"24\" y=\"33\" text-anchor=\"middle\" fill=\"#FFFDF8\" font-family=\"Young Serif, Georgia, serif\" font-size=\"14\">NS</text>",
    liens: [
      "Site web",
      "X"
    ]
  },
  {
    nom: "Studio Griot",
    domaine: "Vidéo",
    marque: "<circle cx=\"24\" cy=\"24\" r=\"22\" fill=\"#8E2F1A\"/><text x=\"24\" y=\"29\" text-anchor=\"middle\" fill=\"#FFFDF8\" font-family=\"Young Serif, Georgia, serif\" font-size=\"14\">SG</text>",
    liens: [
      "Site web",
      "YouTube",
      "Instagram"
    ]
  },
  {
    nom: "Réseau Diaspora +",
    domaine: "Diaspora",
    marque: "<path d=\"M24 3c12 8 19 17 19 25a19 19 0 0 1-38 0C5 20 12 11 24 3z\" fill=\"#1C8C1C\"/><text x=\"24\" y=\"29\" text-anchor=\"middle\" fill=\"#FFFDF8\" font-family=\"Young Serif, Georgia, serif\" font-size=\"14\">D+</text>",
    liens: [
      "Site web",
      "Facebook",
      "LinkedIn"
    ]
  },
  {
    nom: "Université du Fleuve",
    domaine: "Recherche",
    marque: "<rect x=\"9\" y=\"9\" width=\"30\" height=\"30\" rx=\"3\" transform=\"rotate(45 24 24)\" fill=\"#A74916\"/><text x=\"24\" y=\"29\" text-anchor=\"middle\" fill=\"#FFFDF8\" font-family=\"Young Serif, Georgia, serif\" font-size=\"12\">UF</text>",
    liens: [
      "Site web",
      "LinkedIn"
    ]
  },
  {
    nom: "Villes du Sahel",
    domaine: "Collectivités",
    marque: "<circle cx=\"24\" cy=\"24\" r=\"16\" fill=\"#2B2D6E\"/><rect x=\"22.5\" y=\"1\" width=\"3\" height=\"6\" rx=\"1\" fill=\"#2B2D6E\" transform=\"rotate(0 24 24)\"/><rect x=\"22.5\" y=\"1\" width=\"3\" height=\"6\" rx=\"1\" fill=\"#2B2D6E\" transform=\"rotate(45 24 24)\"/><rect x=\"22.5\" y=\"1\" width=\"3\" height=\"6\" rx=\"1\" fill=\"#2B2D6E\" transform=\"rotate(90 24 24)\"/><rect x=\"22.5\" y=\"1\" width=\"3\" height=\"6\" rx=\"1\" fill=\"#2B2D6E\" transform=\"rotate(135 24 24)\"/><rect x=\"22.5\" y=\"1\" width=\"3\" height=\"6\" rx=\"1\" fill=\"#2B2D6E\" transform=\"rotate(180 24 24)\"/><rect x=\"22.5\" y=\"1\" width=\"3\" height=\"6\" rx=\"1\" fill=\"#2B2D6E\" transform=\"rotate(225 24 24)\"/><rect x=\"22.5\" y=\"1\" width=\"3\" height=\"6\" rx=\"1\" fill=\"#2B2D6E\" transform=\"rotate(270 24 24)\"/><rect x=\"22.5\" y=\"1\" width=\"3\" height=\"6\" rx=\"1\" fill=\"#2B2D6E\" transform=\"rotate(315 24 24)\"/><text x=\"24\" y=\"29\" text-anchor=\"middle\" fill=\"#FFFDF8\" font-family=\"Young Serif, Georgia, serif\" font-size=\"12\">VS</text>",
    liens: [
      "Site web",
      "Facebook"
    ]
  }
]

/** Dessins (viewBox 0 0 24 24) des liens d'une organisation. */
export const ICONES_LIEN: Record<string, string> = {
  "Site web": "<circle cx=\"12\" cy=\"12\" r=\"8.5\"/><path d=\"M3.5 12h17M12 3.5c2.4 2.6 3.5 5.4 3.5 8.5s-1.1 5.9-3.5 8.5c-2.4-2.6-3.5-5.4-3.5-8.5s1.1-5.9 3.5-8.5z\"/>",
  Facebook: "<path d=\"M14 20.5v-7.3h2.4l.4-2.8H14V8.9c0-.8.3-1.4 1.5-1.4H17V5.1a17 17 0 0 0-2.2-.1c-2.2 0-3.6 1.3-3.6 3.7v1.7H8.8v2.8h2.4v7.3\"/>",
  Instagram: "<rect x=\"3.5\" y=\"3.5\" width=\"17\" height=\"17\" rx=\"5\"/><circle cx=\"12\" cy=\"12\" r=\"3.8\"/><circle cx=\"17\" cy=\"7\" r=\".5\"/>",
  LinkedIn: "<rect x=\"3.5\" y=\"3.5\" width=\"17\" height=\"17\" rx=\"3\"/><path d=\"M8 10.5v6M8 7.8v.1M11.5 16.5v-6M11.5 13.2c0-1.7 1-2.7 2.4-2.7s2.1 1 2.1 2.7v3.3\"/>",
  X: "<path d=\"M5 4.5h3.6L19 19.5h-3.6zM18.6 4.5l-5.9 6.7M5.4 19.5l5.9-6.7\"/>",
  YouTube: "<rect x=\"3\" y=\"6\" width=\"18\" height=\"12\" rx=\"3.5\"/><path d=\"m10.5 9.5 4 2.5-4 2.5z\"/>"
}

/** Dessins (viewBox 0 0 24 24) des quatre questions. */
export const ICONES_FAQ: string[] = [
  "<circle cx=\"12\" cy=\"12\" r=\"4\"/><circle cx=\"12\" cy=\"3.8\" r=\"1.7\"/><circle cx=\"19.6\" cy=\"15.6\" r=\"1.7\"/><circle cx=\"4.4\" cy=\"15.6\" r=\"1.7\"/>",
  "<circle cx=\"10\" cy=\"8\" r=\"3.5\"/><path d=\"M3.5 20c.6-3.6 3.2-5.5 6.5-5.5 2.3 0 4 .9 5.1 2.4\"/><path d=\"M18.5 14v6M15.5 17h6\"/>",
  "<path d=\"M3.5 12.3V4.5h7.8l9.2 9.2-7.8 7.8z\"/><circle cx=\"8\" cy=\"9\" r=\"1.5\"/>",
  "<path d=\"M4 8.5h14.5L15 5M20 15.5H5.5L9 19\"/>"
]

/** Médaillons (viewBox 0 0 32 32) des deux voies, et icônes de leurs boutons. */
export const MEDAILLONS_VOIES: string[] = [
  "<path d=\"M16 28V17\"/><path d=\"M16 17c0-5.5 4-8.5 10-8.5 0 5.5-4 8.5-10 8.5z\"/><path d=\"M16 20c0-4.2-3.2-7-8.5-7 0 4.2 3.2 7 8.5 7z\"/><path d=\"M10 28h12\"/>",
  "<circle cx=\"12\" cy=\"16\" r=\"7.5\"/><circle cx=\"20\" cy=\"16\" r=\"7.5\"/>"
]
export const ICONES_VOIES: string[] = [
  "<path d=\"M16 28V17\"/><path d=\"M16 17c0-5.5 4-8.5 10-8.5 0 5.5-4 8.5-10 8.5z\"/><path d=\"M16 20c0-4.2-3.2-7-8.5-7 0 4.2 3.2 7 8.5 7z\"/><path d=\"M10 28h12\"/>",
  "<circle cx=\"12\" cy=\"16\" r=\"7.5\"/><circle cx=\"20\" cy=\"16\" r=\"7.5\"/>"
]

export const ICONE_CONTACT = "<rect x=\"3.5\" y=\"5.5\" width=\"17\" height=\"13\" rx=\"1.5\"/><path d=\"m4 6.5 8 6.5 8-6.5\"/>"
export const ICONE_PLUS_LOGO = "<path d=\"M12 5v14M5 12h14\"/>"
export const ICONE_PHOTO_VIDE = "<rect x=\"3.5\" y=\"4.5\" width=\"17\" height=\"15\" rx=\"1.5\"/><circle cx=\"9\" cy=\"10\" r=\"2\"/><path d=\"m4 18 5-5 3 3 3-3 5 5\"/>"
