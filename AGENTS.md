# AGENTS.md — guia para agentes no RepoDeck

Este repositório contém o **RepoDeck** em duas frentes no mesmo checkout:

- **v2 oficial (Rust):** workspace Cargo com app desktop **GPUI Kit = 1.1.0**
  (`crates/repodeck-desktop`, binário `repodeck`) e servidor HTTP compatível com
  a API v1 em Axum (`crates/repodeck-server`, binário `repodeck-server`).
- **v1 legado (Python/FastAPI + front vanilla):** `app.py`, `core/`, `tray.py`,
  `static/`, `tests/` e `tests/js/` continuam em `master` **congelados para
  compatibilidade e rollback**, junto com a branch `release/v1.x`. Não remova,
  reescreva ou “modernize” o legado sem aceite explícito do Lead/Yan.

Contrato HTTP v1, formato de estado em disco (`.ghreposync/`, `repos.json`,
backups `.bak-*`, journals), dual-run Python × Rust e a branch `release/v1.x`
não podem quebrar.

## Layout

| Caminho | Conteúdo |
|---|---|
| `crates/repodeck-domain` | modelos, validação, erros (`#![forbid(unsafe_code)]`) |
| `crates/repodeck-application` | casos de uso, portas, progresso/log |
| `crates/repodeck-adapters` | FS, `.env`, estado, scanner, GitHub, updater/ZIP |
| `crates/repodeck-platform` | instância única, bandeja SNI (Linux) |
| `crates/repodeck-server` | API HTTP v1 (Axum) + assets estáticos |
| `crates/repodeck-desktop` | app GPUI: `main.rs`, `theme.rs`, `components.rs`, `table.rs`, `model.rs`, `progress.rs`, `prefs.rs`, `window.rs`, `locales/ui.yml` |
| `app.py`, `core/`, `static/`, `tray.py` | legado v1 congelado em `master` |
| `tests/`, `tests/js/` | testes pytest e `node --test` do legado |
| `scripts/dual_run/` | paridade Python v1 × Rust v2 (10 passos) |
| `docs/` | arquitetura, contrato, styleguide, paridade, ADRs e histórico |
| `packaging/` | Linux/macOS/Windows |

## Comandos de validação

Rust (gate oficial da v2):

```bash
cargo fmt --all -- --check
cargo check --workspace --all-targets
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

Legado Python/JS (precisa de um venv com `requirements-dev.txt`; nunca commite
`.venv/` nem `.env`):

```bash
node --test tests/js/*.test.mjs
node tests/js/consumer-fields.mjs
for f in static/core.js static/api.js static/app.js static/theme.js; do node --check "$f"; done
.venv/bin/python -m pytest tests/ -q
.venv/bin/ruff check app.py core tray.py tests/
.venv/bin/pyright --pythonpath .venv/bin/python app.py core tray.py
```

Dual-run (sobe servidores locais e mock GitHub em processo; não usa rede externa):

```bash
cargo build -p repodeck-server
.venv/bin/python scripts/dual_run/dual_run.py
```

Harness headless/QA (Xvfb + driver, nunca janela real do usuário):

```bash
cargo build -p repodeck-desktop --features driver
# scripts e relatórios ficam fora do repo em orchestrator/repodeck/qa/harness
```

Se o `sccache` global estiver com `TMPDIR` inválido de outro projeto, rode Cargo
com `--config 'build.rustc-wrapper=""'` (não altere a configuração global).

## Regras de trabalho

- Um escritor no repositório por vez; commits pequenos em Conventional Commits.
- **Sem push, tag, release ou force-push** sem autorização explícita do Yan.
- Sem novas dependências sem aprovação; `gpui-kit` fica em `=1.1.0`.
- Sem segredos/PII em código, logs, prompts, relatórios ou commits (nunca leia
  ou copie `.env`).
- Nunca abra janela real nem capture a tela do usuário; teste de UI só headless
  (Xvfb/Wayland headless na VPS).
- Preserve `accessibility_id`/labels, chaves de `locales/ui.yml`, contrato HTTP
  e estado em disco. Mudança de comportamento de UI requer evidência de QA/Design.
- Evidência antes de afirmação: registre comando + saída real (teste, build,
  benchmark, captura) no relatório da tarefa.

## Referências

- `docs/ARCHITECTURE.md` — camadas Rust e legado, locks, fronteiras.
- `docs/CONTRACT.md` — contrato HTTP v1 e snapshot OpenAPI.
- `docs/STYLEGUIDE.md` — sistema de design/tokens.
- `docs/PARITY.md` — matriz de paridade v1 × v2.
- `docs/REVIEW-2026-12-25.md` — auditoria e riscos remanescentes.
