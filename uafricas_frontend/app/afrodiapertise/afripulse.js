import { LIENS } from './reference.js';

// Les fiches pays d’Afripulse : nom du pays, identifiant de la fiche, capitale.
// Relevé sur la plateforme (GET /api/fiches-pays) le 16 décembre 2026.
const FICHES_AFRIPULSE = {
  "Afrique du Sud": { id: '2974c424-4073-44a2-9359-81f5010d99d0', capitale: "Pretoria" },
  "Algérie": { id: 'fcd64146-de85-48d7-ac3b-14a0ebfc4df7', capitale: "Alger" },
  "Angola": { id: '357fb57a-a503-49b3-832e-4eac7c3b90be', capitale: "Luanda" },
  "Bénin": { id: '87ab9c6e-15cb-4fa1-bf7f-a17c319b7421', capitale: "Porto-Novo" },
  "Botswana": { id: 'f73ddc99-7161-478c-bb50-11f48a149437', capitale: "Gaborone" },
  "Burkina Faso": { id: '75056952-cf03-4c5f-a2e9-3ab4e9b0fb68', capitale: "Ouagadougou" },
  "Burundi": { id: 'f6905350-135e-4785-b301-328ba3e4c0e6', capitale: "Gitega" },
  "Cameroun": { id: '31096c64-436a-4bca-bec3-1c71ee3a054f', capitale: "Yaoundé" },
  "Cap-Vert": { id: 'b41df689-09bb-4b98-a5a9-e0c982f05896', capitale: "Praia" },
  "Centrafrique": { id: 'b76ca77a-4630-4534-87c8-b8774c125bea', capitale: "Bangui" },
  "Comores": { id: '9fce4b81-f600-4ec7-ba97-4ded6261be43', capitale: "Moroni" },
  "Congo": { id: '1f10671e-2d93-4622-b1c7-de2e7104b6ab', capitale: "Brazzaville" },
  "Côte d’Ivoire": { id: 'dbe57adc-998b-4a44-8895-05e335ccbdf2', capitale: "Yamoussoukro" },
  "Djibouti": { id: 'a2554adb-68a5-46d5-87af-11f3641fda0a', capitale: "Djibouti" },
  "Égypte": { id: 'aef0e00c-8d1d-49ca-ab88-2cbd2c14a496', capitale: "Le Caire" },
  "Érythrée": { id: '09dbae26-96e0-464e-ba59-9a8040e361fb', capitale: "Asmara" },
  "Eswatini": { id: '085aa255-fd4b-4307-b5e3-c6e8e3c3e8d3', capitale: "Mbabane" },
  "Éthiopie": { id: 'b4392d30-6121-4118-b937-cc350db364fe', capitale: "Addis-Abeba" },
  "Gabon": { id: '98c3bc92-2aee-4ea8-b7c2-fd7eed2eabe9', capitale: "Libreville" },
  "Gambie": { id: '7605b9a1-4708-477f-a4f6-03c536c366a0', capitale: "Banjul" },
  "Ghana": { id: '14e9df78-a7ce-45ee-befb-64c5565d0a2a', capitale: "Accra" },
  "Guinée": { id: '2ed2777f-c8c5-46ef-855c-688e4e5ef8f7', capitale: "Conakry" },
  "Guinée équatoriale": { id: '2b3bfb48-a32b-40c5-be2a-cfaa04594a22', capitale: "Malabo" },
  "Guinée-Bissau": { id: '31b6d7c0-61c3-421f-9053-11e7b52cb39c', capitale: "Bissau" },
  "Kenya": { id: '36ea4562-97ac-42cc-8e6a-d29a81badede', capitale: "Nairobi" },
  "Lesotho": { id: '8f142dd7-31f7-4a59-8b42-337ce7437fa7', capitale: "Maseru" },
  "Liberia": { id: '063f5c87-5976-4e94-9541-6ae06baea46b', capitale: "Monrovia" },
  "Libye": { id: '2716b989-c6a0-40d6-a34c-ae6f3a387592', capitale: "Tripoli" },
  "Madagascar": { id: '7f9c9087-2106-4e8a-9a8c-6af8abf3af8a', capitale: "Antananarivo" },
  "Malawi": { id: '0c61982b-d173-4c92-af68-ef32e03dd568', capitale: "Lilongwe" },
  "Mali": { id: '2add47c2-a7d6-4cbc-aedc-18851c01cc12', capitale: "Bamako" },
  "Maroc": { id: '47b098a3-d042-404e-a59f-741fa54ec1d7', capitale: "Rabat" },
  "Maurice": { id: '3dd66f5e-6eb1-4967-8029-a789912d0bba', capitale: "Port-Louis" },
  "Mauritanie": { id: 'e6a09986-1950-4628-b8fd-5f6d317e4657', capitale: "Nouakchott" },
  "Mozambique": { id: 'de38ecb6-0d26-4900-8aa0-12b71e3c6356', capitale: "Maputo" },
  "Namibie": { id: '3128c202-614a-43f3-99fc-cfec0d69c294', capitale: "Windhoek" },
  "Niger": { id: '4c8b17f3-1aed-4557-81c7-f343a63f29e9', capitale: "Niamey" },
  "Nigeria": { id: '88d45a07-bf4f-4919-9c25-c9ea76a90206', capitale: "Abuja" },
  "Ouganda": { id: 'a5f5671b-298b-4e73-929d-887cb5d339e3', capitale: "Kampala" },
  "RD Congo": { id: '6e841935-6228-4feb-8a8f-6ae369ede19c', capitale: "Kinshasa" },
  "Rwanda": { id: '941badcc-a84d-4b43-b2ba-728a31305037', capitale: "Kigali" },
  "Sao Tomé-et-Principe": { id: 'b39a7ae2-c4d9-49a5-ac59-b323882f5ec5', capitale: "São Tomé" },
  "Sénégal": { id: 'e263e003-3427-487b-b88a-4974dd63af39', capitale: "Dakar" },
  "Seychelles": { id: 'ca1b4494-e36c-4967-93c0-7dfaef3c7a7a', capitale: "Victoria" },
  "Sierra Leone": { id: 'a7d19d56-74e9-4380-a4aa-0177d356ccfe', capitale: "Freetown" },
  "Somalie": { id: '3c52985d-e4bc-4da1-a030-4575787ea014', capitale: "Mogadiscio" },
  "Soudan": { id: '45b83686-6c27-473f-86e3-82e24ae187be', capitale: "Khartoum" },
  "Soudan du Sud": { id: 'fe3aad01-89dd-4c2f-ae6d-8aa90aa25986', capitale: "Djouba" },
  "Tanzanie": { id: '3153a885-1c7e-49b5-9bb4-9cd97c3d19d9', capitale: "Dodoma" },
  "Tchad": { id: '78de6c46-495e-4c27-9fef-2be016b6c9cd', capitale: "N’Djaména" },
  "Togo": { id: '491c81df-9574-4069-9300-d8a6e15e0003', capitale: "Lomé" },
  "Tunisie": { id: 'f67e7311-9fbc-4dcb-873d-31abf363d9ac', capitale: "Tunis" },
  "Zambie": { id: 'd3d1eba5-b696-486b-a874-3c0954b7251a', capitale: "Lusaka" },
  "Zimbabwe": { id: 'bce62594-0dd9-4bc5-966a-4bd8969bbff6', capitale: "Harare" },
};
const CODES_PAYS = {"Afrique du Sud":"za","Algérie":"dz","Angola":"ao","Bénin":"bj","Botswana":"bw","Burkina Faso":"bf","Burundi":"bi","Cameroun":"cm","Cap-Vert":"cv","Centrafrique":"cf","Comores":"km","Congo":"cg","Côte d’Ivoire":"ci","Djibouti":"dj","Égypte":"eg","Érythrée":"er","Eswatini":"sz","Éthiopie":"et","Gabon":"ga","Gambie":"gm","Ghana":"gh","Guinée":"gn","Guinée équatoriale":"gq","Guinée-Bissau":"gw","Kenya":"ke","Lesotho":"ls","Liberia":"lr","Libye":"ly","Madagascar":"mg","Malawi":"mw","Mali":"ml","Maroc":"ma","Maurice":"mu","Mauritanie":"mr","Mozambique":"mz","Namibie":"na","Niger":"ne","Nigeria":"ng","Ouganda":"ug","RD Congo":"cd","Rwanda":"rw","Sao Tomé-et-Principe":"st","Sénégal":"sn","Seychelles":"sc","Sierra Leone":"sl","Somalie":"so","Soudan":"sd","Soudan du Sud":"ss","Tanzanie":"tz","Tchad":"td","Togo":"tg","Tunisie":"tn","Zambie":"zm","Zimbabwe":"zw"};
const ficheAfripulse = (nom) => LIENS.afripulse + (CODES_PAYS[nom] ? '/pays/' + CODES_PAYS[nom] : '');

