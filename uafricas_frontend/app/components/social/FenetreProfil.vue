<script setup lang="ts">
/**
 * La fenêtre « Profil » (maquette : `<dialog>` des profils) : la fiche d'un
 * membre, ouverte d'un nom cliqué. « Écrire » ouvre la discussion dans la
 * messagerie, seulement entre amis.
 */
const { membreVu, fermerProfil } = useProfilFenetre()
const { amisPresence, demandeOuverture } = useMessagerie()
const { appeler } = useAppels()

const fenetre = ref<HTMLDialogElement | null>(null)
const ami = computed(() => amisPresence.value.find(a => a.id === membreVu.value?.id) ?? null)

watch(membreVu, async (m) => {
  await nextTick()
  if (m && !fenetre.value?.open) fenetre.value?.showModal()
  if (!m && fenetre.value?.open) fenetre.value.close()
})

function ecrire() {
  const m = membreVu.value
  fermerProfil()
  if (m) demandeOuverture.value = m
}
function surAppel(video: boolean) {
  const m = membreVu.value
  fermerProfil()
  if (m) appeler(m.id, video)
}
</script>

<template>
  <Teleport to="body">
    <dialog
      ref="fenetre"
      class="fixed inset-0 m-auto max-h-[min(720px,calc(100vh-32px))] w-[min(420px,calc(100vw-24px))] overflow-hidden rounded-lg bg-af-surface p-0 shadow-md backdrop:bg-af-encre/45"
      @close="fermerProfil"
      @click.self="fermerProfil"
    >
      <SocialProfilFenetre
        v-if="membreVu"
        :key="membreVu.id"
        :ami="membreVu"
        :en-ligne="ami?.en_ligne ?? false"
        :peut-ecrire="!!ami"
        seule
        class="max-h-[min(720px,calc(100vh-32px))]"
        @fermer="fermerProfil"
        @ecrire="ecrire"
        @appeler="surAppel"
      />
    </dialog>
  </Teleport>
</template>
