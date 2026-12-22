#!/bin/sh
# Copie les photos de la démonstration du fil (030_demo_fil.sql) dans le
# conteneur du backend : sous uploads/demo-fil/ (statuts, manuscrit,
# crépissage, kente) et, pour les deux publications, sous COFFRE_DIR/fil/.
# Usage : seeds/030_demo_fil.sh <conteneur du backend>   (ex. uafricas_backend)
set -e
C="${1:?conteneur du backend}"
D="$(dirname "$0")/demo-fil"
docker exec "$C" mkdir -p /app/uploads/demo-fil /app/coffre/fil
for f in "$D"/*.jpg; do docker cp "$f" "$C:/app/uploads/demo-fil/"; done
docker cp "$D/metier.jpg" "$C:/app/coffre/fil/de000000-0000-4000-8000-00000000f001.jpg"
docker cp "$D/marche.jpg" "$C:/app/coffre/fil/de000000-0000-4000-8000-00000000f002.jpg"
echo "Photos copiées. Appliquer ensuite 030_demo_fil.sql."
