-- Codimoi : traductions anglaises des 66 proverbes du site écrites par la maquette v110.
-- Suppose la migration 103 et le seed 017. Rejouable : une traduction relue par l'équipe
-- n'est pas réécrite. Un proverbe absent de la base est ignoré. Les traductions sont
-- marquées « automatique » : personne ne les a encore relues.
BEGIN;
WITH t(fr, titre, texte) AS (VALUES
    ('La vraie beauté est dans le caractère.', 'True beauty lies in character.', 'What makes someone beautiful is their conduct and kindness, far more than their looks.'),
    ('Ce n’est pas le jour du combat qu’on aiguise sa lance.', 'The day of battle is not the day to sharpen your spear.', 'You must prepare long in advance, well before the trial comes.'),
    ('Toute calebasse a son couvercle.', 'Every calabash has its lid.', 'Everyone eventually meets the person who suits them, as a lid finds its vessel.'),
    ('Un homme se mesure à ce qu’il fait, non à ce qu’il dit.', 'A man is measured by what he does, not by what he says.', 'Deeds, not fine words, reveal a person’s worth.'),
    ('Le remède que tu refuses à ta plaie, ne l’applique pas à celle d’autrui.', 'Do not put on another’s wound the remedy you refuse for your own.', 'Do not impose on others what you would refuse to endure yourself.'),
    ('Qui a du poil aux jambes ne traverse pas le feu.', 'Whoever has hairy legs does not walk through fire.', 'Avoid situations where your own weakness puts you directly in danger.'),
    ('La vache bouscule son veau, mais ne le hait pas.', 'The cow jostles her calf but does not hate it.', 'Parents punish their children without ever ceasing to love them.'),
    ('Montre ton or à un ignorant, il en fera une hache.', 'Show your gold to a fool and he will make an axe of it.', 'Entrust something precious only to someone able to judge its value.'),
    ('La fourmi va lentement, mais elle arrive.', 'The ant goes slowly, but it arrives.', 'Moving without haste but without pause gets you there more surely than rushing.'),
    ('Tout a une fin, sauf la banane qui en a deux.', 'Everything has an end, except the banana, which has two.', 'Said with humour: nothing in this world lasts forever, everything ends one day.'),
    ('On dit devant le cadavre du lion ce qu’on taisait de son vivant.', 'Before the lion’s carcass people say what they kept quiet while it lived.', 'People dare to criticise the powerful once they have fallen, though they feared them when they ruled.'),
    ('Même une grande pirogue peut chavirer.', 'Even a great canoe can capsize.', 'No one is safe from a fall, not even the strongest or most solid.'),
    ('Le cheval soigné par deux palefreniers meurt de faim.', 'The horse tended by two grooms dies of hunger.', 'When a task has two people in charge, each relies on the other and it ends up neglected.'),
    ('Si l’ombre ne vient pas à la chèvre, la chèvre ira à l’ombre.', 'If the shade does not come to the goat, the goat will go to the shade.', 'What you need does not come by itself: you must move and make the effort to get it.'),
    ('L’orphelin a Dieu pour père.', 'The orphan has God for a father.', 'Someone with no one left to protect them remains in God’s care.'),
    ('Le temps est comme l’oiseau : si tu ne l’attrapes pas, il s’enfuit.', 'Time is like a bird: if you do not catch it, it flies away.', 'A chance not taken at the right moment is lost for good.'),
    ('On ne juge pas le python à sa longueur.', 'You do not judge a python by its length.', 'Size is impressive, but says nothing of real strength or true danger.'),
    ('Retourner chercher ce qu’on a oublié n’a rien de honteux.', 'There is no shame in going back for what you forgot.', 'Returning to your past and your roots to take back what was lost is wisdom, not a step backwards.'),
    ('Quand l’œil pleure, le nez ne se réjouit pas.', 'When the eye weeps, the nose does not rejoice.', 'One person’s misfortune also touches those close to them, who cannot rejoice in it.'),
    ('Le coq étranger chante dès son arrivée au village.', 'The foreign rooster crows as soon as it reaches the village.', 'Someone of weight makes themselves heard and feels at ease wherever they arrive.'),
    ('Même amaigri, l’éléphant ne s’aventure pas sur un pont de lianes.', 'Even when thin, the elephant does not venture onto a bridge of vines.', 'Even when weakened, one keeps the good sense not to risk one’s life needlessly.'),
    ('Qui se fait paillasson finit piétiné.', 'Whoever makes himself a doormat ends up trampled.', 'Someone who always gives way invites others to treat them without respect.'),
    ('Le chien amoureux ne craint pas la pluie.', 'The dog in love does not fear the rain.', 'Love blinds us to obstacles: we brave everything to reach the one we love.'),
    ('Aussi longue que soit la nuit, l’aube finira par poindre.', 'However long the night, dawn will break.', 'Hardships come to an end; hold on until things become clear.'),
    ('L’homme est un piment : qui n’y a pas goûté ignore sa brûlure.', 'Man is a chilli: whoever has not tasted him does not know his burn.', 'Do not judge someone’s strength before seeing them at work.'),
    ('Quand le propriétaire du lit veut dormir, l’invité roule sa natte.', 'When the owner of the bed wants to sleep, the guest rolls up his mat.', 'When the master of the house returns, whoever was enjoying his place must give it back.'),
    ('Personne ne peut déraciner l’arbre que Dieu a planté.', 'No one can uproot the tree that God has planted.', 'What divine will has established, no human hand can undo.'),
    ('Celui qui attend la chance risque d’attendre un an.', 'Whoever waits for luck may wait a year.', 'Relying on chance wastes time: better to act than to hope.'),
    ('L’oiseau qui quitte le sol pour une fourmilière reste à terre.', 'The bird that leaves the ground for an anthill is still on the ground.', 'A small move changes nothing really: you remain at the same level as before.'),
    ('Avant de réclamer un siège, regarde comment sont assis tes hôtes.', 'Before asking for a seat, look at how your hosts are sitting.', 'A visitor observes the customs of those who welcome him before asking for anything.'),
    ('Qui a de l’eau dans la bouche ne souffle pas sur le feu.', 'Whoever has water in his mouth does not blow on the fire.', 'You cannot do two opposite things at once: you must choose.'),
    ('L’œil a beau regarder l’arachide, il ne peut pas la manger.', 'The eye may well look at the peanut, it cannot eat it.', 'Said to the envious: you may covet what I have, you will not take it.'),
    ('Un regard mauvais n’a jamais tué le margouillat sur son mur.', 'An evil look has never killed the lizard on its wall.', 'The hatred or envy of others is not enough to bring down its target.'),
    ('Le cultivateur n’a pas semé de farine : il a labouré son champ.', 'The farmer did not sow flour: he ploughed his field.', 'No result comes ready-made; the long groundwork must be done first.'),
    ('Le veau docile tète toutes les vaches du champ.', 'The gentle calf suckles from every cow in the field.', 'With gentleness and good manners, you get what you want from everyone.'),
    ('Qui a les doigts n’a pas la bague.', 'Whoever has the fingers does not have the ring.', 'Luck often falls on those who cannot use it, and misses those who could.'),
    ('Les jurons ne font qu’engraisser le voleur.', 'Oaths only fatten the thief.', 'Whoever swears loudest to his good faith is often the one who lies most.'),
    ('La sardine est maigre, mais c’est un poisson de qualité.', 'The sardine is thin, but it is a quality fish.', 'Small size or a modest look takes nothing away from a thing’s true worth.'),
    ('L’enfant peut mourir, le compérage ne se défait pas.', 'The child may die, the bond of godparents does not break.', 'Ties woven between two families outlive what gave birth to them.'),
    ('Fuis la compagnie du menteur ; si tu ne peux le fuir, ne le crois pas.', 'Flee the liar’s company; if you cannot flee him, do not believe him.', 'Stay away from liars, or at least never give them your trust.'),
    ('Si l’on te vante les pâturages d’ailleurs, continue de faire paître ton troupeau.', 'If they praise the pastures elsewhere, keep grazing your own herd.', 'Do not be tempted by grass elsewhere; take care of what you have.'),
    ('La parole est une eau qui coule : on ne la ramasse pas avec les doigts.', 'Speech is running water: you do not pick it up with your fingers.', 'A word once spoken cannot be taken back; think before you speak.'),
    ('Envoie quelqu’un à ta place : tes pieds se reposeront, ton cœur non.', 'Send someone in your place: your feet will rest, your heart will not.', 'Delegating a task spares you fatigue, but not the worry of seeing it badly done.'),
    ('Même la nuit, le lait reste blanc.', 'Even at night, milk stays white.', 'The nature of a thing does not depend on who looks: it remains even when shadow hides it.'),
    ('L’âne n’a pas reçu de cornes, et c’est tant mieux.', 'The donkey was given no horns, and so much the better.', 'Luckily, brutes do not always have the means to do harm to match their temper.'),
    ('Le léopard rentre ses griffes en terre étrangère.', 'The leopard draws in its claws in a foreign land.', 'Far from home, or to charm others, people gladly hide their faults and true nature.'),
    ('On lâche vite le couteau saisi par la lame.', 'You quickly let go of a knife seized by the blade.', 'Whoever attacks someone stronger soon understands he must give up.'),
    ('Le rat et le serpent ne font jamais bon ménage.', 'The rat and the snake never get along.', 'Some natures are incompatible: no use trying to make them live together.'),
    ('Une seule dent cariée finit par gâter toute la mâchoire.', 'A single rotten tooth ends up spoiling the whole jaw.', 'One bad companion ends up corrupting the whole group around him.'),
    ('Quand tu portes un panier d’œufs, ne danse pas.', 'When you carry a basket of eggs, do not dance.', 'When you are in charge of fragile things, stay careful and measured.'),
    ('On ne montre pas le chemin au vieux gorille.', 'You do not show the way to the old gorilla.', 'You teach nothing to someone already shaped by experience; he knows his road.'),
    ('Les papillons sucent la canne à sucre et fuient le piment.', 'Butterflies sip sugar cane and flee the chilli.', 'Everyone seeks what is pleasant and turns away from what hurts.'),
    ('Un piège à rat ne retient pas l’éléphant.', 'A rat trap does not hold an elephant.', 'A petty quarrel has no hold on a great person.'),
    ('Dire bonjour à quelqu’un n’est pas encore être son ami.', 'Greeting someone does not yet make you their friend.', 'Simple politeness is not enough to create a true friendship.'),
    ('Pour régler une grande palabre, on ne vient pas avec des noix de cola.', 'To settle a great dispute, you do not come with kola nuts.', 'A serious conflict demands much more than small gestures of goodwill.'),
    ('L’amour et la haine sont tous deux enfants du vin.', 'Love and hatred are both children of wine.', 'Drunkenness can bring people together as easily as set them against each other.'),
    ('Tu es encore dans l’eau et tu essores déjà tes habits.', 'You are still in the water and already wringing out your clothes.', 'Do not claim victory until the matter is truly over.'),
    ('On lance des pierres à l’arbre qui porte des fruits.', 'People throw stones at the tree that bears fruit.', 'The more you succeed or hold power, the more envy and criticism you attract.'),
    ('Le faux pas de celui qui marche devant avertit ceux qui suivent.', 'The stumble of the one in front warns those who follow.', 'The mistakes of those before us teach us to avoid the same traps.'),
    ('La pluie ne se gêne pas : elle mouille même la belle-mère.', 'The rain has no shame: it wets even the mother-in-law.', 'Justice must strike everyone alike, whatever their rank.'),
    ('La blessure d’une parole ne guérit pas.', 'The wound of a word does not heal.', 'Words that hurt leave a mark that time does not erase.'),
    ('L’éléphant naît avec ses chaussures.', 'The elephant is born with its shoes on.', 'A child of a wealthy family has from birth what others must earn.'),
    ('Qui a été trempé par l’orage ne craint plus la bruine.', 'Whoever was soaked by the storm no longer fears the drizzle.', 'Someone who has come through great trials is no longer touched by small ones.'),
    ('On ne reproche pas à la punaise qu’on écrase de sentir mauvais.', 'You do not blame the stink bug you crush for smelling bad.', 'When you have wronged someone, you must expect them to react.'),
    ('Maison dont rien ne sort, maison où rien n’entre.', 'A house nothing leaves is a house nothing enters.', 'Whoever never gives anything ends up receiving nothing from others.'),
    ('Qui dédaigne le conseil d’un frère finit par se briser le bras.', 'Whoever scorns a brother’s advice ends up breaking his arm.', 'Ignoring the advice of those close to you invites misfortunes you could easily have avoided.')
)
INSERT INTO culture.codimoi_traduction (codimoi_id, langue, titre, texte, origine)
SELECT c.id, 'en', t.titre, t.texte, 'automatique'
  FROM t JOIN culture.codimoi c
    ON regexp_replace(translate(btrim(c.contenu), '’', ''''), '[ .!«»]+$', '') = regexp_replace(translate(t.fr, '’', ''''), '[ .!«»]+$', '')
 WHERE c.deleted_at IS NULL AND c.cle_idempotence IS NULL
ON CONFLICT (codimoi_id, langue) DO UPDATE SET titre = EXCLUDED.titre, texte = EXCLUDED.texte
 WHERE culture.codimoi_traduction.origine = 'automatique';
COMMIT;
