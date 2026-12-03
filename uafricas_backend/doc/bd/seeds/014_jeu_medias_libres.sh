#!/bin/sh
# ============================================================================
#  Copie des médias libres du jeu dans les uploads du backend (seed 014)
# ============================================================================
#
#  À lancer AVANT 014_jeu_medias_libres.sql, depuis la racine du dépôt, sur
#  l'hôte qui fait tourner le conteneur du backend :
#
#    uafricas_backend/doc/bd/seeds/014_jeu_medias_libres.sh uafricas_rust      # local
#    uafricas_backend/doc/bd/seeds/014_jeu_medias_libres.sh uafricas_backend   # production (/opt/uafricas)
#
#  Pour chaque ligne de 014_jeu_medias_libres.tsv (fichier source → nom opaque),
#  le fichier de uafricas_frontend/public/medias-jeu est RÉENCODÉ par ffmpeg
#  (présent dans l'image du backend) vers <uploads>/jeu/medias-libres/<nom> :
#
#    - toutes les métadonnées sont retirées (-map_metadata -1) : un titre EXIF
#      ou ID3 (« Lalibela », « kora ») donnerait la réponse ;
#    - les sons deviennent des MP3 de 60 s au plus : Ogg et WAV ne se lisent
#      pas sur tous les navigateurs (Safari), le MP3 partout.
#
#  Idempotent : un fichier déjà présent n'est pas recopié.
# ============================================================================
set -eu

CONTENEUR=${1:?Usage : $0 <conteneur du backend>}
ICI=$(dirname "$0")
SOURCE=uafricas_frontend/public/medias-jeu
[ -f "$SOURCE/catalogue.json" ] || { echo "Lancer depuis la racine du dépôt ($SOURCE introuvable)." >&2; exit 1; }

docker exec "$CONTENEUR" rm -rf /tmp/medias-jeu-import
docker exec "$CONTENEUR" mkdir -p /tmp/medias-jeu-import
docker cp "$SOURCE/." "$CONTENEUR:/tmp/medias-jeu-import/"
docker cp "$ICI/014_jeu_medias_libres.tsv" "$CONTENEUR:/tmp/medias-jeu-import/liste.tsv"

docker exec -i "$CONTENEUR" sh -s <<'DANS_LE_CONTENEUR'
set -eu
RACINE_UPLOADS=${UPLOAD_DIR:-/app/uploads}
case "$RACINE_UPLOADS" in /*) ;; *) RACINE_UPLOADS="/app/${RACINE_UPLOADS#./}" ;; esac
DEST="$RACINE_UPLOADS/jeu/medias-libres"
mkdir -p "$DEST"
cd /tmp/medias-jeu-import
copies=0
deja=0
TAB=$(printf '\t')
while IFS="$TAB" read -r src nom; do
  [ -n "$src" ] || continue
  if [ -s "$DEST/$nom" ]; then deja=$((deja + 1)); continue; fi
  partiel="$DEST/.partiel-$nom"
  case "$nom" in
    *.mp3) ffmpeg -v error -nostdin -y -i "$src" -map_metadata -1 -vn -t 60 -c:a libmp3lame -b:a 128k "$partiel" ;;
    *)     ffmpeg -v error -nostdin -y -i "$src" -map_metadata -1 -q:v 3 "$partiel" ;;
  esac
  mv "$partiel" "$DEST/$nom"
  copies=$((copies + 1))
done < liste.tsv
cd /
rm -rf /tmp/medias-jeu-import
echo "$copies fichier(s) copié(s), $deja déjà présent(s), dans $DEST"
DANS_LE_CONTENEUR
