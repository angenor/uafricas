#!/bin/sh
# ============================================================================
#  Copie des photos de « Quatre regards, un mot » dans les uploads (seed 018)
# ============================================================================
#
#  À lancer AVANT 018_jeu_quatre_regards.sql, depuis la racine du dépôt, sur
#  l'hôte qui fait tourner le conteneur du backend :
#
#    uafricas_backend/doc/bd/seeds/018_jeu_quatre_regards.sh uafricas_rust      # local
#    uafricas_backend/doc/bd/seeds/018_jeu_quatre_regards.sh uafricas_backend   # production (/opt/uafricas)
#
#  Pour chaque ligne de 018_jeu_quatre_regards.tsv (fichier sous
#  uafricas_frontend/public → nom opaque), la photo est RÉENCODÉE par ffmpeg
#  vers <uploads>/jeu/images/<nom>, sans aucune métadonnée (-map_metadata -1) :
#  un titre EXIF (« Djenné », « Kilimanjaro ») mettrait sur la voie du mot.
#
#  Idempotent : un fichier déjà présent n'est pas recopié.
# ============================================================================
set -eu

CONTENEUR=${1:?Usage : $0 <conteneur du backend>}
ICI=$(dirname "$0")
SOURCE=uafricas_frontend/public
[ -f "$SOURCE/medias-jeu/catalogue.json" ] || { echo "Lancer depuis la racine du dépôt ($SOURCE introuvable)." >&2; exit 1; }

docker exec "$CONTENEUR" rm -rf /tmp/quatre-regards-import
docker exec "$CONTENEUR" mkdir -p /tmp/quatre-regards-import/medias-jeu /tmp/quatre-regards-import/medias-afripulse
docker cp "$SOURCE/medias-jeu/." "$CONTENEUR:/tmp/quatre-regards-import/medias-jeu/"
docker cp "$SOURCE/medias-afripulse/." "$CONTENEUR:/tmp/quatre-regards-import/medias-afripulse/"
docker cp "$ICI/018_jeu_quatre_regards.tsv" "$CONTENEUR:/tmp/quatre-regards-import/liste.tsv"

docker exec -i "$CONTENEUR" sh -s <<'DANS_LE_CONTENEUR'
set -eu
RACINE_UPLOADS=${UPLOAD_DIR:-/app/uploads}
case "$RACINE_UPLOADS" in /*) ;; *) RACINE_UPLOADS="/app/${RACINE_UPLOADS#./}" ;; esac
DEST="$RACINE_UPLOADS/jeu/images"
mkdir -p "$DEST"
cd /tmp/quatre-regards-import
copies=0
deja=0
TAB=$(printf '\t')
while IFS="$TAB" read -r src nom; do
  [ -n "$src" ] || continue
  if [ -s "$DEST/$nom" ]; then deja=$((deja + 1)); continue; fi
  partiel="$DEST/.partiel-$nom"
  # Bord le plus long ramené à 1 280 px : quatre photos par écran, en 3G.
  ffmpeg -v error -nostdin -y -i "$src" -map_metadata -1 \
         -vf "scale='if(gt(iw,ih),min(1280,iw),-2)':'if(gt(iw,ih),-2,min(1280,ih))'" \
         -q:v 4 -f image2 "$partiel"
  mv "$partiel" "$DEST/$nom"
  copies=$((copies + 1))
done < liste.tsv
cd /
rm -rf /tmp/quatre-regards-import
echo "$copies photo(s) copiée(s), $deja déjà présente(s), dans $DEST"
DANS_LE_CONTENEUR
