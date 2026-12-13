<template>
  <!-- Les règles d'admissibilité des voix (FR-040), en texte fixe : elles
       valent pour tout concours, le règlement saisi n'a pas à les répéter. -->
  <details class="rounded-lg bg-af-fond/50 px-4 py-3 text-[13px]/[1.6] text-af-corps">
    <summary class="cursor-pointer font-bold text-af-encre">{{ $t('jeu.regles_vote.titre') }}</summary>
    <ul class="mt-2 list-disc space-y-1 ps-5">
      <li>{{ $t('jeu.regles_vote.paires') }}</li>
      <li>{{ $t('jeu.regles_vote.classement') }}</li>
      <li>{{ $t('jeu.regles_vote.exclus') }}</li>
      <li>{{ $t('jeu.regles_vote.decompte') }}</li>
    </ul>
  </details>
</template>
