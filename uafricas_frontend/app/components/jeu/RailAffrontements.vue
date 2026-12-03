<template>
  <!--
    Rail des pages d'affrontement (Qui l'emporte ?, Mes duels…) : comment on
    gagne, puis les autres façons d'affronter la communauté. Sans rail, le
    gabarit `africans` laisse la colonne de droite vide sur grand écran.
  -->
  <section v-if="astuces.length" class="flex flex-col gap-3 rounded-[14px] border border-af-bordure bg-af-surface p-4" aria-labelledby="titre-comment-gagner">
    <h2 id="titre-comment-gagner" class="flex items-center gap-2 text-[15px]/[1.4] font-bold text-af-encre">
      <font-awesome-icon icon="fa-solid fa-lightbulb" class="text-af-or" />
      Comment gagner
    </h2>
    <ol class="flex flex-col gap-3" role="list">
      <li v-for="(a, i) in astuces" :key="a" class="flex gap-3 text-[13px]/[1.45] text-af-corps">
        <span class="grid size-7 shrink-0 place-items-center rounded-full bg-af-chocolat/10 text-[12px] font-extrabold text-af-chocolat">{{ i + 1 }}</span>
        {{ a }}
      </li>
    </ol>
  </section>

  <section class="flex flex-col gap-3 rounded-[14px] border border-af-bordure bg-af-surface p-4" aria-labelledby="titre-autres-affrontements">
    <h2 id="titre-autres-affrontements" class="text-[15px]/[1.4] font-bold text-af-encre">Autres affrontements</h2>
    <ul class="flex flex-col gap-2" role="list">
      <li v-for="j in JEUX.filter(x => x.vers !== actuel)" :key="j.vers">
        <NuxtLink :to="j.vers" class="group flex items-center gap-3 rounded-xl p-1.5 transition hover:bg-af-fond">
          <span class="grid size-10 shrink-0 place-items-center rounded-xl text-[16px] text-white shadow-[0_3px_0_rgb(0_0_0/0.15)]" :class="j.fond" aria-hidden="true">
            <font-awesome-icon :icon="j.icone" />
          </span>
          <span class="flex min-w-0 flex-col">
            <span class="text-[14px] font-extrabold text-af-encre group-hover:text-af-chocolat">{{ j.titre }}</span>
            <span class="truncate text-[12px] text-af-atone">{{ j.texte }}</span>
          </span>
        </NuxtLink>
      </li>
    </ul>
  </section>
</template>

<script setup lang="ts">
withDefaults(defineProps<{
  /** Route de la page courante, retirée de la liste. */
  actuel: string
  astuces?: string[]
}>(), { astuces: () => [] })

const JEUX = [
  { vers: '/activites/batailles', icone: 'fa-solid fa-fire', titre: 'Qui l\'emporte ?', texte: 'Deux photos, un vote', fond: 'bg-af-orange' },
  { vers: '/activites/duels', icone: 'fa-solid fa-hand-fist', titre: 'Duels entre amis', texte: 'La même série, le meilleur gagne', fond: 'bg-[#2fbf4a]' },
  { vers: '/activites/joutes', icone: 'fa-solid fa-feather', titre: 'Bataille des alliances', texte: 'Joutes entre peuples alliés', fond: 'bg-af-vert' },
  { vers: '/activites/concours', icone: 'fa-solid fa-camera', titre: 'Concours', texte: 'Photo ou vidéo, vote à l\'aveugle', fond: 'bg-af-chocolat' },
  { vers: '/activites/championship', icone: 'fa-solid fa-trophy', titre: 'Championship', texte: 'Faites monter votre pays', fond: 'bg-af-indigo' },
]
</script>
