<template>
  <!-- « Aujourd'hui pour vous » (note v2, partie 12) : la date, trois encarts
       du jour plus ceux qu'on a épinglés, « Régler ». Le seul bouton plein de
       la colonne est « Relever le défi » ; les autres ont un cadre. -->
  <section :aria-labelledby="idTitre" class="grid gap-3">
    <header class="flex items-start justify-between gap-3">
      <div>
        <p class="text-[13px] text-af-atone first-letter:uppercase">{{ dateDuJour }}</p>
        <h2 :id="idTitre" class="text-[20px]/[1.2] text-af-encre">{{ t('accueil.aujourdhui.titre') }}</h2>
      </div>
      <button
        v-if="userStore.isAuthenticated"
        type="button"
        class="inline-flex h-[30px] shrink-0 items-center gap-1.5 rounded-full border bg-af-surface ps-2.5 pe-3 text-[13px] font-semibold transition-colors duration-150 ease-out hover:border-af-chocolat hover:text-af-chocolat"
        :class="reglageOuvert ? 'border-af-chocolat text-af-chocolat' : 'border-af-bordure text-af-corps'"
        :aria-expanded="reglageOuvert"
        :aria-controls="idReglage"
        @click="ouvrirReglage"
      >
        <svg viewBox="0 0 24 24" class="size-4 fill-none stroke-current" stroke-width="1.8" stroke-linecap="round" aria-hidden="true"><path d="M4 7h9M17 7h3M4 17h3M11 17h9" /><circle cx="15" cy="7" r="2" /><circle cx="9" cy="17" r="2" /></svg>
        {{ reglageOuvert ? t('accueil.aujourdhui.fermer') : t('accueil.aujourdhui.regler') }}
      </button>
    </header>

    <!-- « Régler votre fil » (annexe § 6.2) : le pays où l'on vit, puis une
         tuile par encart. Toucher la tuile la montre ou la retire ; la punaise
         la garde chaque jour. -->
    <section v-if="reglageOuvert" :id="idReglage" :aria-labelledby="idTitreReglage" class="rounded-lg border border-af-bordure bg-af-surface p-4">
      <h3 :id="idTitreReglage" class="mb-3.5 text-[20px]/[1.2] text-af-encre">{{ t('accueil.aujourdhui.regler_titre') }}</h3>

      <label class="flex cursor-pointer items-center gap-2.5 rounded-lg border border-af-bordure bg-af-fond px-2.5 py-2">
        <span class="grid size-[34px] shrink-0 place-items-center rounded-full bg-af-surface text-af-chocolat"><AfricansIconeMenu nom="map-pin" class="size-5" /></span>
        <span class="grid min-w-0 flex-1">
          <small class="text-[12px] text-af-atone">{{ t('accueil.aujourdhui.vous_vivez_a') }}</small>
          <select :value="donnees?.pays_residence?.id ?? ''" class="mt-1 min-h-[34px] w-full cursor-pointer rounded-md border border-af-bordure bg-af-surface px-2 text-[14px] font-semibold text-af-encre focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-af-indigo" @change="changerPays(($event.target as HTMLSelectElement).value)">
            <option value="" disabled>{{ t('accueil.aujourdhui.choisir_pays') }}</option>
            <option v-for="p in pays" :key="p.id" :value="p.id">{{ p.nom }}</option>
          </select>
        </span>
      </label>
      <p class="mx-0.5 mt-2 text-[13px]/[1.4] text-af-atone">{{ t('accueil.aujourdhui.pays_aide') }}</p>

      <p class="mt-[18px] mb-1 border-t border-af-bordure pt-3.5 text-[12px] font-bold tracking-widest text-af-chocolat uppercase">{{ t('accueil.aujourdhui.cette_colonne') }}</p>
      <p class="mb-2.5 grid gap-0.5 text-[13px]/[1.35] text-af-atone">
        <span>{{ t('accueil.aujourdhui.legende_tuile') }}</span>
        <span class="inline-flex items-center gap-1"><svg viewBox="0 0 24 24" class="size-[15px] fill-none stroke-af-chocolat" stroke-width="2" aria-hidden="true"><path d="M9 4h6l-1 6 4 3v2H6v-2l4-3zM12 15v6" /></svg>{{ t('accueil.aujourdhui.legende_punaise') }}</span>
      </p>

      <ul class="grid grid-cols-2 gap-2">
        <li v-for="e in ENCARTS_AUJOURDHUI" :key="e" class="relative">
          <button
            type="button"
            role="switch"
            :aria-checked="modeDe(e) !== 'retire'"
            class="grid size-full cursor-pointer justify-items-start gap-0.5 rounded-lg border px-2.5 pt-2.5 pb-[9px] text-start transition-colors duration-150 ease-out"
            :class="modeDe(e) === 'chaque_jour' ? 'border-af-chocolat bg-af-surface ring-1 ring-af-chocolat ring-inset' : modeDe(e) === 'retire' ? 'border-af-bordure bg-af-fond' : 'border-af-bordure bg-af-surface'"
            @click="basculerEncart(e)"
          >
            <span class="mb-1.5 grid size-[38px] place-items-center rounded-full bg-af-fond text-af-chocolat" :class="modeDe(e) === 'retire' && 'opacity-45'">
              <FilAnimal v-if="e === 'defi'" :nom="animalDuDefi(defiDuJourAffiche())" :taille="26" />
              <AfricansIconeMenu v-else-if="e === 'amis'" nom="users" class="size-[22px]" />
              <FilIcone v-else :nom="TUILES[e].icone" class="size-[26px]" />
            </span>
            <b class="text-[14px]/[1.2] font-bold text-af-encre" :class="modeDe(e) === 'retire' && 'opacity-45'">{{ t(`accueil.aujourdhui.tuiles.${e}`) }}</b>
            <small class="text-[12px] text-af-atone" :class="modeDe(e) === 'retire' && 'opacity-45'">{{ TUILES[e].app.startsWith('menu.') ? t(TUILES[e].app) : TUILES[e].app }}</small>
            <em
              class="mt-1.5 inline-flex items-center gap-[5px] text-[12px] font-semibold not-italic"
              :class="modeDe(e) === 'chaque_jour' ? 'text-af-chocolat' : modeDe(e) === 'retire' ? 'text-af-atone' : 'text-af-corps'"
            >
              <span
                class="size-[7px] rounded-full"
                :class="modeDe(e) === 'chaque_jour' ? 'bg-af-chocolat' : modeDe(e) === 'retire' ? 'ring-[1.5px] ring-af-atone ring-inset' : 'bg-af-vert'"
                aria-hidden="true"
              />{{ t(`accueil.aujourdhui.modes.${modeDe(e)}`) }}
            </em>
          </button>
          <button
            type="button"
            class="absolute end-2 top-2 grid size-[30px] place-items-center rounded-full border transition-colors duration-150 ease-out"
            :class="modeDe(e) === 'chaque_jour' ? 'border-af-chocolat bg-af-chocolat text-af-surface' : 'border-af-bordure bg-af-surface text-af-atone hover:text-af-chocolat'"
            :aria-pressed="modeDe(e) === 'chaque_jour'"
            :aria-label="t('accueil.aujourdhui.garder_chaque_jour', { encart: t(`accueil.aujourdhui.tuiles.${e}`) })"
            :title="modeDe(e) === 'chaque_jour' ? t('accueil.aujourdhui.ne_plus_garder') : t('accueil.aujourdhui.garder_titre')"
            @click="punaise(e)"
          >
            <svg viewBox="0 0 24 24" class="size-4 fill-none stroke-current" stroke-width="2" aria-hidden="true"><path d="M9 4h6l-1 6 4 3v2H6v-2l4-3zM12 15v6" /></svg>
          </button>
        </li>
      </ul>

      <button v-if="aDesReglages" type="button" class="mx-auto mt-3 block text-[13px] font-semibold text-af-chocolat underline decoration-[1.5px] underline-offset-[3px]" @click="toutRemettre">{{ t('accueil.aujourdhui.tout_remettre') }}</button>
      <button type="button" class="mt-3.5 block w-full rounded-lg bg-af-chocolat px-3.5 py-2.5 text-center text-[15px]/[1.2] font-bold text-af-surface hover:bg-af-chocolat-fonce" @click="reglageOuvert = false">{{ t('accueil.aujourdhui.termine') }}</button>
    </section>

    <div v-if="chargement" class="h-40 animate-pulse rounded-lg bg-af-bordure" />

    <ul v-else class="grid gap-3">
      <li v-for="e in encarts" :key="e.id" class="relative">
        <!-- Le défi a son propre encart (étape 4). -->
        <FilEncartDefi
          v-if="e.id === 'defi'"
          ref="encartDefi"
          @relever="(d: DefiAfricanite) => $emit('relever', d)"
          @photo="(d: DuelAPI) => $emit('photo', d)"
          @duel="(d: DefiAfricanite) => $emit('duel', d)"
          @message="(m: string) => $emit('message', m)"
        />

        <!-- Les autres encarts (annexe § 6.1) : la pastille brune de
             l'application, son nom en Young Serif, ce qu'elle propose en
             capitales ; l'épingle et la croix au survol. -->
        <article v-else class="group relative rounded-lg bg-af-surface px-[18px] py-4">
          <p v-if="e.id === 'amis'" class="mb-1 pe-[60px] text-[12px] font-bold text-af-chocolat">{{ t('accueil.aujourdhui.tuiles.amis') }}</p>
          <NuxtLink v-else :to="APPS[e.id].to" class="group/app me-[60px] mb-3 inline-flex items-center gap-2.5 text-af-encre">
            <span class="grid size-[38px] shrink-0 place-items-center rounded-lg bg-af-chocolat text-af-surface"><FilIcone :nom="APPS[e.id].icone" class="size-[22px]" /></span>
            <span>
              <b class="block font-af-titre text-[18px]/[1.1] font-normal group-hover/app:text-af-chocolat group-hover/app:underline group-hover/app:underline-offset-[3px]">{{ t(APPS[e.id].nom) }}</b>
              <small class="block text-[12px] font-bold tracking-[.04em] text-af-atone uppercase">{{ sousTitre(e) }}</small>
            </span>
          </NuxtLink>

          <!-- Direct en cours (Africalive) -->
          <template v-if="e.id === 'direct'">
            <div class="mt-1.5 mb-2.5 flex items-center justify-between rounded-lg bg-af-encre p-3">
              <span class="inline-flex items-center gap-1.5 text-[12px] font-bold tracking-[.06em] text-af-surface uppercase">
                <i class="size-2 rounded-full bg-af-live" aria-hidden="true" />{{ t('accueil.aujourdhui.en_direct') }}
              </span>
            </div>
            <h3 class="pe-10 text-[20px]/[1.25] text-af-encre">{{ e.donnee.titre }}</h3>
            <NuxtLink :to="`/evenements/${e.donnee.id}/direct`" class="mt-3 flex min-h-11 w-full items-center justify-center rounded-lg border border-af-chocolat text-[15px] font-bold text-af-chocolat transition-colors duration-150 ease-out hover:bg-af-chocolat hover:text-af-surface">{{ t('accueil.aujourdhui.rejoindre') }}</NuxtLink>
          </template>

          <!-- Le mot du jour (AfroLang) -->
          <template v-else-if="e.id === 'mot'">
            <p class="text-[26px]/[1.2] font-bold text-af-encre">{{ e.donnee.mots?.[0]?.mot ?? e.donnee.signification }}</p>
            <p class="mt-1.5 mb-1 text-[15px] font-semibold text-af-encre">{{ e.donnee.signification }}</p>
            <p v-if="(e.donnee.mots ?? []).length > 1" class="mb-2.5 text-[14px] text-af-atone italic">
              {{ (e.donnee.mots ?? []).slice(1, 4).map((m: any) => `${m.mot} (${m.langue})`).join(' · ') }}
            </p>
            <p class="flex items-center justify-between gap-2.5">
              <NuxtLink :to="{ path: '/afrolang/lexique', query: { q: e.donnee.signification } }" :class="LIEN">{{ t('accueil.aujourdhui.lexique') }}</NuxtLink>
              <NuxtLink :to="{ path: '/afrolang/lexique', query: { proposer: '1' } }" :class="LIEN">{{ t('accueil.aujourdhui.et_chez_vous') }}</NuxtLink>
            </p>
          </template>

          <!-- Le proverbe du jour (Codimoi) : plaque sombre, « Garder », « Partager le vôtre ». -->
          <template v-else-if="e.id === 'proverbe'">
            <figure class="relative mb-3 rounded-lg bg-af-encre px-[18px] pt-[30px] pb-4 text-af-surface">
              <span class="absolute -top-0.5 start-3.5 font-af-titre text-[56px]/none text-af-orange" aria-hidden="true">“</span>
              <blockquote class="font-af-titre text-[20px]/[1.35]">{{ e.donnee.texte }}</blockquote>
              <figcaption class="mt-2.5 text-[12.5px] text-af-bordure">
                {{ t('accueil.aujourdhui.proverbe_africain') }}<template v-if="origineProverbe(e.donnee)"> · {{ origineProverbe(e.donnee) }}</template>
              </figcaption>
            </figure>
            <p class="flex items-center justify-between gap-2.5">
              <button
                type="button"
                class="inline-flex min-h-9 items-center gap-1.5 rounded border border-af-encre px-3 text-[14px] font-bold transition-colors duration-150 ease-out"
                :class="e.donnee.garde ? 'bg-af-encre text-af-surface' : 'bg-af-surface text-af-encre'"
                :aria-pressed="!!e.donnee.garde"
                @click="garderProverbe(e)"
              >
                <svg viewBox="0 0 24 24" class="size-4 stroke-current" :class="e.donnee.garde ? 'fill-current' : 'fill-none'" stroke-width="2" stroke-linejoin="round" aria-hidden="true"><path d="M7 4h10v16l-5-4-5 4z" /></svg>
                {{ e.donnee.garde ? t('accueil.aujourdhui.garde') : t('accueil.aujourdhui.garder') }}
              </button>
              <button type="button" :class="LIEN" @click="$emit('proverbe')">{{ t('accueil.aujourdhui.partager_le_votre') }}</button>
            </p>
          </template>

          <!-- Vrai ou faux (FactCheck) : le billet, son sceau, puis le tampon. -->
          <template v-else-if="e.id === 'vrai_ou_faux'">
            <div class="relative mt-3.5 mb-2.5 rounded-lg border border-af-bordure bg-af-fond/60 ps-10 pe-3.5 pt-4 pb-3.5">
              <span class="absolute top-1 start-2.5 font-af-titre text-[44px]/none text-af-chocolat" aria-hidden="true">“</span>
              <h3 class="text-[19px]/[1.35] font-bold text-af-encre">{{ e.donnee.texte }}</h3>
              <span
                v-if="!reponseVF[e.donnee.id]"
                class="absolute -top-3 -end-1.5 grid size-[50px] -rotate-10 place-items-center rounded-full border-2 border-dashed border-af-atone/60 bg-af-surface text-center text-[8px] font-bold tracking-[.06em] text-af-atone uppercase"
              >{{ t('accueil.aujourdhui.a_verifier') }}</span>
              <span
                v-else
                class="absolute -top-2.5 -end-1 grid h-9 min-w-[60px] -rotate-[8deg] place-items-center rounded border-[2.5px] border-current bg-af-surface px-3 pt-1 font-af-titre text-[16px]/none tracking-[.08em] uppercase"
                :class="e.donnee.verdict === 'vrai' ? 'text-af-vert' : 'text-af-tampon'"
              >{{ e.donnee.verdict === 'vrai' ? t('accueil.aujourdhui.vrai') : t('accueil.aujourdhui.faux') }}</span>
            </div>
            <div v-if="!reponseVF[e.donnee.id]" class="grid grid-cols-2 gap-2" role="group" :aria-label="t('accueil.aujourdhui.votre_reponse')">
              <button
                v-for="v in (['vrai', 'faux'] as const)"
                :key="v"
                type="button"
                class="flex min-h-[46px] items-center justify-center gap-2 rounded border-2 border-current bg-af-surface font-af-titre text-[16px]/none tracking-[.08em] uppercase transition-colors duration-150 ease-out"
                :class="v === 'vrai' ? 'text-af-vert hover:bg-af-vert/10' : 'text-af-tampon hover:bg-af-tampon/10'"
                @click="reponseVF[e.donnee.id] = v"
              >
                <span class="grid size-[26px] place-items-center rounded-full bg-current">
                  <svg viewBox="0 0 24 24" class="size-[15px] fill-none stroke-af-surface" stroke-width="2.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                    <path :d="v === 'vrai' ? 'M5 12.5l4.5 4.5L19 7.5' : 'M7 7l10 10M17 7L7 17'" />
                  </svg>
                </span>
                {{ v === 'vrai' ? t('accueil.aujourdhui.vrai') : t('accueil.aujourdhui.faux') }}
              </button>
            </div>
            <p
              v-else
              class="rounded-lg px-3 py-2.5 text-[14px]/[1.4]"
              :class="reponseVF[e.donnee.id] === e.donnee.verdict ? 'bg-af-vert/10 text-af-encre' : 'bg-af-sable text-af-encre'"
              aria-live="polite"
            >
              <b>{{ reponseVF[e.donnee.id] === e.donnee.verdict ? t('accueil.aujourdhui.bien_vu') : (e.donnee.verdict === 'vrai' ? t('accueil.aujourdhui.eh_non_vrai') : t('accueil.aujourdhui.eh_non_faux')) }}</b>
              {{ e.donnee.explication ?? '' }}
              <NuxtLink to="/universite/gouvernance/factcheck" :class="LIEN">{{ t('accueil.aujourdhui.pourquoi') }}</NuxtLink>
            </p>
          </template>

          <!-- Une idée à soutenir (IdeaForces) -->
          <template v-else-if="e.id === 'idee'">
            <h3 class="pe-10 text-[20px]/[1.25] text-af-encre">{{ e.donnee.titre }}</h3>
            <p v-if="e.donnee.pays" class="mt-0.5 text-[13px] text-af-atone">{{ e.donnee.pays }}</p>
            <p class="mt-1.5 mb-3 flex items-baseline gap-1 text-[13px] text-af-atone">
              <b class="text-[20px] text-af-encre tabular-nums">{{ e.donnee.soutiens ?? 0 }}</b>{{ t('accueil.aujourdhui.soutiens', e.donnee.soutiens ?? 0) }}
            </p>
            <NuxtLink :to="`/universite/gouvernance/ideaforces/idee/${e.donnee.id}`" class="flex min-h-11 w-full items-center justify-center rounded-lg border border-af-chocolat text-[15px] font-bold text-af-chocolat transition-colors duration-150 ease-out hover:bg-af-chocolat hover:text-af-surface">{{ t('accueil.aujourdhui.soutenir') }}</NuxtLink>
          </template>

          <!-- La recette du jour (Afripulse) : la photo à fond perdu. -->
          <template v-else-if="e.id === 'recette'">
            <NuxtLink :to="e.donnee.lien" class="block">
              <img v-if="!imagesAbsentes.has(e.donnee.id)" :src="resoudreMedia(e.donnee.image) ?? ''" :alt="e.donnee.titre" class="-mx-[18px] mt-1.5 mb-3 block h-32 w-[calc(100%+36px)] max-w-none object-cover" loading="lazy" @error="imagesAbsentes.add(e.donnee.id)">
              <h3 class="pe-10 text-[20px]/[1.25] text-af-encre">{{ e.donnee.titre }}</h3>
            </NuxtLink>
            <p class="mt-0.5 text-[13px] text-af-atone">{{ e.donnee.pays }}<template v-if="e.donnee.credit && !imagesAbsentes.has(e.donnee.id)"> · {{ e.donnee.credit }}</template></p>
          </template>

          <!-- Vos amis, maintenant : ce qu'ils ont fait depuis deux jours. -->
          <template v-else-if="e.id === 'amis'">
            <ul v-if="(e.donnee.activites ?? []).length" class="mt-1.5">
              <li v-for="a in e.donnee.activites" :key="a.id + a.fait" class="grid grid-cols-[auto_1fr_auto] items-center gap-2.5 border-af-bordure/60 py-[9px] [&+&]:border-t">
                <AfricansAvatar :nom="`${a.prenom} ${a.nom}`" :src="resoudreMedia(a.photo_url)" :taille="34" />
                <p class="text-[14px]/[1.35] text-af-corps">
                  <b class="text-af-encre">{{ a.prenom }}</b> {{ t(`accueil.aujourdhui.fait.${a.fait}`) }}
                  <small class="block text-[12px] text-af-atone">{{ ilYa(a.le) }}</small>
                </p>
                <button v-if="a.fait === 'defi'" type="button" :class="GESTE" @click="$emit('statuts', a.id)">{{ t('accueil.aujourdhui.geste.voir') }}</button>
                <NuxtLink v-else :to="a.fait === 'proverbe' ? '/codi-moi' : `/profil/${a.id}`" :class="GESTE">{{ t('accueil.aujourdhui.geste.lire') }}</NuxtLink>
              </li>
            </ul>
            <template v-else>
              <p class="mt-1 text-[15px]/[1.4] text-af-encre">
                {{ e.donnee.demandes > 0 ? t('accueil.aujourdhui.demandes', { n: e.donnee.demandes }, e.donnee.demandes) : t('accueil.aujourdhui.retrouver_texte') }}
              </p>
              <NuxtLink :to="e.donnee.demandes > 0 ? '/mon-compte/amis' : '/retrouve-amis'" class="mt-3 inline-flex min-h-10 items-center rounded border border-af-encre px-4 text-[14px] font-semibold text-af-encre hover:border-af-chocolat hover:text-af-chocolat">
                {{ e.donnee.demandes > 0 ? t('accueil.aujourdhui.repondre') : t('accueil.aujourdhui.retrouver') }}
              </NuxtLink>
            </template>
          </template>

          <!-- Épingler (chaque jour ici) ou masquer pour aujourd'hui. -->
          <span
            v-if="userStore.isAuthenticated"
            class="absolute end-2.5 top-2.5 flex gap-0.5 transition-opacity duration-150 ease-out [@media(hover:none)]:opacity-100"
            :class="e.epingle ? 'opacity-100' : 'opacity-0 group-focus-within:opacity-100 group-hover:opacity-100'"
          >
            <button
              type="button"
              class="grid size-7 place-items-center rounded-full hover:bg-af-fond hover:text-af-encre"
              :class="e.epingle ? 'text-af-chocolat' : 'text-af-atone'"
              :aria-pressed="!!e.epingle"
              :aria-label="e.epingle ? t('accueil.aujourdhui.desepingler') : t('accueil.aujourdhui.epingler')"
              :title="e.epingle ? t('accueil.aujourdhui.desepingler') : t('accueil.aujourdhui.epingler_titre')"
              @click="epingler(e)"
            >
              <svg viewBox="0 0 24 24" class="size-4 stroke-current" :class="e.epingle ? 'fill-current' : 'fill-none'" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M9 4h6l-1 6 4 3v2H6v-2l4-3zM12 15v6" /></svg>
            </button>
            <button
              type="button"
              class="grid size-7 place-items-center rounded-full text-af-atone hover:bg-af-fond hover:text-af-encre"
              :aria-label="t('accueil.aujourdhui.masquer')"
              :title="t('accueil.aujourdhui.masquer')"
              @click="masquer(e)"
            >
              <svg viewBox="0 0 24 24" class="size-4 fill-none stroke-current" stroke-width="2" stroke-linecap="round" aria-hidden="true"><path d="M6 6l12 12M18 6L6 18" /></svg>
            </button>
          </span>
        </article>
      </li>
    </ul>

    <p v-if="!chargement" class="text-[13px] text-af-atone">{{ t('accueil.aujourdhui.demain') }}</p>
  </section>
