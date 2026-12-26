<script setup lang="ts">
/** « Montrez-le » : une photo, un document PDF ou un lien. */
const photo = defineModel<File | null>('photo', { required: true })
const doc = defineModel<File | null>('document', { required: true })
const lien = defineModel<string>('lien', { required: true })
const { t } = useI18n()
const CHOIX = [
  { cle: 'photo', d: ICONES.photo, accept: 'image/jpeg,image/png,image/webp', max: 15 },
  { cle: 'document', d: ICONES.document, accept: 'application/pdf', max: 10 },
] as const
type Choix = (typeof CHOIX)[number]
const fichier = (c: Choix) => (c.cle === 'photo' ? photo.value : doc.value)
const poser = (c: Choix, f: File | null) => { if (c.cle === 'photo') photo.value = f; else doc.value = f }
const trop = ref('')
function choisir(c: Choix, ev: Event) {
  const champ = ev.target as HTMLInputElement
  const f = champ.files?.[0] ?? null
  champ.value = ''
  if (!f) return
  trop.value = f.size > c.max * 1024 * 1024 ? t('goodways.raconter.trop_lourd', { n: c.max }) : ''
  if (!trop.value) poser(c, f)
}
</script>

<template>
  <div class="flex flex-col gap-[22px]">
    <div>
      <p class="mb-2.5 font-(family-name:--font-af-titre) text-[22px] leading-tight">{{ t('goodways.raconter.montrez') }}</p>
      <div class="grid grid-cols-2 gap-3">
        <div v-for="c in CHOIX" :key="c.cle" class="relative">
          <label
            class="flex min-h-[140px] cursor-pointer flex-col items-center justify-center gap-1 rounded-lg border border-af-chocolat p-3.5 text-center focus-within:outline-3 focus-within:outline-offset-3 focus-within:outline-af-indigo hover:bg-af-sable md:min-h-[168px]"
            :class="fichier(c) ? 'bg-af-sable' : 'border-dashed bg-af-surface'"
          >
            <input type="file" class="sr-only" :accept="c.accept" @change="choisir(c, $event)">
            <GoodwaysIcone :d="fichier(c) ? ICONES.coche : c.d" :taille="44" :trait="1.5" class="text-af-chocolat" />
            <b class="font-(family-name:--font-af-titre) text-lg leading-tight font-normal md:text-[22px]">{{ t(`goodways.raconter.${c.cle}`) }}</b>
            <small class="text-sm wrap-anywhere text-af-atone md:text-base" aria-live="polite">{{ fichier(c)?.name.slice(0, 40) ?? t(`goodways.raconter.${c.cle}_dit`) }}</small>
          </label>
          <button v-if="fichier(c)" type="button" class="absolute end-1 top-1 grid size-11 place-items-center rounded-full text-af-chocolat hover:bg-af-sable-fonce" :aria-label="t('goodways.raconter.enlever')" @click="poser(c, null)"><GoodwaysIcone d="M6 6l12 12M18 6L6 18" :trait="2.4" /></button>
        </div>
      </div>
      <p v-if="trop" role="alert" class="mt-2 font-bold text-af-faux">{{ trop }}</p>
    </div>
    <div>
      <label for="gw-lien" class="mb-2.5 block font-(family-name:--font-af-titre) text-[22px] leading-tight">{{ t('goodways.raconter.lien') }}</label>
      <input id="gw-lien" v-model="lien" type="url" maxlength="500" placeholder="https://" class="min-h-[54px] w-full rounded-lg border border-af-bordure bg-af-surface px-4 text-lg focus:border-af-chocolat">
    </div>
    <p class="flex items-center gap-3 leading-snug text-af-corps"><GoodwaysIcone :d="ICONES.bouclier" :taille="30" :trait="1.7" class="text-af-chocolat" /><span>{{ t('goodways.raconter.accord') }}</span></p>
  </div>
</template>
