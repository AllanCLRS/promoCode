# promoCode

Moteur de validation de codes promo : une API unique, `POST /api/v1/check-voucher`, qui indique si un code est utilisable **maintenant**, condition par condition, et une interface web pour le tester.

![Écran de vérification : FECHOPAIR refusé, la météo ne convient pas mais le jour est pair](docs/screenshot.png)

## Coupons de démonstration

| Code        | Valable si…                                                     |
|-------------|-----------------------------------------------------------------|
| `FÉCHO`     | le soleil brille à Lyon **et** il y fait plus de 25 °C (météo en temps réel) |
| `PAIPAIR`   | nous sommes un jour pair du mois (2, 4, 6…), heure de Paris      |
| `FECHOPAIR` | les deux conditions sont réunies                                 |

La saisie ignore la casse, les accents et les espaces autour : `fécho`, `FECHO` et ` Fécho ` désignent le même coupon.

## Démarrage

Prérequis : Docker avec Compose v2. Rien d'autre : PHP, Composer, Node et PostgreSQL tournent dans les conteneurs.

```sh
git clone https://github.com/AllanCLRS/promoCode.git && cd promoCode
docker compose run --rm backend php artisan migrate --seed   # 1er lancement : dépendances, .env, schéma et coupons de démo
docker compose up -d                                         # API sur :8000, interface sur :9000
```

Puis ouvrez **http://localhost:9000**. Au premier démarrage, le conteneur du front installe ses dépendances : comptez une dizaine de secondes.

L'API se teste aussi directement :

```sh
curl -X POST http://localhost:8000/api/v1/check-voucher \
  -H 'Content-Type: application/json' \
  -d '{"code": "PAIPAIR"}'
```

> Port 5432 déjà occupé sur la machine ? Préfixez les commandes `docker compose` par `FORWARD_DB_PORT=5433`. Ce port ne sert qu'aux clients SQL externes : l'API joint la base par le réseau Docker.

## API

### `POST /api/v1/check-voucher`

Requête : `{"code": "FECHOPAIR"}`, un texte de 64 caractères au plus.

Réponse **200** : la vérification a eu lieu. Le verdict est dans `valid`, avec le détail de chaque condition, dans l'ordre :

```json
{
  "data": {
    "code": "FECHOPAIR",
    "valid": false,
    "message": "Ce code promo n'est pas valable pour le moment.",
    "rules": [
      {
        "key": "weather",
        "label": "Météo",
        "passed": false,
        "message": "À Lyon, il fait 4,5 °C sans soleil : ce coupon demande du soleil et plus de 25 °C."
      },
      {
        "key": "even_day",
        "label": "Jour pair",
        "passed": true,
        "message": "Nous sommes le 8 décembre, un jour pair."
      }
    ],
    "checked_at": "2026-12-08T09:26:38+00:00"
  }
}
```

| Statut | Quand                                                     | Corps                                                                   |
|--------|-----------------------------------------------------------|-------------------------------------------------------------------------|
| 200    | le coupon existe, qu'il soit valable ou non               | ci-dessus                                                               |
| 404    | code inconnu, ou coupon désactivé                         | `{"message": "Ce code promo est inconnu."}`                             |
| 422    | code absent, vide, trop long ou qui n'est pas un texte    | `{"message": "…", "errors": {"code": ["Saisissez un code promo."]}}`    |
| 429    | plus de 30 vérifications par minute depuis la même adresse | en-tête `Retry-After`                                                   |

- Un coupon refusé reste une réponse 200 : c'est la vérification qui a réussi, et son résultat est négatif.
- Un coupon désactivé répond comme un code inconnu, pour ne pas révéler qu'il existe.
- Toutes les conditions sont évaluées, même après un échec : le client voit d'un coup tout ce qui manque.
- Si la météo est indisponible, la condition échoue avec un message explicite : pas de remise qu'on ne peut pas justifier.
- `message` et `rules[].message` sont rédigés pour être affichés tels quels.

## Architecture en bref

- Un **coupon** (`vouchers`) porte un code ; une **règle** (`rules`) est une classe PHP et ses valeurs par défaut techniques.
- La table pivot `voucher_rule` attache une règle à un coupon, avec la **configuration métier** de ce coupon (Lyon, 25 °C…). Elle remplace les valeurs par défaut clé par clé, sans fusion profonde.
- Chaque règle étend `AbstractRule` : elle déclare la configuration qu'elle accepte, et comment elle s'évalue. La configuration est toujours validée avant l'évaluation, et une clé inconnue est refusée.
- **Ajouter une règle** = une classe + une migration qui l'inscrit au catalogue. Aucune modification du moteur, de l'API ni du schéma.
- Le **front** est une SPA qui consomme l'API publique, comme n'importe quel autre client. Son client HTTP transforme chaque réponse (200, 404, 422, 429, panne) en résultat typé, que l'écran traite cas par cas. Détails dans [`frontend/README.md`](frontend/README.md).

## Tests et qualité

Backend :

```sh
docker compose exec backend php artisan test                                # Pest, sur une base dédiée (promocode_test)
docker compose exec backend vendor/bin/pint --test                          # style
docker compose exec backend vendor/bin/phpstan analyse --memory-limit=1G    # Larastan, niveau max
```

Les tests figent l'heure et n'appellent jamais Open-Meteo : toute requête HTTP non simulée fait échouer le test.

Frontend :

```sh
docker compose exec frontend npm run lint:check   # Prettier + ESLint (règles typées)
docker compose exec frontend npm run typecheck    # vue-tsc
docker compose exec frontend npm test             # Vitest
```

La CI (GitHub Actions) rejoue ces étapes sur chaque pull request, avec PostgreSQL 18 pour le backend et un build de production pour le front. Chaque workflow ne tourne que si son dossier change.

## Configuration

Dans `backend/.env` :

| Variable               | Défaut                                   | Rôle                                         |
|------------------------|------------------------------------------|----------------------------------------------|
| `FRONTEND_URL`         | `http://localhost:9000`                  | seule origine autorisée par CORS             |
| `OPEN_METEO_URL`       | `https://api.open-meteo.com/v1/forecast` | API météo, gratuite et sans clé              |
| `OPEN_METEO_TIMEOUT`   | `3`                                      | délai maximal d'un appel météo, en secondes  |
| `OPEN_METEO_CACHE_TTL` | `600`                                    | durée de cache de la météo d'un lieu, en secondes |

Pour le front : `API_URL` (défaut `http://localhost:8000`), l'adresse de l'API vue par le navigateur, figée au build.

Pour Docker Compose : `FORWARD_DB_PORT` (défaut `5432`), le port PostgreSQL exposé sur la machine.

## Stack

| Couche   | Techno                                              |
|----------|-----------------------------------------------------|
| Backend  | PHP 8.4 / Laravel 13                                |
| Frontend | Vue 3.5 / Quasar 2 (Quasar CLI, Vite 8) / TypeScript |
| Base     | PostgreSQL 18                                       |
| Météo    | [Open-Meteo](https://open-meteo.com)                |
| Qualité  | Pest, Larastan (niveau max), Pint · Vitest, ESLint, Prettier, vue-tsc · GitHub Actions |
| Runtime  | Docker Compose                                      |

## Structure du monorepo

```
backend/              API Laravel
frontend/             interface Quasar
docker/               images PHP et Node, script d'initialisation PostgreSQL
docs/                 capture d'écran
.github/workflows/    CI (un workflow par application)
```
