# SysPulse

SysPulse est une application desktop open source de diagnostic, de surveillance
et de suivi de garantie des ordinateurs. Le projet est sous licence MIT.

> **Phase actuelle : socle (phase 1).** Les collecteurs et diagnostics ne sont
> pas encore implémentés. L’application affiche explicitement qu’aucune donnée
> n’a été collectée ; elle ne prétend pas fournir de mesures.

## Prérequis de développement

- Windows : Rust, Node.js 26 LTS, Git, Microsoft C++ Build Tools (charge de
  travail « Desktop development with C++ ») et WebView2 Runtime.
- Tauri demande également les dépendances système propres à Linux ou macOS pour
  développer sur ces plateformes. Voir les
  [prérequis Tauri v2](https://v2.tauri.app/start/prerequisites/).

Vérifier les outils depuis un nouveau terminal :

```powershell
git --version
rustc --version
cargo --version
node --version
npm --version
```

La version Rust du projet est fixée dans `rust-toolchain.toml` et la version
Node dans `.node-version`.
Sous Windows, ouvrir un terminal **Developer PowerShell for VS 2022** pour
disposer du compilateur et de l’éditeur de liens MSVC.

## Vérifications

Depuis la racine du dépôt :

```powershell
cargo test --workspace
```

Depuis `apps\desktop` :

```powershell
npm ci
npm test
npm run build
npm run tauri dev
```

`tauri dev` ouvre la fenêtre de développement SysPulse. La CI GitHub Actions
exécute les tests Rust, Vitest et le build frontend sur Windows, Linux et macOS.
Elle ne sera validée qu’après une exécution réussie sur GitHub.

## Organisation

```text
crates/
  sp-model/          Types partagés et provenance des données
  sp-collect/        Contrats de collecte
  sp-platform-win/   Collecteurs Windows (à venir)
  sp-platform-linux/ Collecteurs Linux (à venir)
  sp-platform-mac/   Réservé aux collecteurs macOS de la phase 7
  sp-diagnostics/    Diagnostics (à venir)
  sp-storage/        Persistance SQLite (à venir)
  sp-warranty/       Suivi de garantie (à venir)
  sp-privacy/        Protection des données (à venir)
  sp-helper/         Assistant séparé, privilégié et en lecture seule (à venir)
apps/desktop/
  src-tauri/         Application Tauri v2
  src/               Interface React en français
```

Toute valeur disponible est représentée par `Reading<T>` avec son statut
(`Measured`, `Reported` ou `Estimated`) et sa source. Une donnée absente est
`Unavailable` avec sa raison. La phase 1 n’effectue aucune collecte, aucun accès
privilégié et aucun envoi réseau.

## Versions principales

Les versions stables ont été vérifiées auprès des sources officielles le
25 décembre 2026. Les dépendances frontend exactes sont déclarées dans
`apps/desktop/package.json` et verrouillées dans `apps/desktop/package-lock.json`.

| Outil | Version |
| --- | --- |
| Rust | 1.101.0 |
| Node.js | 26.15.1 LTS |
| Tauri / Tauri CLI | 2.13.1 |
| React / React DOM | 19.3.1 |
| Vite | 8.4.6 |
| Vitest | 5.1.2 |

## Licence

MIT — voir [LICENSE](LICENSE).