</template>

<script setup lang="ts">
import type { AujourdhuiAPI, EncartAPI, EncartId, ModeEncart } from '~/composables/useAujourdhui'
import { ENCARTS_AUJOURDHUI } from '~/composables/useAujourdhui'
import type { DuelAPI } from '~/composables/useAfricanite'
import type { DefiAfricanite } from '~/utils/defisAfricanite'
import { animalDuDefi, defiDuJourAffiche } from '~/utils/defisAfricanite'

const props = defineProps<{ envie?: string | null }>()
const emit = defineEmits<{
  relever: [d: DefiAfricanite]
  photo: [d: DuelAPI]
  duel: [d: DefiAfricanite]
  message: [m: string]
  proverbe: []
  statuts: [auteurId: string]
}>()

// L'application de chaque encart (maquette, colonne de droite) : son dessin,
// son nom, son adresse.
const APPS: Record<Exclude<EncartId, 'defi' | 'amis'>, { icone: string, nom: string, to: string }> = {
  direct: { icone: 'micro', nom: 'menu.apps.africalive.label', to: '/evenements/liste' },
  mot: { icone: 'langues', nom: 'menu.apps.afrolang.label', to: '/afrolang' },
  proverbe: { icone: 'bulles', nom: 'menu.apps.codimoi.label', to: '/codi-moi' },
  vrai_ou_faux: { icone: 'loupe', nom: 'menu.apps.factcheck.label', to: '/universite/gouvernance/factcheck' },
  idee: { icone: 'apprendre', nom: 'menu.apps.ideaforces.label', to: '/universite/gouvernance/ideaforces' },
  recette: { icone: 'decouvrir', nom: 'menu.apps.afripulse.label', to: '/afripulse' },
}
const LIEN = 'text-[14px] font-semibold text-af-chocolat underline decoration-[1.5px] underline-offset-[3px] hover:text-af-chocolat-fonce'
const GESTE = 'inline-flex min-h-8 items-center rounded-lg border border-af-bordure px-2.5 text-[13px] font-bold whitespace-nowrap text-af-chocolat transition-colors duration-150 ease-out hover:border-af-chocolat hover:bg-af-chocolat hover:text-af-surface'