const GROUPES_PAYS = [{"nom":"Afrique du Nord","pays":["Algérie","Égypte","Libye","Maroc","Mauritanie","Tunisie"]},{"nom":"Afrique de l’Ouest","pays":["Bénin","Burkina Faso","Cap-Vert","Côte d’Ivoire","Gambie","Ghana","Guinée","Guinée-Bissau","Liberia","Mali","Niger","Nigeria","Sénégal","Sierra Leone","Togo"]},{"nom":"Afrique centrale","pays":["Burundi","Cameroun","Centrafrique","Congo","Gabon","Guinée équatoriale","RD Congo","Sao Tomé-et-Principe","Tchad"]},{"nom":"Afrique de l’Est","pays":["Comores","Djibouti","Érythrée","Éthiopie","Kenya","Madagascar","Maurice","Ouganda","Rwanda","Seychelles","Somalie","Soudan","Soudan du Sud","Tanzanie"]},{"nom":"Afrique australe","pays":["Afrique du Sud","Angola","Botswana","Eswatini","Lesotho","Malawi","Mozambique","Namibie","Zambie","Zimbabwe"]}];
const drapeauDe = (nom) => (CODES_PAYS[nom] ? '/afripulse/images/drapeaux/' + CODES_PAYS[nom] + '.webp' : '');
const sansAccents = (texte) => texte.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase();
const paysCorrespond = (nom, mot) => !mot.trim() || sansAccents(nom).includes(sansAccents(mot.trim()));

export { FICHES_AFRIPULSE, ficheAfripulse, GROUPES_PAYS, drapeauDe, paysCorrespond };
