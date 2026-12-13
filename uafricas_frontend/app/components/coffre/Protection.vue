<template>
  <!-- Ce que le coffre garantit, en mots simples : le membre doit pouvoir y croire. -->
  <AfricansPanneau titre="Comment vos documents sont protégés" icone="fa-solid fa-shield-halved">
    <ul class="flex flex-col gap-3 text-[14px]/[1.5] text-af-corps">
      <li class="flex gap-3">
        <font-awesome-icon icon="fa-solid fa-lock" class="mt-1 size-3.5 shrink-0 text-af-chocolat" />
        Chaque fichier est chiffré dès l’envoi, avec sa propre clé. Une copie des fichiers ou de la base ne suffit pas à les lire.
      </li>
      <li class="flex gap-3">
        <font-awesome-icon icon="fa-solid fa-users" class="mt-1 size-3.5 shrink-0 text-af-chocolat" />
        Seuls les membres que le propriétaire invite, parmi ses amis, ouvrent le coffre. Rien n’est publié ni montré dans le fil.
      </li>
      <li class="flex gap-3">
        <font-awesome-icon icon="fa-solid fa-clock-rotate-left" class="mt-1 size-3.5 shrink-0 text-af-chocolat" />
        Chaque ouverture, dépôt ou retrait est noté au journal, que le propriétaire relit.
      </li>
    </ul>
  </AfricansPanneau>
</template>
