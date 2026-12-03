#!/bin/sh
# ============================================================================
#  Copie des photos des fiches pays dans les uploads du backend (seed 016)
# ============================================================================
#
#  À lancer AVANT 016_afripulse_contenu.sql, depuis la racine du dépôt, sur
#  l'hôte qui fait tourner le conteneur du backend :
#
#    uafricas_backend/doc/bd/seeds/016_afripulse_contenu.sh uafricas_rust      # local
#    uafricas_backend/doc/bd/seeds/016_afripulse_contenu.sh uafricas_backend   # production (/opt/uafricas)
#
#  Pour chaque ligne de 016_afripulse_contenu.tsv (chemin sous public/ → nom
#  opaque), la photo est RÉENCODÉE par ffmpeg (présent dans l'image du backend)
#  vers <uploads>/opportunite-afrique/photos/<nom> :
#    - toutes les métadonnées sont retirées (-map_metadata -1) : un titre EXIF
#      ou des coordonnées GPS donneraient la réponse des épreuves photo ;
#    - largeur ramenée à 1600 px au plus.
#
#  Idempotent : un fichier déjà présent n'est pas recopié.
# ============================================================================
set -eu

CONTENEUR=${1:?Usage : $0 <conteneur du backend>}
ICI=$(dirname "$0")
SOURCE=uafricas_frontend/public
[ -d "$SOURCE/medias-afripulse" ] || { echo "Lancer depuis la racine du dépôt ($SOURCE/medias-afripulse introuvable)." >&2; exit 1; }

docker exec "$CONTENEUR" rm -rf /tmp/afripulse-import
docker exec "$CONTENEUR" mkdir -p /tmp/afripulse-import/medias-jeu
docker cp "$SOURCE/medias-afripulse" "$CONTENEUR:/tmp/afripulse-import/"
docker cp "$SOURCE/medias-jeu/sites" "$CONTENEUR:/tmp/afripulse-import/medias-jeu/"
docker cp "$SOURCE/medias-jeu/culture" "$CONTENEUR:/tmp/afripulse-import/medias-jeu/"
docker cp "$ICI/016_afripulse_contenu.tsv" "$CONTENEUR:/tmp/afripulse-import/liste.tsv"

docker exec -i "$CONTENEUR" sh -s <<'DANS_LE_CONTENEUR'
set -eu
RACINE_UPLOADS=${UPLOAD_DIR:-/app/uploads}
case "$RACINE_UPLOADS" in /*) ;; *) RACINE_UPLOADS="/app/${RACINE_UPLOADS#./}" ;; esac
DEST="$RACINE_UPLOADS/opportunite-afrique/photos"
mkdir -p "$DEST"
cd /tmp/afripulse-import
copies=0
deja=0
TAB=$(printf '\t')
while IFS="$TAB" read -r src nom; do
  [ -n "$src" ] || continue
  if [ -s "$DEST/$nom" ]; then deja=$((deja + 1)); continue; fi
  partiel="$DEST/.partiel-$nom"
  ffmpeg -v error -nostdin -y -i "$src" -map_metadata -1 \
         -vf "scale='min(1600,iw)':-2" -q:v 3 -f image2 "$partiel"
  mv "$partiel" "$DEST/$nom"
  copies=$((copies + 1))
done < liste.tsv
cd /
rm -rf /tmp/afripulse-import
echo "$copies photo(s) copiée(s), $deja déjà présente(s), dans $DEST"
DANS_LE_CONTENEUR
