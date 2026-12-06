# promoCode

Moteur de validation de coupons de réduction : un point d'API unique `POST /api/v1/check-voucher` et une interface web pour le tester.

## Stack

| Couche   | Techno                      |
|----------|-----------------------------|
| Backend  | PHP 8.3 / Laravel 12        |
| Frontend | Vue 3 / Quasar              |
| Base     | PostgreSQL 16               |
| Runtime  | Docker Compose              |

## Structure du monorepo

```
backend/    API Laravel
frontend/   Interface Quasar
```

## Coupons de démonstration

| Code        | Condition                                               |
|-------------|---------------------------------------------------------|
| `FÉCHO`     | Météo actuelle à Lyon ensoleillée et supérieure à 25 °C |
| `PAIPAIR`   | Valable un jour pair (2, 4, 6… du mois)                 |
| `FECHOPAIR` | Les deux conditions ci-dessus sont réunies              |

> Documentation d'installation et d'architecture à venir.
