<script setup lang="ts">
/** Choisir un produit : les filières par famille, puis « Autre » écrit à la main (`autre`). */
import { filiereRepond } from '~/marche/comprendre'

const props = defineProps<{ libelle: string, vide?: string, sansAutre?: boolean, permis?: string[] }>()
const valeur = defineModel<string>({ required: true })
const autre = defineModel<string>('autre', { default: '' })
const { x, atlas, nomFiliere, nomFamille } = useMarche()
const ouverte = ref(false)
const q = ref('')
const FAMILLES = ['agriculture', 'peche_elevage', 'industrie', 'mines', 'energie', 'services']
const groupes = computed(() => FAMILLES.map(k => ({ k, l: (atlas.value?.filieres ?? []).filter(f => f.famille === k && (!props.permis || props.permis.includes(f.slug)) && (filiereRepond(f, q.value) || nomFiliere(f.slug).toLowerCase().includes(q.value.toLowerCase()))) })).filter(g => g.l.length))
const choisir = (f: string) => { valeur.value = f; autre.value = ''; ouverte.value = false; q.value = '' }
const ecrire = () => {
  const n = q.value.trim().slice(0, 40)
  if (n.length < 2) return
  valeur.value = ''; autre.value = n; ouverte.value = false; q.value = ''
}
</script>

<template>
  <button type="button" class="pk" @click="ouverte = true">
    <MarcheAzmIcone :filiere="valeur || null" />
    <span><small>{{ libelle }}</small><b>{{ valeur || autre ? nomFiliere(valeur, autre) : vide ?? x('commun.choisir_produit') }}</b></span>
    <MarcheAzmIcone class="fl" nom="chevron-down" />
  </button>
  <MarcheAzmFenetre v-model="ouverte" :titre="x('commun.quel_produit')">
    <label class="ch"><span class="sr-only">{{ x('commun.filtrer') }}</span><input v-model="q" type="search" maxlength="60" autocomplete="off" :placeholder="x('commun.ex_produit')" @keydown.enter.prevent="groupes[0] ? choisir(groupes[0].l[0]!.slug) : ecrire()"></label>
    <button v-if="(valeur || autre) && vide" type="button" class="l" style="margin-top: .5rem" @click="choisir('')">{{ vide }}</button>
    <section v-for="g in groupes" :key="g.k" class="s2"><h3 style="margin-bottom: .5rem">{{ nomFamille(g.k) }}</h3><div class="liste-choix"><button v-for="f in g.l" :key="f.slug" type="button" :aria-pressed="f.slug === valeur" @click="choisir(f.slug)"><MarcheAzmIcone :filiere="f.slug" />{{ nomFiliere(f.slug) }}</button></div></section>
    <p v-if="!groupes.length" class="nt s2">{{ x('commun.aucun_produit') }}</p>
    <div v-if="!sansAutre" class="s2"><button v-if="q.trim().length > 1" type="button" class="b" @click="ecrire"><MarcheAzmIcone nom="plus" />{{ x('commun.autre_dit', { produit: q.trim() }) }}</button><p v-else class="nt">{{ x('commun.autre_aide') }}</p></div>
  </MarcheAzmFenetre>
</template>
