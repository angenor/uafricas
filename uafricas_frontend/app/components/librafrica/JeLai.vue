<script setup lang="ts">
/** « Je l'ai » : l'auteur ouvre son texte à cette personne seulement, ou le dépose pour tous. */
const props = defineProps<{ demande: { id: string, texte: string } }>()
const emit = defineEmits<{ fait: [] }>()
const { t } = useI18n()
const { repondrePrive } = useReponsesLibrafrica()
const { messageErreur, langue } = useDepotLibrafrica()
const f = reactive({ prive: true, titre: '', copie: false, jours: 30, accord: false })
const fichier = shallowRef<File | null>(null)
const erreur = ref('')
const enCours = ref(false)
const POIDS_MAX = 45 * 1024 * 1024
async function partager() {
  if (!f.prive) { await navigateTo({ path: '/bibliotheque/numerique', query: { vue: 'partager', recherche: props.demande.id } }); return }
  erreur.value = ''
  if (!fichier.value) { erreur.value = t('librafrica.jelai.manque'); return }
  if (fichier.value.size > POIDS_MAX) { erreur.value = t('librafrica.jelai.trop_lourd'); return }
  const envoi = new FormData()
  envoi.append('donnees', JSON.stringify({ titre: f.titre, copie: f.copie, jours: f.jours || null, accord: f.accord, langue: langue.value }))
  envoi.append('fichier', fichier.value)
  enCours.value = true
  try { await repondrePrive(props.demande.id, envoi); emit('fait') }
  catch (e) { erreur.value = messageErreur(e) }
  finally { enCours.value = false }
}
const CHOIX = [[true, 'cadenas', 'prive'], [false, 'echelle-plusieurs', 'tous']] as const
</script>

<template>
  <form class="grid gap-5" @submit.prevent="partager">
    <p class="text-[19px] font-semibold wrap-anywhere">{{ demande.texte }}</p>
    <fieldset class="grid gap-2.5">
      <legend class="mb-2" :class="INTITULE_LIBRAFRICA">{{ t('librafrica.jelai.comment') }}</legend>
      <label v-for="[v, icone, cle] in CHOIX" :key="cle" class="flex cursor-pointer items-center gap-3.5 rounded-lg border border-af-atone-2 bg-af-surface px-4 py-3 leading-snug has-checked:border-af-chocolat has-checked:bg-af-sable">
        <LibrafricaIcone :nom="icone" class="size-7 shrink-0 text-af-chocolat" /><span class="min-w-0 flex-1"><b class="block font-semibold">{{ t(`librafrica.jelai.${cle}`) }}</b><small class="text-[16px] text-af-atone">{{ t(`librafrica.jelai.${cle}_texte`) }}</small></span>
        <input v-model="f.prive" type="radio" name="partage" :value="v" class="size-5 shrink-0 accent-af-chocolat">
      </label>
    </fieldset>
    <template v-if="f.prive">
      <label :class="INTITULE_LIBRAFRICA">{{ t('librafrica.jelai.titre') }}<input v-model="f.titre" maxlength="300" required :class="CHAMP_LIBRAFRICA"></label>
      <label :class="INTITULE_LIBRAFRICA">{{ t('librafrica.jelai.fichier') }}<input type="file" accept=".pdf,image/*,audio/*" :class="CHAMP_LIBRAFRICA" class="cursor-pointer file:me-3 file:rounded file:bg-af-or file:px-3 file:py-1 file:font-semibold file:text-af-chocolat-fonce" @change="fichier = ($event.target as HTMLInputElement).files?.[0] ?? null"><small class="font-af mt-1.5 block text-[16px] text-af-atone">{{ t('librafrica.jelai.formats') }}</small></label>
      <div class="grid gap-5 sm:grid-cols-2">
        <label :class="INTITULE_LIBRAFRICA">{{ t('librafrica.jelai.peut') }}<select v-model="f.copie" :class="CHAMP_LIBRAFRICA"><option :value="false">{{ t('librafrica.jelai.lire') }}</option><option :value="true">{{ t('librafrica.jelai.garder') }}</option></select></label>
        <label :class="INTITULE_LIBRAFRICA">{{ t('librafrica.jelai.pendant') }}<select v-model="f.jours" :class="CHAMP_LIBRAFRICA"><option v-for="j in [7, 30]" :key="j" :value="j">{{ t('librafrica.jelai.jours', { n: j }) }}</option><option :value="0">{{ t('librafrica.jelai.sans_limite') }}</option></select></label>
      </div>
      <label class="flex cursor-pointer items-start gap-3 text-[18px] leading-snug"><input v-model="f.accord" type="checkbox" required class="mt-0.5 size-6 shrink-0 accent-af-chocolat">{{ t('librafrica.jelai.accord') }}</label>
    </template>
    <p v-if="erreur" role="alert" class="font-semibold text-af-faux">{{ erreur }}</p>
    <button class="justify-self-start" :class="BOUTON_PLEIN_LIBRAFRICA" :disabled="enCours">{{ t(enCours ? 'librafrica.jelai.en_cours' : f.prive ? 'librafrica.jelai.partager' : 'librafrica.jelai.deposer') }}</button>
    <p class="border-t border-af-bordure pt-4 text-af-atone">{{ t('librafrica.jelai.pas_auteur') }}</p>
  </form>
</template>
