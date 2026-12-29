<script setup lang="ts">
/** Choisir un pays : une liste filtrée à la frappe, jamais la carte seule. */
import { CODES } from '~/marche/calculs'
import { plat } from '~/marche/comprendre'

const props = defineProps<{ libelle: string, vide?: string, permis?: string[] }>()
const valeur = defineModel<string>({ required: true })
const { x, nom } = useMarche()
const ouverte = ref(false)
const q = ref('')
const liste = computed(() => (props.permis ?? CODES).map(c => ({ c, n: nom(c) })).filter(p => !q.value.trim() || plat(p.n).split(/[ ,'’()-]+/).some(m => m.startsWith(plat(q.value))) || plat(p.n).startsWith(plat(q.value))).sort((a, b) => a.n.localeCompare(b.n)))
const choisir = (c: string) => { valeur.value = c; ouverte.value = false; q.value = '' }
</script>

<template>
  <button type="button" class="pk" @click="ouverte = true">
    <MarcheAzmDrapeau v-if="valeur" :pays="valeur" /><MarcheAzmIcone v-else nom="world" />
    <span><small>{{ libelle }}</small><b>{{ valeur ? nom(valeur) : vide ?? x('commun.choisir_pays') }}</b></span>
    <MarcheAzmIcone class="fl" nom="chevron-down" />
  </button>
  <MarcheAzmFenetre v-model="ouverte" :titre="x('commun.quel_pays')">
    <label class="ch"><span class="sr-only">{{ x('commun.filtrer') }}</span><input v-model="q" type="search" autocomplete="off" :placeholder="x('commun.ex_pays')" @keydown.enter.prevent="liste[0] && choisir(liste[0].c)"></label>
    <button v-if="valeur && vide" type="button" class="l" style="margin-top: .5rem" @click="choisir('')">{{ vide }}</button>
    <div class="liste-choix s2"><button v-for="p in liste" :key="p.c" type="button" :aria-pressed="p.c === valeur" @click="choisir(p.c)"><MarcheAzmDrapeau :pays="p.c" />{{ p.n }}</button></div>
    <p v-if="!liste.length" class="vide">{{ x('commun.aucun_pays') }}</p>
  </MarcheAzmFenetre>
</template>
