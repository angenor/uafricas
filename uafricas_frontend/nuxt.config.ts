// https://nuxt.com/docs/api/configuration/nuxt-config
import tailwindcss from '@tailwindcss/vite'

export default defineNuxtConfig({
  compatibilityDate: '2025-07-15',
  devtools: { enabled: true },
  modules: ['@pinia/nuxt'],
  css: [
    '~/assets/css/main.css',
    'aos/dist/aos.css',
    '@fortawesome/fontawesome-svg-core/styles.css',
  ],
  // Les icônes sont enregistrées par `plugins/fontawesome.ts` dans l'instance
  // de `@fortawesome/fontawesome-svg-core` du bundle. Laissé externe côté
  // serveur, `vue-fontawesome` chargeait SA propre instance (vide) : aucune
  // icône dans le rendu SSR (« Could not find one or more icon(s) ») et
  // mismatch d'hydratation sur toutes les pages. Les transpiler les unifie.
  build: {
    transpile: ['@fortawesome/vue-fontawesome', '@fortawesome/fontawesome-svg-core'],
  },

  vite: {
    plugins: [
      tailwindcss(),
    ],
    // Drapeaux de compilation de vue-i18n (feature 015-i18n). Les déclarer
    // évite l'avertissement « You are running the esm-bundler build… » et
    // élague le code mort. Le COMPILATEUR DE MESSAGES reste embarqué
    // (`__INTLIFY_DROP_MESSAGE_COMPILER__: false`) : une partie des messages
    // arrive de l'API à l'exécution (`GET /api/i18n/messages/{code}`), ils ne
    // peuvent donc pas être précompilés au build. Pour la même raison, ne
    // JAMAIS aliaser `vue-i18n` vers son build `runtime`.
    define: {
      __VUE_I18N_FULL_INSTALL__: true,
      __VUE_I18N_LEGACY_API__: false,
      __INTLIFY_PROD_DEVTOOLS__: false,
      __INTLIFY_DROP_MESSAGE_COMPILER__: false,
    },
  },

  // `useI18n()` auto-importé partout, comme les composables du projet.
  imports: {
    presets: [{ from: 'vue-i18n', imports: ['useI18n'] }],
  },

  // Configuration d'execution pour l'URL de l'API backend
  runtimeConfig: {
    // URL utilisee cote serveur (SSR) — en production Docker, pointe vers le service backend interne
    ssrApiBaseUrl: process.env.NUXT_SSR_API_BASE_URL || '',
    public: {
      apiBaseUrl: process.env.NUXT_PUBLIC_API_BASE_URL || 'http://localhost:8080',
      // Adresse publique du site : URL canoniques, sitemap, données structurées.
      siteUrl: process.env.NUXT_PUBLIC_SITE_URL || 'https://www.africans-world.org',
      // Fiches de l'application mobile. Vides : le menu annonce « Bientôt ».
      appStoreUrl: process.env.NUXT_PUBLIC_APP_STORE_URL || '',
      playStoreUrl: process.env.NUXT_PUBLIC_PLAY_STORE_URL || '',
      // Visioconférence P2P (feature 001-rendez-vous-visio) — surchargeable via NUXT_PUBLIC_*.
      // Hôte de signalisation PeerJS : vide = cloud public 0.peerjs.com.
      peerjsHost: process.env.NUXT_PUBLIC_PEERJS_HOST || '',
      peerjsPort: Number(process.env.NUXT_PUBLIC_PEERJS_PORT) || 443,
      peerjsPath: process.env.NUXT_PUBLIC_PEERJS_PATH || '/',
      peerjsSecure: process.env.NUXT_PUBLIC_PEERJS_SECURE !== 'false',
      // Liste ICE (JSON) ; défaut STUN Google. Brancher un TURN ultérieurement si besoin.
      iceServers: process.env.NUXT_PUBLIC_ICE_SERVERS
        ? JSON.parse(process.env.NUXT_PUBLIC_ICE_SERVERS)
        : [{ urls: 'stun:stun.l.google.com:19302' }],
    },
  },

  // Sans cartes de code du serveur : rien ne les lit en production, et l'étape Nitro
  // dépassait avec elles les 6 Go de tas du Dockerfile (décembre 2026).
  sourcemap: { server: false, client: false },

  nitro: {
    prerender: {
      failOnError: false,
      crawlLinks: false,
    },
  },

  // Redirection permanente 301 (feature 001-centres-reorganisation, Décision 1 research.md).
  // Les redirections paramétrées `/site/:id` et `/site/:siteId/programmation/:programmationId`
  // sont traitées par `server/middleware/redirect-legacy-site.ts` car Nitro ne substitue
  // pas les segments `:param` dans le champ `redirect.to` des routeRules.
  routeRules: {
    '/africain-afro-americain': {
      redirect: { to: '/centres', statusCode: 301 },
    },
    // Badhabits retiré : anciens liens (partages compris, `?pub=` conservé) vers Goodways.
    '/universite/gouvernance/bad-good-habits': {
      redirect: { to: '/universite/gouvernance/goodways', statusCode: 301 },
    },
    // Goodhabits s'appelle Goodways depuis le nouveau menu.
    '/universite/gouvernance/goodhabits': {
      redirect: { to: '/universite/gouvernance/goodways', statusCode: 301 },
    },
    // Espaces privés ou techniques : jamais indexés, même si un lien externe y mène
    // (robots.txt empêche l'exploration, pas l'indexation d'une URL connue).
    '/admin/**': { headers: { 'X-Robots-Tag': 'noindex, nofollow' } },
    '/mon-compte/**': { headers: { 'X-Robots-Tag': 'noindex, nofollow' } },
    '/login': { headers: { 'X-Robots-Tag': 'noindex' } },
    '/register': { headers: { 'X-Robots-Tag': 'noindex' } },
    '/verification-email': { headers: { 'X-Robots-Tag': 'noindex' } },
    '/verification-email-envoyee': { headers: { 'X-Robots-Tag': 'noindex' } },
    '/notifications': { headers: { 'X-Robots-Tag': 'noindex' } },
    '/refonte': { headers: { 'X-Robots-Tag': 'noindex, nofollow' } },
  },

  app: {
    head: {
      htmlAttrs: { lang: 'fr' },
      title: 'AfricanS : United Africa for Sustainable Development',
      meta: [
        { charset: 'utf-8' },
        { name: 'viewport', content: 'width=device-width, initial-scale=1' },
        { name: 'description', content: 'AfricanS, la plateforme panafricaine du développement durable : médias, culture, savoirs, opportunités et jeux autour des 55 pays d’Afrique.' },
        { name: 'theme-color', content: '#A54A1C' },
        { name: 'application-name', content: 'AfricanS' },
        { name: 'apple-mobile-web-app-title', content: 'AfricanS' },
        // Valeurs par défaut du partage : une page qui pose les siennes les remplace (même clé).
        { property: 'og:site_name', content: 'AfricanS' },
        { property: 'og:type', content: 'website' },
        { property: 'og:locale', content: 'fr_FR' },
        { property: 'og:image', content: 'https://www.africans-world.org/images/og-africans.png' },
        { property: 'og:image:width', content: '1200' },
        { property: 'og:image:height', content: '630' },
        { property: 'og:image:alt', content: 'Logo AfricanS : Africans and Afrodescendants' },
        { name: 'twitter:card', content: 'summary_large_image' },
      ],
      link: [
        // Favicon AfricanS (emblème du logo), générée depuis public/logos/logo-africans.svg.
        { rel: 'icon', href: '/favicon.ico' },
        { rel: 'icon', type: 'image/png', href: '/icons/app/favicon-96x96.png', sizes: '96x96' },
        { rel: 'apple-touch-icon', href: '/icons/app/apple-touch-icon.png', sizes: '180x180' },
        { rel: 'manifest', href: '/site.webmanifest' },
        { rel: 'preconnect', href: 'https://fonts.googleapis.com' },
        { rel: 'preconnect', href: 'https://fonts.gstatic.com', crossorigin: '' },
        { rel: 'stylesheet', href: 'https://fonts.googleapis.com/css2?family=Open+Sans:wght@400;500;600;700&family=Oswald:wght@400;500;600;700&family=Inter:wght@400;500;600;700&family=Noto+Sans+Arabic:wght@400;500;600;700&family=Noto+Sans+Ethiopic:wght@400;500;600;700&family=Young+Serif&family=Source+Sans+3:wght@400;600;700&display=swap' },
      ],
    },
  },
})
