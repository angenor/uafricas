<script setup lang="ts">
/** Un choix : icône, nom, ce que cela veut dire. Une vraie case, donc le clavier marche. */
const props = defineProps<{ nom?: string, valeur: string, icone?: string, titre: string, texte?: string, conseil?: string, clair?: boolean, plusieurs?: boolean }>()
const choix = defineModel<string | string[]>({ required: true })
const actif = computed(() => (Array.isArray(choix.value) ? choix.value.includes(props.valeur) : choix.value === props.valeur))
const basculer = () => {
  if (!Array.isArray(choix.value)) { choix.value = props.valeur; return }
  choix.value = actif.value ? choix.value.filter(x => x !== props.valeur) : [...choix.value, props.valeur]
}
</script>

<template>
  <label class="flex cursor-pointer gap-3 rounded-lg border-2 p-4 has-focus-visible:outline-3 has-focus-visible:outline-offset-2 has-focus-visible:outline-af-chocolat" :class="actif ? 'border-af-chocolat bg-af-sable' : ['border-transparent hover:border-af-atone-2', clair ? 'bg-af-surface' : 'bg-af-fond']">
    <LibrafricaIcone v-if="icone" :nom="icone" class="size-7 text-af-chocolat" />
    <span class="min-w-0 flex-1 [overflow-wrap:anywhere]"><b class="font-semibold">{{ titre }}</b><em v-if="conseil" class="ms-2 inline-block rounded-full bg-af-vert/10 px-2.5 text-[14px] font-semibold text-af-vert not-italic">{{ conseil }}</em><small v-if="texte" class="block text-[17px] leading-[1.45] text-af-atone">{{ texte }}</small></span>
    <input :type="plusieurs ? 'checkbox' : 'radio'" :name="nom" :value="valeur" :checked="actif" class="mt-0.5 size-5 shrink-0 accent-af-chocolat focus:outline-none" @change="basculer">
  </label>
</template>
