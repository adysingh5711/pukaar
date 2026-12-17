#!/usr/bin/env bash
# Tell Bing and other IndexNow engines about every URL in the live sitemap. Run after each website deploy.
# The key file website/public/de65196065f6c53e0629c210b5e4ebda.txt must stay live at the site root.
set -euo pipefail
HOST=pukaar-logos.vercel.app
KEY=de65196065f6c53e0629c210b5e4ebda
URLS=$(curl -fsS "https://$HOST/sitemap.xml" | grep -o '<loc>[^<]*' | sed 's/<loc>//' | python3 -c 'import sys,json;print(json.dumps([l.strip() for l in sys.stdin if l.strip()]))')
curl -sS -o /dev/null -w "IndexNow: HTTP %{http_code}\n" -X POST https://api.indexnow.org/indexnow \
  -H 'Content-Type: application/json; charset=utf-8' \
  -d "{\"host\":\"$HOST\",\"key\":\"$KEY\",\"keyLocation\":\"https://$HOST/$KEY.txt\",\"urlList\":$URLS}"