/** Ce que l'encart propose, sous le nom de l'application. */
function sousTitre(e: EncartAPI): string {
  if (e.id === 'mot') {
    const langue = e.donnee.mots?.[0]?.langue
    return langue ? `${t('accueil.aujourdhui.tuiles.mot')} · ${langue}` : t('accueil.aujourdhui.tuiles.mot')
  }
  return t(`accueil.aujourdhui.tuiles.${e.id}`)
}

/** Réponse au vrai ou faux : gardée pour la visite, rien n'est envoyé. */
const reponseVF = reactive<Record<string, 'vrai' | 'faux'>>({})

const ilYa = (le: string) => formaterRelatif(le)

const { t } = useI18n()
const userStore = useUserStore()
const { formaterDate, formaterRelatif } = useFormatLocale()
const idTitre = useId()
const idReglage = useId()
const idTitreReglage = useId()

// Tuiles de « Régler » : l'icône et l'application de chaque encart (maquette).
const TUILES: Record<EncartId, { icone: string, app: string }> = {
  defi: { icone: '', app: 'Africanité' },
  direct: { icone: 'micro', app: 'menu.apps.africalive.label' },
  mot: { icone: 'ecouter', app: 'menu.apps.afrolang.label' },
  proverbe: { icone: 'bulles', app: 'menu.apps.codimoi.label' },
  vrai_ou_faux: { icone: 'loupe', app: 'menu.apps.factcheck.label' },
  idee: { icone: 'apprendre', app: 'menu.apps.ideaforces.label' },
  recette: { icone: 'nid', app: 'menu.apps.afripulse.label' },
  amis: { icone: '', app: 'menu.nav.reseauter' },
}
const { lire, regler, garder, changerPays: ecrirePays, listerPays, resoudreMedia } = useAujourdhui()

