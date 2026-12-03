#!/usr/bin/env bash
# Audit des clichés d'interface générée dans le frontend UAfricas.
# Usage : bash .claude/skills/africans-interface/audit-cliches.sh [chemin…]
# Sans argument : le périmètre « Carnet de route » (pages/activites, components/jeu, gabarit africans-jeu).
# Sortie : une ligne par écart, « fichier:ligne  règle  extrait ». Code de sortie 1 s'il en reste.

set -u
cd "$(git rev-parse --show-toplevel)/uafricas_frontend/app" || exit 2

if [ "$#" -gt 0 ]; then
  CIBLES=("$@")
else
  CIBLES=(pages/activites components/jeu layouts/africans-jeu.vue)
fi

# règle|motif (grep -E)
REGLES=(
  "dégradé|bg-gradient-|bg-linear-|bg-radial|bg-conic|text-transparent|bg-clip-text"
  "flou / verre|backdrop-blur|[\" ]blur-(sm|md|lg|xl|2xl|3xl)|drop-shadow"
  "arrondi XXL|rounded-(xl|2xl|3xl)|rounded-\[[0-9]{2,}px\]"
  "ombre large|shadow-(lg|xl|2xl)|shadow-\[(0_[1-9]|[1-9]|0_0_[1-9])"
  "graisse non chargée|font-(extrabold|black)"
  "mouvement décoratif|animate-(bounce|ping)|hover:scale-|scale-\[1\.[0-9]+\]|hover:-translate-y"
  "halo / anneau épais|ring-(4|8)|ring-offset-[2-9]"
  "couleur brute|(bg|text|border|from|to|via)-(gray|slate|zinc|neutral|stone|red|orange|amber|yellow|lime|green|emerald|teal|cyan|sky|blue|indigo|violet|purple|fuchsia|pink|rose)-[0-9]{2,3}"
  "émoji|🎁|🎉|🔥|✨|🏆|⭐|🚀|💡|👏|🎯|✅|❌"
  "formule creuse|Découvrez|Incroyable|révolutionnaire|en quelques clics"
)

TOTAL=0
for entree in "${REGLES[@]}"; do
  regle="${entree%%|*}"
  motif="${entree#*|}"
  while IFS= read -r ligne; do
    [ -z "$ligne" ] && continue
    fichier_ligne="${ligne%%:*}:$(echo "$ligne" | cut -d: -f2)"
    extrait="$(echo "$ligne" | cut -d: -f3- | grep -oE "$motif" | head -1)"
    printf '%-60s %-22s %s\n' "$fichier_ligne" "$regle" "$extrait"
    TOTAL=$((TOTAL + 1))
  done < <(grep -rnE "$motif" "${CIBLES[@]}" --include='*.vue' --include='*.ts' --include='*.css' 2>/dev/null | grep -v '^\s*//' )
done

# animate-pulse : permis pour un squelette de chargement seulement, à relire à la main.
PULSE=$(grep -rnE "animate-pulse" "${CIBLES[@]}" --include='*.vue' 2>/dev/null | wc -l | tr -d ' ')

echo
echo "Écarts : $TOTAL  ·  animate-pulse à relire (squelettes seulement) : $PULSE"
[ "$TOTAL" -eq 0 ]
