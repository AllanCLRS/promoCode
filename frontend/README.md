# promoCode — interface

SPA Quasar (Vue 3, TypeScript) qui vérifie un code promo via `POST /api/v1/check-voucher`.

## Lancer

Depuis la racine du dépôt :

```sh
docker compose up -d frontend   # http://localhost:9000, avec rechargement à chaud
```

Au premier démarrage, le conteneur installe les dépendances du lockfile (`npm ci`). Après un `git pull` qui modifie `package-lock.json`, réinstallez-les puis relancez le serveur :

```sh
docker compose exec frontend npm ci && docker compose restart frontend
```

## Commandes

À lancer avec `docker compose exec frontend <commande>` :

| Commande             | Rôle                                                  |
| -------------------- | ----------------------------------------------------- |
| `npm run lint`       | formate (Prettier) et corrige (ESLint)                |
| `npm run lint:check` | vérifie le format et le lint, sans rien modifier (CI) |
| `npm run typecheck`  | vérifie les types, templates compris (`vue-tsc`)      |
| `npm test`           | lance les tests une fois (Vitest)                     |
| `npm run test:watch` | relance les tests à chaque modification               |
| `npm run build`      | build de production dans `dist/spa`                   |

## Organisation

| Fichier                                 | Rôle                                                                                        |
| --------------------------------------- | ------------------------------------------------------------------------------------------- |
| `src/api/vouchers.ts`                   | client de l'API : chaque réponse devient un résultat typé, sans exception (sauf annulation) |
| `src/composables/useVoucherCheck.ts`    | état de l'écran ; une nouvelle vérification annule la précédente                            |
| `src/components/VoucherCheckForm.vue`   | champ, bouton et exemples ; même validation que l'API                                       |
| `src/components/VoucherCheckResult.vue` | verdict et conditions, une par ligne                                                        |
| `src/pages/CheckVoucherPage.vue`        | assemble le tout, avec un bandeau par cas d'erreur                                          |

Les composants n'ont ni état ni appel réseau : des props en entrée, un événement en sortie. Les tests sont à côté du code (`*.test.ts`), et voient la même config Vite que l'app.

## Configuration

`API_URL` (défaut `http://localhost:8000`) : l'adresse de l'API **vue par le navigateur**, lue au lancement de `quasar dev` et figée par `quasar build`.

```sh
API_URL=https://api.example.com npm run build
```

L'API doit autoriser l'origine du front en CORS (`FRONTEND_URL` côté backend).

## Bon à savoir

L'overlay du serveur de dev affiche « ESLint failed » après la création d'un `.vue`, ou si l'on retire son `<script lang="ts">` ? Redémarrez le serveur :

```sh
docker compose restart frontend
```

`@vue/eslint-config-typescript` liste les `.vue` écrits en TypeScript au chargement de la config, et le serveur de dev garde cette liste en mémoire. `npm run lint:check` et la CI rechargent la config à chaque fois, et ne sont pas concernés.