const donnees = ref<AujourdhuiAPI | null>(null)
const encarts = ref<EncartAPI[]>([])
const chargement = ref(true)
const reglageOuvert = ref(false)
const pays = ref<{ id: string, nom: string }[]>([])
const imagesAbsentes = reactive(new Set<string>())
const encartDefi = ref<{ recharger: () => void }[] | null>(null)

const dateDuJour = computed(() => formaterDate(donnees.value?.jour ? `${donnees.value.jour}T12:00:00Z` : new Date(), { weekday: 'long', day: 'numeric', month: 'long' }))
const erreur = (e: unknown) => emit('message', (e as { data?: { error?: string } })?.data?.error ?? t('accueil.aujourdhui.erreur'))

async function charger() {
  try {
    donnees.value = await lire(props.envie)
    encarts.value = donnees.value.encarts
  }
  catch { encarts.value = [] }
  finally { chargement.value = false }
}
onMounted(charger)
watch(() => props.envie, charger)
watch(() => userStore.isAuthenticated, charger)

const modeDe = (id: EncartId): ModeEncart => donnees.value?.reglages.find(r => r.id === id)?.mode ?? 'selon_jour'

async function changerMode(id: EncartId, mode: ModeEncart) {
  try {
    await regler(id, { mode })
    const r = donnees.value?.reglages.find(x => x.id === id)
    if (r) r.mode = mode
    await charger()
  }
  catch (e) { erreur(e) }
}

