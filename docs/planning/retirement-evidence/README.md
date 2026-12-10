# Main website retirement

Owner scope: retire atriveo.com and its www alias only. Removed the two atriveo-site Worker routes and the two noobly Pages custom-domain associations. All four operations returned success. Before/after reads confirmed that other Worker routes and Pages domain memberships were unchanged. No subdomain product, domain registration, deployed asset, Worker, Durable Object or repository was deleted.

The retired main domain currently returns HTTP 522; no replacement site has been built. Raw account/resource snapshots are retained locally and excluded from public Git history.

Rollback: re-associate the main domains with the preserved noobly Pages project, validate domain activation/DNS, and recreate exact atriveo.com/* and www.atriveo.com/* routes targeting the preserved atriveo-site Worker. New route IDs may differ. DNS permission may be needed for revalidation. The existing deployments and Durable Object binding were preserved.
