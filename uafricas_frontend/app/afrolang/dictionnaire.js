import { ETAT, COMMUNS, SERVICES } from './services.js';
import { PHRASES, SOURCES, NOTIONS } from './contenus.js';
import { gagner } from './jeux.js';

// Le dictionnaire de tous : un jeu où chacun donne un mot de sa langue, face à une langue internationale.
// Un mot est confirmé quand trois locuteurs l'ont validé. Plusieurs formes peuvent coexister : on note le lieu, on ne tranche pas.
const CENT = `eau|water|agua|água
feu|fire|fuego|fogo
terre|earth|tierra|terra
soleil|sun|sol|sol
lune|moon|luna|lua
étoile|star|estrella|estrela
pluie|rain|lluvia|chuva
vent|wind|viento|vento
rivière|river|río|rio
mer|sea|mar|mar
montagne|mountain|montaña|montanha
forêt|forest|bosque|floresta
arbre|tree|árbol|árvore
feuille|leaf|hoja|folha
racine|root|raíz|raiz
pierre|stone|piedra|pedra
chemin|path|camino|caminho
mère|mother|madre|mãe
père|father|padre|pai
enfant|child|niño|criança
grand-mère|grandmother|abuela|avó
grand-père|grandfather|abuelo|avô
frère|brother|hermano|irmão
sœur|sister|hermana|irmã
femme|woman|mujer|mulher
homme|man|hombre|homem
ami|friend|amigo|amigo
tête|head|cabeza|cabeça
œil|eye|ojo|olho
oreille|ear|oreja|orelha
bouche|mouth|boca|boca
dent|tooth|diente|dente
langue (parole)|language|lengua|língua
main|hand|mano|mão
pied|foot|pie|pé
cœur|heart|corazón|coração
sang|blood|sangre|sangue
maison|house|casa|casa
porte|door|puerta|porta
village|village|aldea|aldeia
marché|market|mercado|mercado
champ|field|campo|campo
pain|bread|pan|pão
riz|rice|arroz|arroz
mil|millet|mijo|milhete
maïs|maize|maíz|milho
manioc|cassava|yuca|mandioca
sel|salt|sal|sal
lait|milk|leche|leite
viande|meat|carne|carne
poisson|fish|pez|peixe
œuf|egg|huevo|ovo
vache|cow|vaca|vaca
chèvre|goat|cabra|cabra
poule|hen|gallina|galinha
chien|dog|perro|cão
lion|lion|león|leão
éléphant|elephant|elefante|elefante
oiseau|bird|pájaro|pássaro
serpent|snake|serpiente|cobra
un|one|uno|um
deux|two|dos|dois
trois|three|tres|três
quatre|four|cuatro|quatro
cinq|five|cinco|cinco
dix|ten|diez|dez
aujourd’hui|today|hoy|hoje
demain|tomorrow|mañana|amanhã
hier|yesterday|ayer|ontem
matin|morning|mañana (parte del día)|manhã
nuit|night|noche|noite
année|year|año|ano
manger|to eat|comer|comer
boire|to drink|beber|beber
dormir|to sleep|dormir|dormir
marcher|to walk|caminar|caminhar
parler|to speak|hablar|falar
écouter|to listen|escuchar|ouvir
voir|to see|ver|ver
aimer|to love|amar|amar
donner|to give|dar|dar
rire|to laugh|reír|rir
chanter|to sing|cantar|cantar
danser|to dance|bailar|dançar
travailler|to work|trabajar|trabalhar
venir|to come|venir|vir
partir|to leave|irse|partir
grand|big|grande|grande
petit|small|pequeño|pequeno
bon|good|bueno|bom
beau|beautiful|hermoso|bonito
noir|black|negro|preto
blanc|white|blanco|branco
rouge|red|rojo|vermelho
oui|yes|sí|sim
non|no|no|não
merci|thank you|gracias|obrigado
paix|peace|paz|paz
tambour|drum|tambor|tambor
nom|name|nombre|nome`.split('\n').map((l) => { const [fr, en, es, pt] = l.split('|'); return { fr, en, es, pt }; });
const CLE_MOT = new Map(CENT.map((m, i) => [m.fr, i]));
const CONFIRME = 3;
// Les mots déjà présents dans la maquette ouvrent le livre ; ils restent à confirmer par des locuteurs.
const motsDe = (code) => {
  const base = []; const s = SOURCES.findIndex((x) => x[0] === code);
  if (s >= 0) for (const n of NOTIONS) { const i = CLE_MOT.get(n.nom.toLowerCase()); if (i != null) base.push({ id: code + i, code, n: i, mot: n.mots[s].split('|').join(' '), ok: 0 }); }
  if (PHRASES[code]?.merci && !base.some((x) => x.n === CLE_MOT.get('merci'))) base.push({ id: code + 'm', code, n: CLE_MOT.get('merci'), mot: PHRASES[code].merci, ok: 0 });
  return [...[...ETAT.dico, ...COMMUNS.mots.filter((x) => !ETAT.dico.some((y) => y.id === x.id))].filter((x) => x.code === code && x.statut !== 'refusee'), ...(SERVICES.mode === 'api' ? [] : base)];
};
const accords = (m) => m.ok + (ETAT.avis[m.id] === 'oui' ? 1 : 0);
const combien = (code) => new Set(motsDe(code).filter((m) => m.n != null).map((m) => m.n)).size;
const donnerMot = (x) => { ETAT.dico.unshift({ id: crypto.randomUUID(), ok: 0, moi: true, statut: 'attente', ou: '', ...x }); gagner(x.code); };


// Déposer une ressource dans la salle publique d'une langue : document, lexique, vidéo, son, lien.
const SORTES = [['document', 'Document', 'dossier'], ['lexique', 'Dictionnaire', 'crayon'], ['alphabet', 'Alphabet', 'tableau'], ['video', 'Vidéo', 'camera'], ['audio', 'Audio', 'son'], ['lien', 'Lien', 'dehors']];

export { CENT, CLE_MOT, CONFIRME, motsDe, accords, combien, donnerMot, SORTES };