const aDesReglages = computed(() => (donnees.value?.reglages ?? []).some(r => r.mode !== 'selon_jour'))

/** La tuile montre ou retire l'encart. */
const basculerEncart = (id: EncartId) => changerMode(id, modeDe(id) === 'retire' ? 'selon_jour' : 'retire')

/** La punaise garde l'encart chaque jour, ou le rend au jour. */
async function punaise(id: EncartId) {
  const mode: ModeEncart = modeDe(id) === 'chaque_jour' ? 'selon_jour' : 'chaque_jour'
  await changerMode(id, mode)
  emit('message', mode === 'chaque_jour'
    ? t('accueil.aujourdhui.epingle_ok', { encart: t(`accueil.aujourdhui.tuiles.${id}`) })
    : t('accueil.aujourdhui.desepingle_ok'))
}

async function toutRemettre() {
  const aRemettre = (donnees.value?.reglages ?? []).filter(r => r.mode !== 'selon_jour')
  try {
    for (const r of aRemettre) await regler(r.id, { mode: 'selon_jour' })
    await charger()
  }
  catch (e) { erreur(e) }
}

async function epingler(e: EncartAPI) {
  const mode: ModeEncart = e.epingle ? 'selon_jour' : 'chaque_jour'
  try {
    await regler(e.id, { mode })
    e.epingle = !e.epingle
    const r = donnees.value?.reglages.find(x => x.id === e.id)
    if (r) r.mode = mode
    emit('message', e.epingle ? t('accueil.aujourdhui.epingle_ok', { encart: t(`accueil.aujourdhui.tuiles.${e.id}`) }) : t('accueil.aujourdhui.desepingle_ok'))
  }
  catch (err) { erreur(err) }
}

