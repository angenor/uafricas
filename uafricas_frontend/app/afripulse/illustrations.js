// Icônes illustrées d'Afripulse (originales). Grille 48 × 48, aplats de couleur.
// Classes de couleur (définies dans style.css, section « Icônes illustrées ») :
//   t terre cuite · o ocre · v vert-bleu · n nuit · c crème · s sable (ombre) · b blanc · ciel
//   l = trait nuit, ll = trait crème
// Le composant <illus nom="…"> les affiche ; images/illustrations/*.svg en sont les fichiers autonomes.
const ILLUSTRATIONS = {
  // Les trois portes d'entrée
  voisins: `
    <ellipse class="s" cx="24" cy="42" rx="20" ry="3"/>
    <path class="o" d="M4 36c8-2 12-8 20-8s12 6 20 8v4H4Z"/>
    <path class="l pointille" d="M10 39c6-4 10-8 14-8s8 4 14 8"/>
    <rect class="c" x="5" y="19" width="12" height="13" rx="1"/><path class="t" d="M3 21 11 11l8 10Z"/><rect class="n" x="9" y="25" width="4" height="7" rx="2"/>
    <rect class="c" x="31" y="19" width="12" height="13" rx="1"/><path class="v" d="M29 21l8-10 8 10Z"/><rect class="n" x="35" y="25" width="4" height="7" rx="2"/>
    <path class="t" d="M20 15h6l-2-2m2 2-2 2"/><path class="l" d="M19 15h8m-2.5-2.5L27 15l-2.5 2.5"/>`,
  monde: `
    <circle class="v" cx="22" cy="25" r="16"/>
    <path class="o" d="M14 14c4 1 5 4 3 6s1 5 4 5 3 4 1 7-1 5-3 5c-4-2-7-6-7-11 0-5 1-9 2-12Z"/>
    <path class="o" d="M27 11c3 0 7 2 9 6-2 1-4 0-5 2s-4 1-5-1 0-4 1-7Z"/>
    <path class="c" d="M33 6l11 4-4 2 1 7-3-1-2-5-4 1v-3l3-1Z"/>
    <path class="l" d="M22 41c-9 0-16-7-16-16"/>`,
  racines: `
    <ellipse class="s" cx="24" cy="42" rx="18" ry="3"/>
    <circle class="v" cx="24" cy="15" r="11"/><circle class="v" cx="14" cy="19" r="7"/><circle class="v" cx="34" cy="19" r="7"/>
    <circle class="o" cx="20" cy="12" r="2"/><circle class="o" cx="30" cy="16" r="2"/><circle class="o" cx="16" cy="20" r="1.6"/>
    <path class="t" d="M21 24h6l1 10h-8Z"/>
    <path class="lt" d="M24 34c-4 0-7 2-10 7M24 34c4 0 7 2 10 7M24 34v8M20 37l-6-1M28 37l6-1"/>`,
  // Envies
  nature: `
    <circle class="o" cx="36" cy="12" r="6"/>
    <ellipse class="s" cx="24" cy="42" rx="20" ry="3"/>
    <path class="v" d="M4 16c6-4 34-4 40 0-6 4-34 4-40 0Z"/>
    <path class="n" d="M23 19h3l1 22h-5Z"/><path class="n" d="M24 26 16 18l2-1 8 8ZM25 25l7-7 1 1-7 8Z"/>
    <path class="t" d="M6 41c2-5 4-7 6-7s2 3 3 7Z"/>`,
  safari: `
    <ellipse class="s" cx="24" cy="43" rx="16" ry="2.5"/>
    <path class="o" d="M16 42V28c0-3 1-5 3-6l7-14c1-2 3-2 4 0l1 2-6 14v18h-3V30h-3v12Z"/>
    <path class="o" d="M27 9l4-3 3 2-1 3-4 1Z"/>
    <path class="t" d="M20 26h2v3h-2ZM17 32h2v3h-2ZM23 34h2v3h-2ZM24 17l1.5-1 1 2-1.5 1Z"/>
    <path class="n" d="M30 6V3M33 7l1-3"/><circle class="n" cx="31" cy="9" r=".8"/>`,
  plage: `
    <circle class="o" cx="36" cy="13" r="7"/>
    <path class="v" d="M2 34c4 0 4-2 8-2s4 2 8 2 4-2 8-2 4 2 8 2 4-2 8-2 4 2 4 2v10H2Z"/>
    <path class="ll" d="M6 38c3 0 3-1.5 6-1.5s3 1.5 6 1.5M24 40c3 0 3-1.5 6-1.5s3 1.5 6 1.5"/>
    <path class="t" d="M14 34c0-8 1-15 4-20l1.5.6C17 20 16 26 16.5 34Z"/>
    <path class="v" d="M18 14c-5-3-10-1-12 2 4-1 8-1 12-2ZM18 14c2-5 7-7 11-5-4 1-8 3-11 5ZM18 14c4-1 9 1 11 5-4-2-8-3-11-5ZM18 14c-3-3-4-7-2-10 1 3 2 7 2 10Z"/>`,
  culture: `
    <path class="t" d="M24 4c9 0 13 7 13 15 0 11-6 24-13 24S11 30 11 19C11 11 15 4 24 4Z"/>
    <path class="o" d="M24 4c9 0 13 7 13 15 0 2 0 4-1 6H12c-1-2-1-4-1-6C11 11 15 4 24 4Z"/>
    <path class="n" d="M15 17l6 2-6 2ZM33 17l-6 2 6 2Z"/>
    <path class="c" d="M21 31h6l-1 4h-4Z"/><path class="l" d="M24 4v8M18 27h12"/>
    <circle class="c" cx="19" cy="9" r="1.3"/><circle class="c" cx="29" cy="9" r="1.3"/>`,
  memoire: `
    <ellipse class="s" cx="24" cy="43" rx="20" ry="2.5"/>
    <path class="o" d="M2 34c6-1 14-1 22-1s16 0 22 1v8H2Z"/>
    <path class="t" d="M9 42V20a15 15 0 0 1 30 0v22h-7V21a8 8 0 0 0-16 0v21Z"/>
    <path class="ciel" d="M16 42V21a8 8 0 0 1 16 0v21Z"/>
    <path class="ll" d="M17 36c2 0 2-1 4-1s2 1 4 1 2-1 4-1 2 1 3 1"/>
    <circle class="o" cx="24" cy="26" r="3"/>`,
  gastronomie: `
    <ellipse class="s" cx="24" cy="43" rx="17" ry="2.5"/>
    <path class="lo" d="M17 11c0-3 3-3 3-6M24 11c0-3 3-3 3-6M31 11c0-3 3-3 3-6"/>
    <path class="t" d="M6 19h36v4a18 18 0 0 1-36 0Z"/>
    <path class="o" d="M8 19c4-4 28-4 32 0Z"/>
    <circle class="v" cx="17" cy="17" r="2.2"/><circle class="c" cx="24" cy="16" r="2.2"/><circle class="v" cx="31" cy="17" r="2.2"/>
    <path class="ll" d="M11 28c4 3 22 3 26 0"/>`,
  festival: `
    <ellipse class="s" cx="24" cy="44" rx="12" ry="2"/>
    <ellipse class="c" cx="24" cy="8" rx="13" ry="4"/>
    <path class="t" d="M11 8c0 2 6 4 13 4s13-2 13-4l-6 18H17Z"/>
    <path class="o" d="M17 26h14l-3 16H20Z"/>
    <path class="ll" d="M13 10l5 16M35 10l-5 16M18 12l12 12M30 12 18 24"/>
    <path class="n" d="M17 26h14v3H17Z"/>`,
  aventure: `
    <circle class="o" cx="38" cy="10" r="5"/>
    <path class="v" d="M2 42 16 18l7 11 5-7 18 20Z"/>
    <path class="c" d="M16 18l-4 7 3-1 2 2 2-3 2 1Z"/>
    <path class="t" d="M28 22l-2 3 2 1 2-1Z"/>
    <path class="n" d="M16 18V8"/><path class="t" d="M16 8h7l-2 2.5 2 2.5h-7Z"/>`,
  bienetre: `
    <ellipse class="s" cx="24" cy="43" rx="16" ry="2.5"/>
    <path class="v" d="M24 41c-9 0-15-6-16-14 6 0 11 3 16 8 5-5 10-8 16-8-1 8-7 14-16 14Z"/>
    <path class="o" d="M24 36c-4-6-4-16 0-26 4 10 4 20 0 26Z"/>
    <path class="t" d="M24 36c-6-2-10-8-10-15 5 2 9 7 10 15ZM24 36c6-2 10-8 10-15-5 2-9 7-10 15Z"/>`,
  // Transports
  bus: `
    <ellipse class="s" cx="24" cy="43" rx="20" ry="2.5"/>
    <rect class="o" x="3" y="12" width="40" height="24" rx="4"/>
    <path class="t" d="M3 28h40v4a4 4 0 0 1-4 4H7a4 4 0 0 1-4-4Z"/>
    <rect class="ciel" x="7" y="16" width="8" height="8" rx="1.5"/><rect class="ciel" x="18" y="16" width="8" height="8" rx="1.5"/><rect class="ciel" x="29" y="16" width="10" height="8" rx="1.5"/>
    <rect class="c" x="6" y="7" width="22" height="5" rx="1"/><path class="l" d="M9 9.5h16"/>
    <circle class="n" cx="12" cy="37" r="4"/><circle class="n" cx="34" cy="37" r="4"/><circle class="c" cx="12" cy="37" r="1.5"/><circle class="c" cx="34" cy="37" r="1.5"/>`,
  train: `
    <path class="n" d="M8 46 16 36h16l8 10Z"/><path class="ll" d="M14 42h20M17 39h14"/>
    <rect class="v" x="10" y="4" width="28" height="32" rx="7"/>
    <rect class="ciel" x="14" y="9" width="20" height="10" rx="2"/>
    <path class="o" d="M10 24h28v4H10Z"/>
    <circle class="c" cx="16" cy="31" r="2"/><circle class="c" cx="32" cy="31" r="2"/>`,
  avion: `
    <path class="lt pointille" d="M4 40c8-2 12-8 16-14"/>
    <path class="c" d="M44 6c2 2 0 5-3 8L31 24l3 15-3 3-6-12-7 7v5l-3 2-2-7-7-2 2-3h5l7-7-12-6 3-3 15 3L37 9c3-3 6-5 7-3Z"/>
    <path class="t" d="M31 24l3 15-3 3-6-12ZM24 17l-15-3-3 3 12 6Z"/>`,
  pirogue: `
    <path class="v" d="M2 38c4 0 4-2 8-2s4 2 8 2 4-2 8-2 4 2 8 2 4-2 8-2 4 2 4 2v8H2Z"/>
    <path class="t" d="M4 30h40c-3 6-10 9-20 9S7 36 4 30Z"/>
    <path class="o" d="M8 30h32c-1 2-4 3-16 3S9 32 8 30Z"/>
    <path class="n" d="M24 30V5"/><path class="c" d="M25 6l13 19H25Z"/><path class="o" d="M25 14l7.5 11H25Z"/>`,
  // Pratique
  passeport: `
    <rect class="v" x="9" y="4" width="28" height="38" rx="3"/>
    <rect class="n" x="9" y="4" width="5" height="38" rx="2"/>
    <circle class="o" cx="25" cy="19" r="7"/><path class="lv" d="M18 19h14M25 12c2.5 2 2.5 12 0 14M25 12c-2.5 2-2.5 12 0 14"/>
    <path class="ll" d="M19 32h12M21 36h8"/>
    <circle class="t" cx="37" cy="37" r="8"/><path class="ll" d="m33 37 3 3 5-5.5"/>`,
  visa: `
    <rect class="c" x="5" y="8" width="30" height="34" rx="3" transform="rotate(-6 20 25)"/>
    <path class="l" d="M10 16h14M10 21h18M10 26h10" transform="rotate(-6 20 25)"/>
    <circle class="ltt" cx="23" cy="33" r="6" transform="rotate(-6 20 25)"/>
    <path class="t" d="M33 4h8v6l-2 3v5h-4v-5l-2-3Z"/><rect class="n" x="31" y="18" width="12" height="4" rx="1"/>`,
  mobile: `
    <rect class="n" x="12" y="3" width="22" height="40" rx="4"/>
    <rect class="ciel" x="14.5" y="7" width="17" height="28" rx="1.5"/>
    <circle class="c" cx="23" cy="39" r="1.6"/>
    <rect class="v" x="17" y="11" width="11" height="6" rx="1.5"/><path class="ll" d="M19 14h7"/>
    <circle class="o" cx="34" cy="31" r="9"/><circle class="t" cx="34" cy="31" r="6.5"/><path class="ll" d="M34 27.5v7M31.5 29.5h4a1.5 1.5 0 0 1 0 3h-3a1.5 1.5 0 0 0 0 3h4"/>`,
  budget: `
    <ellipse class="s" cx="24" cy="43" rx="15" ry="2.5"/>
    <ellipse class="c" cx="24" cy="23" rx="13" ry="19"/>
    <path class="o" d="M24 6c5 3 6 10 6 17s-1 14-6 17c-5-3-6-10-6-17s1-14 6-17Z"/>
    <path class="n" d="M24 9c1.5 3 2 8 2 14s-.5 11-2 14c-1.5-3-2-8-2-14s.5-11 2-14Z"/>
    <path class="lc" d="M22 13h-2M22 18h-2.5M22 23h-2.5M22 28h-2.5M22 33h-2M26 13h2M26 18h2.5M26 23h2.5M26 28h2.5M26 33h2"/>`,
  hebergement: `
    <ellipse class="s" cx="24" cy="43" rx="20" ry="2.5"/>
    <path class="c" d="M8 22h32v20H8Z"/>
    <path class="o" d="M24 3 3 24h42Z"/>
    <path class="lt" d="M24 3 14 24M24 3l10 21M24 3v21"/>
    <path class="t" d="M19 42V32a5 5 0 0 1 10 0v10Z"/>
    <path class="v" d="M8 36h32v2H8Z"/>`,
  saison: `
    <circle class="o" cx="18" cy="17" r="9"/>
    <path class="lo" d="M18 3v3M4 17h3M8 7l2 2M28 7l-2 2M8 27l2-2"/>
    <path class="c" d="M17 40h21a7 7 0 0 0 0-14 10 10 0 0 0-19 3 5.5 5.5 0 0 0-2 11Z"/>
    <path class="v" d="M24 44l2-3M31 44l2-3"/>`,
  sante: `
    <path class="t" d="M24 42S6 31 6 18A10 10 0 0 1 24 12 10 10 0 0 1 42 18c0 13-18 24-18 24Z"/>
    <path class="c" d="M21 15h6v6h6v6h-6v6h-6v-6h-6v-6h6Z"/>`,
  securite: `
    <path class="v" d="M24 3 7 9v12c0 11 7 19 17 24 10-5 17-13 17-24V9Z"/>
    <path class="o" d="M24 3v42c10-5 17-13 17-24V9Z"/>
    <path class="lc" d="m16 23 6 6 11-12"/>`,
  local: `
    <ellipse class="s" cx="24" cy="43" rx="14" ry="2.5"/>
    <path class="t" d="M24 42S9 28 9 18a15 15 0 0 1 30 0c0 10-15 24-15 24Z"/>
    <circle class="c" cx="24" cy="18" r="9"/>
    <path class="v" d="M18 21h12v4H18Z"/><path class="o" d="M17 21l7-7 7 7Z"/>`,
  weekend: `
    <ellipse class="s" cx="24" cy="44" rx="16" ry="2"/>
    <rect class="t" x="7" y="16" width="34" height="26" rx="4"/>
    <path class="n" d="M18 16v-4a2 2 0 0 1 2-2h8a2 2 0 0 1 2 2v4h-3v-3h-6v3Z"/>
    <path class="o" d="M7 26h34v5H7Z"/>
    <rect class="c" x="13" y="22" width="5" height="14" rx="1"/><rect class="c" x="30" y="22" width="5" height="14" rx="1"/>
    <circle class="v" cx="12" cy="44" r="0"/>`,
  agenda: `
    <rect class="c" x="5" y="8" width="38" height="34" rx="4"/>
    <path class="t" d="M5 12a4 4 0 0 1 4-4h30a4 4 0 0 1 4 4v6H5Z"/>
    <rect class="n" x="13" y="4" width="3" height="8" rx="1.5"/><rect class="n" x="32" y="4" width="3" height="8" rx="1.5"/>
    <rect class="o" x="11" y="23" width="6" height="5" rx="1"/><rect class="s" x="21" y="23" width="6" height="5" rx="1"/><rect class="s" x="31" y="23" width="6" height="5" rx="1"/>
    <rect class="s" x="11" y="32" width="6" height="5" rx="1"/><rect class="v" x="21" y="32" width="6" height="5" rx="1"/><rect class="s" x="31" y="32" width="6" height="5" rx="1"/>`,
  avis: `
    <path class="c" d="M6 6h36a3 3 0 0 1 3 3v22a3 3 0 0 1-3 3H20l-9 8v-8H6a3 3 0 0 1-3-3V9a3 3 0 0 1 3-3Z"/>
    <path class="o" d="m24 10 3 6 6.5 1-4.8 4.5 1.2 6.5-5.9-3.2-5.9 3.2 1.2-6.5L14.5 17l6.5-1Z"/>`,
  famille: `
    <ellipse class="s" cx="24" cy="44" rx="20" ry="2"/>
    <circle class="t" cx="12" cy="13" r="5"/><path class="t" d="M4 42V30a8 8 0 0 1 16 0v12Z"/>
    <circle class="v" cx="36" cy="13" r="5"/><path class="v" d="M28 42V30a8 8 0 0 1 16 0v12Z"/>
    <circle class="o" cx="24" cy="23" r="4.5"/><path class="o" d="M17 42v-7a7 7 0 0 1 14 0v7Z"/>`,
  origines: `
    <path class="lt epais" d="M15 4c0 9 18 11 18 20S15 35 15 44"/>
    <path class="lv epais" d="M33 4c0 9-18 11-18 20s18 11 18 20"/>
    <path class="lo epais" d="M17 9h14M20 15h8M20 33h8M17 39h14"/>`,
  retour: `
    <ellipse class="s" cx="24" cy="43" rx="20" ry="2.5"/>
    <path class="c" d="M10 22h28v20H10Z"/><path class="t" d="M5 24 24 7l19 17Z"/>
    <path class="v" d="M20 42V32h8v10Z"/>
    <circle class="o" cx="38" cy="34" r="8"/><path class="ln" d="M34 34h8m-3-3 3 3-3 3"/>`,
  souvenirs: `
    <rect class="n" x="4" y="13" width="40" height="27" rx="4"/>
    <path class="n" d="M16 13l3-5h10l3 5Z"/>
    <circle class="o" cx="24" cy="27" r="9"/><circle class="v" cx="24" cy="27" r="5.5"/><circle class="c" cx="22" cy="25" r="1.6"/>
    <rect class="t" x="35" y="17" width="5" height="3" rx="1"/>`,
  contribuer: `
    <rect class="c" x="6" y="5" width="28" height="36" rx="3"/>
    <path class="l" d="M11 13h18M11 19h18M11 25h12"/>
    <path class="t" d="M42 10c-10 1-17 8-19 22l-2 8 5-6c10-2 15-12 16-24Z"/>
    <path class="o" d="M42 10c-6 6-11 14-14 23 7-4 12-12 14-23Z"/>`,
  carte: `
    <path class="c" d="M3 10l13-5 16 5 13-5v33l-13 5-16-5-13 5Z"/>
    <path class="s" d="M16 5v33l16 5V10Z"/>
    <path class="lt pointille" d="M8 32c5-2 6-8 12-9s8 6 14 2"/>
    <path class="t" d="M36 14a5 5 0 0 0-5 5c0 4 5 8 5 8s5-4 5-8a5 5 0 0 0-5-5Z"/><circle class="c" cx="36" cy="19" r="1.8"/>`,
  arbre: `
    <ellipse class="s" cx="24" cy="44" rx="18" ry="2"/>
    <path class="lt epais" d="M24 44V28M24 28 13 19M24 28l11-9M24 34l-7-4"/>
    <circle class="o" cx="24" cy="10" r="6"/><circle class="v" cx="11" cy="17" r="5.5"/><circle class="v" cx="37" cy="17" r="5.5"/><circle class="t" cx="15" cy="30" r="4.5"/>
    <circle class="c" cx="24" cy="10" r="2.2"/><circle class="c" cx="11" cy="17" r="2"/><circle class="c" cx="37" cy="17" r="2"/><circle class="c" cx="15" cy="30" r="1.7"/>
    <path class="ln" d="M24 16v6M14 21l8 5M34 21l-8 5"/>`,
  prise: `
    <rect class="c" x="8" y="6" width="32" height="36" rx="8"/>
    <circle class="o" cx="24" cy="24" r="11"/>
    <circle class="n" cx="19.5" cy="24" r="2.2"/><circle class="n" cx="28.5" cy="24" r="2.2"/>
    <path class="t" d="M30 2l-6 9h5l-3 7 8-10h-5l3-6Z"/>`,
  comparer: `
    <path class="n" d="M23 8h2v32h-2ZM15 42h18v-3H15Z"/><path class="n" d="M8 11h32v2H8Z"/>
    <path class="o" d="M3 24 9 12l6 12a6 6 0 0 1-12 0Z"/><path class="v" d="M33 24l6-12 6 12a6 6 0 0 1-12 0Z"/>
    <circle class="t" cx="24" cy="8" r="3"/>`,
};

export { ILLUSTRATIONS };
