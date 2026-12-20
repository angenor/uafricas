import * as Vue from 'vue';

// Interface : français, anglais, espagnol, portugais. Ordre : langue choisie, sinon navigateur, sinon français.
// Les dix autres langues du site attendent une traduction relue. Une phrase absente s'affiche en français.
const LANGUES_SITE = [['fr', 'Français'], ['en', 'English'], ['es', 'Español'], ['pt', 'Português'], ['ar', 'العربية'], ['ha', 'Hausa'], ['am', 'አማርኛ'], ['zu', 'isiZulu'], ['yo', 'Èdè Yorùbá'], ['mg', 'Malagasy'], ['ig', 'Asụsụ Igbo'], ['wo', 'Wolof'], ['ln', 'Lingála'], ['ff', 'Fulfulde']];
const TRADUITES = ['fr', 'en', 'es', 'pt'];
const TEXTES = Object.fromEntries(`Dictionnaire|Dictionary|Diccionario|Dicionário
Le dictionnaire de tous|Everyone’s dictionary|El diccionario de todos|O dicionário de todos
Traduire vers|Translate into|Traducir al|Traduzir para
Quelle langue parles-tu ?|Which language do you speak?|¿Qué lengua hablas?|Que língua você fala?
sur 100 mots|of 100 words|de 100 palabras|de 100 palavras
Aide ce dictionnaire à grandir|Help this dictionary grow|Ayuda a crecer este diccionario|Ajude este dicionário a crescer
Ce dictionnaire n’existe pas encore|This dictionary does not exist yet|Este diccionario aún no existe|Este dicionário ainda não existe
Cinq cartes, un mot à la fois. Trois locuteurs confirment chaque mot.|Five cards, one word at a time. Three speakers confirm each word.|Cinco cartas, una palabra a la vez. Tres hablantes confirman cada palabra.|Cinco cartas, uma palavra por vez. Três falantes confirmam cada palavra.
Donner cinq mots|Give five words|Dar cinco palabras|Dar cinco palavras
Arrêter|Stop|Parar|Parar
Est-ce juste ?|Is this right?|¿Es correcto?|Está certo?
Oui, on dit ça|Yes, we say that|Sí, se dice así|Sim, dizemos assim
On dit autrement|We say it differently|Se dice de otra forma|Dizemos de outra forma
Je ne sais pas|I don’t know|No lo sé|Não sei
Comment dit-on|How do you say|Cómo se dice|Como se diz
Écris comme tu l’entends|Write it as you hear it|Escribe como lo oyes|Escreva como você ouve
Où le dit-on ?|Where is it said?|¿Dónde se dice?|Onde se diz?
(facultatif)|(optional)|(opcional)|(opcional)
Le dire|Say it|Decirla|Dizer
Recommencer|Start again|Repetir|Recomeçar
Ajouter au dictionnaire|Add to the dictionary|Añadir al diccionario|Adicionar ao dicionário
Merci ! Apports de cette partie :|Thank you! Contributions this round:|¡Gracias! Aportes de esta partida:|Obrigado! Contribuições desta partida:
Rien ajouté cette fois. Demande à un aîné !|Nothing added this time. Ask an elder!|Nada esta vez. ¡Pregunta a un mayor!|Nada desta vez. Pergunte a um mais velho!
Encore cinq mots|Five more words|Cinco palabras más|Mais cinco palavras
Voir le dictionnaire|See the dictionary|Ver el diccionario|Ver o dicionário
Les mots|The words|Las palabras|As palavras
Un autre mot|Another word|Otra palabra|Outra palavra
Ajouter|Add|Añadir|Adicionar
Chercher un mot|Search a word|Buscar una palabra|Buscar uma palavra
Confirmé|Confirmed|Confirmada|Confirmada
Retirer|Remove|Quitar|Remover
C’est juste|That’s right|Es correcta|Está certo
Aucun mot pour l’instant.|No words yet.|Aún no hay palabras.|Ainda não há palavras.
Document|Document|Documento|Documento
Alphabet|Alphabet|Alfabeto|Alfabeto
Vidéo|Video|Vídeo|Vídeo
Audio|Audio|Audio|Áudio
Lien|Link|Enlace|Link
non retenue|not accepted|no aceptado|não aceito
en relecture|under review|en revisión|em revisão
Aucune ressource pour l’instant. Offrez la première.|No resources yet. Offer the first one.|Aún no hay recursos. Ofrezca el primero.|Ainda não há recursos. Ofereça o primeiro.
Que veux-tu partager ?|What do you want to share?|¿Qué quieres compartir?|O que você quer compartilhar?
Titre|Title|Título|Título
Fichier|File|Archivo|Arquivo
ou lien|or link|o enlace|ou link
J’ai le droit de partager ce contenu, ou il est libre.|I have the right to share this, or it is free to use.|Tengo derecho a compartirlo, o es de uso libre.|Tenho o direito de compartilhar, ou é de uso livre.
Proposer|Submit|Proponer|Propor
Ajouter une ressource|Add a resource|Añadir un recurso|Adicionar um recurso
Partager une ressource|Share a resource|Compartir un recurso|Compartilhar um recurso
Dans quelle langue ?|In which language?|¿En qué lengua?|Em que língua?
Documents, lexiques, alphabets, vidéos, sons et liens enrichissent la salle publique de la langue.|Documents, word lists, alphabets, videos, sounds and links enrich the language’s public room.|Documentos, léxicos, alfabetos, vídeos, sonidos y enlaces enriquecen la sala pública de la lengua.|Documentos, léxicos, alfabetos, vídeos, sons e links enriquecem a sala pública da língua.
Une voix|A voice|Una voz|Uma voz
Un mot|A word|Una palabra|Uma palavra
Une ressource|A resource|Un recurso|Um recurso
Donner un mot|Give a word|Dar una palabra|Dar uma palavra
Un mot, et un dictionnaire commence.|One word, and a dictionary begins.|Una palabra, y nace un diccionario.|Uma palavra, e nasce um dicionário.
Comment dit-on « eau » chez toi ?|How do you say “water” at home?|¿Cómo se dice «agua» en tu casa?|Como se diz “água” na sua casa?
C’est quoi AfroLang ?|What is AfroLang?|¿Qué es AfroLang?|O que é AfroLang?
langues te parlent.|languages are speaking to you.|lenguas te hablan.|línguas falam com você.
Laquelle veux-tu entendre ?|Which one do you want to hear?|¿Cuál quieres escuchar?|Qual você quer ouvir?
Surprends-moi|Surprise me|Sorpréndeme|Surpreenda-me
Une langue au hasard|A language at random|Una lengua al azar|Uma língua ao acaso
Une voix, un mot sauvé|One voice, one word saved|Una voz, una palabra salvada|Uma voz, uma palavra salva
Un mot pour ma langue|A word for my language|Una palabra para mi lengua|Uma palavra para minha língua
Remplis le dictionnaire|Fill the dictionary|Llena el diccionario|Preencha o dicionário
Trouve tes cousins|Find your cousins|Encuentra a tus primos|Encontre seus primos
La carte des alliances|The map of alliances|El mapa de las alianzas|O mapa das alianças
Six jeux, une perle à gagner|Six games, a bead to win|Seis juegos, una cuenta por ganar|Seis jogos, uma conta a ganhar
perles|beads|cuentas|contas
Langues|Languages|Lenguas|Línguas
Parler|Speak|Hablar|Falar
Jouer|Play|Jugar|Jogar
Mes activités|My activities|Mis actividades|Minhas atividades
Jeux et quiz, une perle à gagner|Games and quizzes, a bead to win|Juegos y cuestionarios, una cuenta por ganar|Jogos e quizzes, uma conta a ganhar
Transmettre|Pass it on|Transmitir|Transmitir
Découvrir|Discover|Descubrir|Descobrir
Alliances|Alliances|Alianzas|Alianças
Académie|Academy|Academia|Academia
Observatoire|Observatory|Observatorio|Observatório
Contribuer|Contribute|Contribuir|Contribuir
Applications|Apps|Aplicaciones|Aplicativos
Chercher sur AfricanS|Search AfricanS|Buscar en AfricanS|Buscar no AfricanS
Se connecter|Sign in|Iniciar sesión|Entrar
Se déconnecter|Sign out|Cerrar sesión|Sair
Mon collier|My necklace|Mi collar|Meu colar
Mes apports|My contributions|Mis aportes|Minhas contribuições
Quelle langue veux-tu entendre ?|Which language do you want to hear?|¿Qué lengua quieres escuchar?|Que língua você quer ouvir?
langues d’Afrique et des peuples afrodescendants. Chaque perle en est une.|languages of Africa and people of African descent. Each bead is one of them.|lenguas de África y de los pueblos afrodescendientes. Cada cuenta es una de ellas.|línguas da África e dos povos afrodescendentes. Cada conta é uma delas.
Une langue, un peuple, un pays|A language, a people, a country|Una lengua, un pueblo, un país|Uma língua, um povo, um país
Mes cinq minutes|My five minutes|Mis cinco minutos|Meus cinco minutos
Écouter, répéter, jouer, parler. Une langue, un petit pas chaque jour.|Listen, repeat, play, speak. One language, one small step a day.|Escuchar, repetir, jugar, hablar. Una lengua, un pequeño paso cada día.|Ouvir, repetir, jogar, falar. Uma língua, um pequeno passo por dia.
Commencer|Start|Empezar|Começar
Continuer|Continue|Continuar|Continuar
Écouter|Listen|Escuchar|Ouvir
Répéter|Repeat|Repetir|Repetir
Changer de langue|Change language|Cambiar de lengua|Mudar de língua
On se parle aujourd’hui|Talking today|Hablamos hoy|Conversas de hoje
Toutes les salles|All rooms|Todas las salas|Todas as salas
Dis bonjour|Say hello|Di hola|Diga olá
Voir les 24 langues prêtes|See the 24 languages ready|Ver las 24 lenguas listas|Ver as 24 línguas prontas
Interroge tes aînés|Ask your elders|Pregunta a tus mayores|Pergunte aos mais velhos
Une question, une voix, un mot sauvé.|One question, one voice, one word saved.|Una pregunta, una voz, una palabra salvada.|Uma pergunta, uma voz, uma palavra salva.
Enregistrer|Record|Grabar|Gravar
Entrer|Enter|Entrar|Entrar
Réserver|Book|Reservar|Reservar
Réservée|Booked|Reservada|Reservada
places libres|seats left|plazas libres|vagas livres
En cours|Live now|En curso|Ao vivo
Toutes les langues|All languages|Todas las lenguas|Todas as línguas
Nom de langue|Language name|Nombre de lengua|Nome da língua
Pays|Country|País|País
Famille|Family|Familia|Família
Transmission|Transmission|Transmisión|Transmissão
Partout|Everywhere|En todas partes|Em toda parte
Afrique|Africa|África|África
Hors d’Afrique|Outside Africa|Fuera de África|Fora da África
Effacer les filtres|Clear filters|Borrar filtros|Limpar filtros
Ouvrir une salle|Open a room|Abrir una sala|Abrir uma sala
Se parler|Talk together|Hablar juntos|Conversar
À toi de jouer|Your turn to play|Te toca jugar|Sua vez de jogar
Cousins à plaisanterie|Joking cousins|Primos de broma|Primos de brincadeira
Transmise|Passed on|Transmitida|Transmitida
Fragile|Fragile|Frágil|Frágil
En recul|Declining|En retroceso|Em recuo
Derniers locuteurs|Last speakers|Últimos hablantes|Últimos falantes
Éteinte|Extinct|Extinta|Extinta
Mes premiers mots|My first words|Mis primeras palabras|Minhas primeiras palavras
Les salles|Rooms|Las salas|As salas
Saluer|Greet|Saludar|Saudar
Remercier|Thank|Agradecer|Agradecer
Accueillir|Welcome|Dar la bienvenida|Dar as boas-vindas
Dire son nom|Say your name|Decir tu nombre|Dizer seu nome`.split('\n').map((l) => { const [fr, en, es, pt] = l.split('|'); return [fr, { en, es, pt }]; }));
const CLE_LANGUE = 'afrolang-langue';
const langueDuNavigateur = () => (navigator.languages || [navigator.language || 'fr']).map((l) => l.slice(0, 2).toLowerCase()).find((l) => TRADUITES.includes(l)) || 'fr';
const REGLAGES = Vue.reactive({ langue: (() => { try { const l = localStorage.getItem(CLE_LANGUE); return TRADUITES.includes(l) ? l : langueDuNavigateur(); } catch (e) { return langueDuNavigateur(); } })() });
Vue.watch(() => REGLAGES.langue, (l) => { try { localStorage.setItem(CLE_LANGUE, l); } catch (e) { /* sans mémoire */ } }, { immediate: true });
const traduire = (t) => (REGLAGES.langue === 'fr' ? t : TEXTES[t]?.[REGLAGES.langue] || t);

export { LANGUES_SITE, TRADUITES, TEXTES, CLE_LANGUE, langueDuNavigateur, REGLAGES, traduire };