async function masquer(e: EncartAPI) {
  try {
    await regler(e.id, { masquer: true })
    encarts.value = encarts.value.filter(x => x.id !== e.id)
    emit('message', t('accueil.aujourdhui.masque_ok'))
  }
  catch (err) { erreur(err) }
}

async function garderProverbe(e: EncartAPI) {
  if (!userStore.isAuthenticated) return navigateTo(`/login?redirect=${encodeURIComponent(useRoute().fullPath)}`)
  try {
    const r = await garder('proverbe', e.donnee.id, !e.donnee.garde)
    e.donnee.garde = r.garde
  }
  catch (err) { erreur(err) }
}

const origineProverbe = (d: Record<string, any>) => [d.peuple, d.pays].filter(Boolean).join(', ')

async function ouvrirReglage() {
  reglageOuvert.value = !reglageOuvert.value
  if (reglageOuvert.value && !pays.value.length) {
    try { pays.value = (await listerPays()).sort((a, b) => a.nom.localeCompare(b.nom)) }
    catch { pays.value = [] }
  }
}

async function changerPays(id: string) {
  if (!id) return
  try {
    await ecrirePays(id)
    const p = pays.value.find(x => x.id === id)
    if (donnees.value && p) donnees.value.pays_residence = p
    emit('message', t('accueil.aujourdhui.pays_ok', { pays: p?.nom ?? '' }))
  }
  catch (e) { erreur(e) }
}

defineExpose({
  recharger: () => {
    encartDefi.value?.[0]?.recharger()
    charger()
  },
})
</script>
